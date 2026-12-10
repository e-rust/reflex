//! A conta do domínio no Windows (README, "Conta do domínio"): o Negotiate do SSPI
//! (Kerberos no domínio; NTLM fora dele, se a política deixar) e a política
//! da GPO em `HKLM\SOFTWARE\Policies\Reflex\Dominio`.
//!
//! O host roda no agente (SYSTEM): aceita os tickets em nome da conta do
//! computador (`HOST/<nome DNS>`), sem SPN nem conta de serviço no AD. Os
//! tokens vão amarrados ao canal TLS (channel binding): um token levado para
//! outra conexão não vale.

use std::ffi::c_void;
use std::sync::Arc;

use windows::core::{w, HRESULT, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL, SEC_E_OK, SEC_I_CONTINUE_NEEDED};
use windows::Win32::Security::Authentication::Identity::{
    AcceptSecurityContext, AcquireCredentialsHandleW, DeleteSecurityContext, FreeContextBuffer, FreeCredentialsHandle, InitializeSecurityContextW, QueryContextAttributesW,
    QuerySecurityContextToken, SecBuffer, SecBufferDesc, SecPkgContext_NegotiationInfoW, ASC_REQ_ALLOCATE_MEMORY, ASC_REQ_MUTUAL_AUTH, ISC_REQ_ALLOCATE_MEMORY, ISC_REQ_MUTUAL_AUTH,
    SECBUFFER_CHANNEL_BINDINGS, SECBUFFER_TOKEN, SECBUFFER_VERSION, SECPKG_ATTR_NEGOTIATION_INFO, SECPKG_CRED, SECPKG_CRED_INBOUND, SECPKG_CRED_OUTBOUND, SECURITY_NATIVE_DREP,
    SEC_CHANNEL_BINDINGS,
};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::Credentials::SecHandle;
use windows::Win32::Security::{GetTokenInformation, LookupAccountSidW, TokenGroups, TokenUser, PSID, SID_NAME_USE, TOKEN_GROUPS, TOKEN_INFORMATION_CLASS, TOKEN_USER};
use windows::Win32::System::Rpc::{SEC_WINNT_AUTH_IDENTITY_UNICODE, SEC_WINNT_AUTH_IDENTITY_W};
use windows::Win32::System::SystemInformation::{ComputerNameDnsFullyQualified, GetComputerNameExW};
use windows::Win32::System::SystemServices::{SE_GROUP_ENABLED, SE_GROUP_USE_FOR_DENY_ONLY};

use crate::auth::dominio::{Aceitador, Autenticado, Credenciais, DominioHost, Iniciador, PassoHost, Politica};
use crate::platform::{from_wide, registry, wide};

/// A chave da GPO (os modelos: `reflex --politicas`, em [`crate::politicas`]).
const CHAVE: &str = r"SOFTWARE\Policies\Reflex\Dominio";

/// A política da GPO, se ligada (`Ativo` = 1).
pub fn politica() -> Option<Politica> {
    if registry::get_dword(CHAVE, "Ativo") != Some(1) {
        return None;
    }
    let ligado = |nome: &str| registry::get_dword(CHAVE, nome) == Some(1);
    Some(Politica {
        ver: registry::list_strings(&format!(r"{CHAVE}\Ver")),
        controle_total: registry::list_strings(&format!(r"{CHAVE}\ControleTotal")),
        master: registry::list_strings(&format!(r"{CHAVE}\Master")),
        pedir_confirmacao: ligado("PedirConfirmacao"),
        somente_kerberos: ligado("SomenteKerberos"),
        exigir_dominio: ligado("ExigirDominio"),
    })
}

/// O nome DNS completo desta máquina (`pc01.empresa.local`).
pub fn nome_dns() -> Option<String> {
    let mut buf = [0u16; 512];
    let mut n = buf.len() as u32;
    unsafe { GetComputerNameExW(ComputerNameDnsFullyQualified, Some(PWSTR(buf.as_mut_ptr())), &mut n) }.ok()?;
    let nome = from_wide(&buf[..n as usize]);
    (!nome.is_empty()).then_some(nome)
}

/// O que o host oferece (a política da GPO com algum grupo), lido a cada conexão.
pub fn dominio_host() -> Option<DominioHost> {
    let politica = politica().filter(|p| !p.vazia())?;
    Some(DominioHost { alvo: nome_dns()?, politica, aceitador: Arc::new(|b: &[u8; 32]| aceitador(b)) })
}

/// O lado do viewer, para a máquina `alvo` (nome DNS): com o login deste
/// computador, ou com `cred`.
pub fn iniciador(alvo: &str, binding: &[u8; 32], cred: Option<&Credenciais>) -> Result<Box<dyn Iniciador>, String> {
    Ok(Box::new(Cliente { cred: credencial(SECPKG_CRED_OUTBOUND, cred)?, ctx: Contexto(None), alvo: wide(&format!("HOST/{alvo}")), bindings: bindings(binding) }))
}

/// O lado do host, amarrado ao canal `binding`.
pub fn aceitador(binding: &[u8; 32]) -> Result<Box<dyn Aceitador>, String> {
    Ok(Box::new(Servidor { cred: credencial(SECPKG_CRED_INBOUND, None)?, ctx: Contexto(None), bindings: bindings(binding) }))
}

/// O motivo de uma recusa do SSPI, em português.
pub fn motivo(hr: HRESULT) -> String {
    let texto = match hr.0 as u32 {
        0x8009_030C => "usuário ou senha incorretos",
        0x8009_030E => "este computador não tem o login do domínio (entre com usuário e senha)",
        0x8009_0303 => "o domínio não conhece esta máquina pelo nome (SPN)",
        0x8009_0311 => "sem contato com o controlador de domínio",
        0x8009_0322 => "o nome da máquina não confere com o do Kerberos",
        0x8009_0324 => "os relógios das duas máquinas estão diferentes demais",
        0x8009_0346 => "o token veio de outro canal (channel binding)",
        0x8009_0308 => "token inválido",
        0x8009_0302 => "o pedido não é aceito por esta máquina",
        0xC000_0072 | 0x8009_0352 => "a conta está desativada",
        0xC000_0193 => "a conta expirou",
        0xC000_0071 => "a senha expirou",
        0xC000_0234 => "a conta está bloqueada",
        _ => return format!("{} (0x{:08X})", windows::core::Error::from(hr).message(), hr.0 as u32),
    };
    texto.to_string()
}

/// A estrutura `SEC_CHANNEL_BINDINGS` com os 32 bytes do canal como dados da
/// aplicação (sem endereços), igual à que o GSSAPI monta no Linux.
fn bindings(binding: &[u8; 32]) -> Vec<u8> {
    let cabecalho = std::mem::size_of::<SEC_CHANNEL_BINDINGS>();
    let s = SEC_CHANNEL_BINDINGS { cbApplicationDataLength: binding.len() as u32, dwApplicationDataOffset: cabecalho as u32, ..Default::default() };
    let mut v = vec![0u8; cabecalho + binding.len()];
    unsafe { std::ptr::copy_nonoverlapping(&s as *const SEC_CHANNEL_BINDINGS as *const u8, v.as_mut_ptr(), cabecalho) };
    v[cabecalho..].copy_from_slice(binding);
    v
}

struct Credencial(SecHandle);

impl Drop for Credencial {
    fn drop(&mut self) {
        unsafe {
            let _ = FreeCredentialsHandle(&self.0);
        }
    }
}

struct Contexto(Option<SecHandle>);

impl Drop for Contexto {
    fn drop(&mut self) {
        if let Some(h) = self.0.take() {
            unsafe {
                let _ = DeleteSecurityContext(&h);
            }
        }
    }
}

/// O `AcquireCredentialsHandle` do Negotiate: o login atual, ou `quem`.
fn credencial(uso: SECPKG_CRED, quem: Option<&Credenciais>) -> Result<Credencial, String> {
    // O UPN (`joao@empresa.local`) vai inteiro no usuário, sem domínio.
    let mut textos = quem.map(|c| {
        let (usuario, dominio) = if c.usuario.contains('@') { (c.usuario.trim().to_string(), String::new()) } else { c.separar() };
        (wide(&usuario), wide(&dominio), wide(&c.senha))
    });
    let ident = textos.as_ref().map(|(u, d, p)| SEC_WINNT_AUTH_IDENTITY_W {
        User: u.as_ptr() as *mut u16,
        UserLength: (u.len() - 1) as u32,
        Domain: d.as_ptr() as *mut u16,
        DomainLength: (d.len() - 1) as u32,
        Password: p.as_ptr() as *mut u16,
        PasswordLength: (p.len() - 1) as u32,
        Flags: SEC_WINNT_AUTH_IDENTITY_UNICODE,
    });
    let mut h = SecHandle::default();
    let r = unsafe {
        AcquireCredentialsHandleW(PCWSTR::null(), w!("Negotiate"), uso, None, ident.as_ref().map(|i| i as *const SEC_WINNT_AUTH_IDENTITY_W as *const c_void), None, None, &mut h, None)
    };
    // A senha não fica na memória.
    if let Some((_, _, p)) = textos.as_mut() {
        p.iter_mut().for_each(|c| *c = 0);
    }
    r.map_err(|e| motivo(e.code()))?;
    Ok(Credencial(h))
}

/// O token de saída (alocado pelo SSPI), copiado e liberado.
fn tomar(b: &SecBuffer) -> Option<Vec<u8>> {
    if b.pvBuffer.is_null() {
        return None;
    }
    let v = unsafe { std::slice::from_raw_parts(b.pvBuffer as *const u8, b.cbBuffer as usize) }.to_vec();
    unsafe {
        let _ = FreeContextBuffer(b.pvBuffer);
    }
    (!v.is_empty()).then_some(v)
}

/// As entradas de um passo: o token (se houver) e o channel binding.
fn entradas(token: Option<&mut Vec<u8>>, bindings: &mut [u8]) -> Vec<SecBuffer> {
    let mut bufs = Vec::with_capacity(2);
    if let Some(t) = token {
        bufs.push(SecBuffer { cbBuffer: t.len() as u32, BufferType: SECBUFFER_TOKEN, pvBuffer: t.as_mut_ptr() as *mut c_void });
    }
    bufs.push(SecBuffer { cbBuffer: bindings.len() as u32, BufferType: SECBUFFER_CHANNEL_BINDINGS, pvBuffer: bindings.as_mut_ptr() as *mut c_void });
    bufs
}

struct Cliente {
    cred: Credencial,
    ctx: Contexto,
    /// `HOST/<nome DNS>`, terminado em zero.
    alvo: Vec<u16>,
    bindings: Vec<u8>,
}

impl Iniciador for Cliente {
    fn passo(&mut self, token: Option<&[u8]>) -> Result<(Option<Vec<u8>>, bool), String> {
        let mut entrada_token = token.map(<[u8]>::to_vec);
        let mut bindings = self.bindings.clone();
        let mut bufs = entradas(entrada_token.as_mut(), &mut bindings);
        let entrada = SecBufferDesc { ulVersion: SECBUFFER_VERSION, cBuffers: bufs.len() as u32, pBuffers: bufs.as_mut_ptr() };
        let mut saida_buf = SecBuffer { cbBuffer: 0, BufferType: SECBUFFER_TOKEN, pvBuffer: std::ptr::null_mut() };
        let mut saida = SecBufferDesc { ulVersion: SECBUFFER_VERSION, cBuffers: 1, pBuffers: &mut saida_buf };
        let mut novo = self.ctx.0.unwrap_or_default();
        let mut attrs = 0u32;
        let st = unsafe {
            InitializeSecurityContextW(
                Some(&self.cred.0),
                self.ctx.0.as_ref().map(|c| c as *const SecHandle),
                Some(self.alvo.as_ptr()),
                ISC_REQ_MUTUAL_AUTH | ISC_REQ_ALLOCATE_MEMORY,
                0,
                SECURITY_NATIVE_DREP,
                Some(&entrada),
                0,
                Some(&mut novo),
                Some(&mut saida),
                &mut attrs,
                None,
            )
        };
        let out = tomar(&saida_buf);
        match st {
            SEC_E_OK => {
                self.ctx.0 = Some(novo);
                Ok((out, true))
            }
            SEC_I_CONTINUE_NEEDED => {
                self.ctx.0 = Some(novo);
                Ok((out, false))
            }
            e => Err(motivo(e)),
        }
    }
}

struct Servidor {
    cred: Credencial,
    ctx: Contexto,
    bindings: Vec<u8>,
}

impl Aceitador for Servidor {
    fn passo(&mut self, token: &[u8]) -> Result<PassoHost, String> {
        let mut entrada_token = token.to_vec();
        let mut bindings = self.bindings.clone();
        let mut bufs = entradas(Some(&mut entrada_token), &mut bindings);
        let entrada = SecBufferDesc { ulVersion: SECBUFFER_VERSION, cBuffers: bufs.len() as u32, pBuffers: bufs.as_mut_ptr() };
        let mut saida_buf = SecBuffer { cbBuffer: 0, BufferType: SECBUFFER_TOKEN, pvBuffer: std::ptr::null_mut() };
        let mut saida = SecBufferDesc { ulVersion: SECBUFFER_VERSION, cBuffers: 1, pBuffers: &mut saida_buf };
        let mut novo = self.ctx.0.unwrap_or_default();
        let mut attrs = 0u32;
        let st = unsafe {
            AcceptSecurityContext(
                Some(&self.cred.0),
                self.ctx.0.as_ref().map(|c| c as *const SecHandle),
                Some(&entrada),
                ASC_REQ_MUTUAL_AUTH | ASC_REQ_ALLOCATE_MEMORY,
                SECURITY_NATIVE_DREP,
                Some(&mut novo),
                Some(&mut saida),
                &mut attrs,
                None,
            )
        };
        let out = tomar(&saida_buf);
        match st {
            SEC_I_CONTINUE_NEEDED => {
                self.ctx.0 = Some(novo);
                Ok(PassoHost::Continua(out.unwrap_or_default()))
            }
            SEC_E_OK => {
                self.ctx.0 = Some(novo);
                let (usuario, grupos) = unsafe { identidade(&novo) }?;
                let kerberos = unsafe { pacote(&novo) }.is_some_and(|p| p.eq_ignore_ascii_case("Kerberos"));
                Ok(PassoHost::Pronto { resposta: out, quem: Autenticado { usuario, grupos, kerberos } })
            }
            e => Err(motivo(e)),
        }
    }
}

/// O pacote que o Negotiate escolheu (`Kerberos` ou `NTLM`).
unsafe fn pacote(ctx: &SecHandle) -> Option<String> {
    let mut info = SecPkgContext_NegotiationInfoW::default();
    unsafe { QueryContextAttributesW(ctx, SECPKG_ATTR_NEGOTIATION_INFO, &mut info as *mut _ as *mut c_void) }.ok()?;
    if info.PackageInfo.is_null() {
        return None;
    }
    let nome = unsafe { PWSTR((*info.PackageInfo).Name).to_string() }.ok();
    unsafe {
        let _ = FreeContextBuffer(info.PackageInfo as *mut c_void);
    }
    nome
}

/// Uma informação do token, num buffer alinhado.
unsafe fn info_token(token: HANDLE, classe: TOKEN_INFORMATION_CLASS) -> Result<Vec<u64>, String> {
    let mut tamanho = 0u32;
    let _ = unsafe { GetTokenInformation(token, classe, None, 0, &mut tamanho) };
    let mut buf = vec![0u64; (tamanho as usize).div_ceil(8).max(1)];
    unsafe { GetTokenInformation(token, classe, Some(buf.as_mut_ptr() as *mut c_void), (buf.len() * 8) as u32, &mut tamanho) }.map_err(|e| format!("GetTokenInformation: {}", e.message()))?;
    Ok(buf)
}

/// O SID em texto (`S-1-5-21-…`).
unsafe fn sid_texto(sid: PSID) -> Option<String> {
    let mut p = PWSTR::null();
    unsafe { ConvertSidToStringSidW(sid, &mut p) }.ok()?;
    let s = unsafe { p.to_string() }.ok();
    unsafe {
        let _ = LocalFree(Some(HLOCAL(p.0 as *mut c_void)));
    }
    s
}

/// `DOMINIO\nome` do SID (só `nome` quando não há domínio).
unsafe fn sid_nome(sid: PSID) -> Option<String> {
    let mut nome = [0u16; 256];
    let mut dominio = [0u16; 256];
    let (mut nl, mut dl) = (nome.len() as u32, dominio.len() as u32);
    let mut uso = SID_NAME_USE::default();
    unsafe { LookupAccountSidW(PCWSTR::null(), sid, Some(PWSTR(nome.as_mut_ptr())), &mut nl, Some(PWSTR(dominio.as_mut_ptr())), &mut dl, &mut uso) }.ok()?;
    let (n, d) = (from_wide(&nome), from_wide(&dominio));
    Some(if d.is_empty() { n } else { format!("{d}\\{n}") })
}

/// O usuário e os grupos (nome e SID) de quem se autenticou no contexto.
unsafe fn identidade(ctx: &SecHandle) -> Result<(String, Vec<String>), String> {
    let mut bruto: *mut c_void = std::ptr::null_mut();
    unsafe { QuerySecurityContextToken(ctx, &mut bruto) }.map_err(|e| format!("QuerySecurityContextToken: {}", e.message()))?;
    let token = HANDLE(bruto);
    let r = (|| unsafe {
        let buf = info_token(token, TokenUser)?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let usuario = sid_nome(user.User.Sid).or_else(|| sid_texto(user.User.Sid)).unwrap_or_default();

        let buf = info_token(token, TokenGroups)?;
        let grupos = &*(buf.as_ptr() as *const TOKEN_GROUPS);
        let lista = std::slice::from_raw_parts(grupos.Groups.as_ptr(), grupos.GroupCount as usize);
        let mut nomes = Vec::new();
        for g in lista {
            // Grupo só de negação (o UAC filtra assim) não dá acesso.
            if g.Attributes & SE_GROUP_ENABLED as u32 == 0 || g.Attributes & SE_GROUP_USE_FOR_DENY_ONLY as u32 != 0 {
                continue;
            }
            nomes.extend(sid_texto(g.Sid));
            nomes.extend(sid_nome(g.Sid));
        }
        Ok((usuario, nomes))
    })();
    unsafe {
        let _ = CloseHandle(token);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_refusals_are_explained() {
        assert_eq!(motivo(HRESULT(0x8009_030Cu32 as i32)), "usuário ou senha incorretos");
        assert!(motivo(HRESULT(0x8009_030Eu32 as i32)).contains("usuário e senha"));
        assert!(motivo(HRESULT(0x8009_0346u32 as i32)).contains("canal"));
        assert!(motivo(HRESULT(0x8000_4005u32 as i32)).contains("0x80004005"));
    }

    #[test]
    fn bindings_carry_only_the_application_data() {
        let b = bindings(&[7u8; 32]);
        let cab = std::mem::size_of::<SEC_CHANNEL_BINDINGS>();
        assert_eq!(cab, 32);
        assert_eq!(b.len(), 64);
        assert_eq!(&b[24..28], &32u32.to_le_bytes());
        assert_eq!(&b[28..32], &32u32.to_le_bytes());
        assert!(b[..24].iter().all(|&x| x == 0));
        assert!(b[32..].iter().all(|&x| x == 7));
    }

    /// Viewer e host nesta máquina, com o login atual (fora do domínio, o
    /// Negotiate cai no NTLM local): o usuário e os grupos chegam do token.
    fn trocar(binding_viewer: [u8; 32], binding_host: [u8; 32]) -> Result<Autenticado, String> {
        let alvo = nome_dns().unwrap_or_else(|| "localhost".into());
        let mut v = iniciador(&alvo, &binding_viewer, None)?;
        let mut h = aceitador(&binding_host)?;
        let mut entrada: Option<Vec<u8>> = None;
        for _ in 0..6 {
            let (saida, _) = v.passo(entrada.as_deref())?;
            let Some(t) = saida else { return Err("viewer sem token".into()) };
            match h.passo(&t)? {
                PassoHost::Continua(t) => entrada = Some(t),
                PassoHost::Pronto { resposta, quem } => {
                    if let Some(r) = resposta {
                        let _ = v.passo(Some(&r));
                    }
                    return Ok(quem);
                }
            }
        }
        Err("longo demais".into())
    }

    #[test]
    #[ignore = "usa o SSPI desta máquina (Negotiate local)"]
    fn loopback_negotiate_gives_the_user_and_groups() {
        let quem = trocar([7u8; 32], [7u8; 32]).unwrap();
        assert!(quem.usuario.contains('\\'), "{quem:?}");
        // Todos (S-1-1-0) e Usuários Autenticados (S-1-5-11).
        assert!(quem.pertence("S-1-1-0") && quem.pertence("S-1-5-11"), "{:?}", quem.grupos);
    }

    #[test]
    #[ignore = "usa o SSPI desta máquina (Negotiate local)"]
    fn loopback_token_from_another_channel_is_refused() {
        let e = trocar([7u8; 32], [8u8; 32]).unwrap_err();
        assert!(e.contains("canal") || e.contains("0x8009"), "{e}");
    }
}
