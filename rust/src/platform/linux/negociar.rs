//! A conta do domínio no Linux (README, "Conta do domínio"): o Kerberos pelo GSSAPI do
//! MIT (`libgssapi_krb5.so.2`, carregada na hora, como o PAM) e a política
//! em `/etc/reflex/dominio.json`.
//!
//! A máquina entra no domínio pelo `realm join` (sssd): a chave dela fica no
//! `/etc/krb5.keytab`, que só o root lê. O agente roda como o usuário da
//! sessão, então quem aceita os tokens é o serviço `reflex-login` (root), por
//! um socket Unix ([`SOCKET`]); ele mesmo, na tela de login, aceita direto. Os
//! grupos vêm do NSS (o sssd traz os do AD). Os tokens vão amarrados ao canal
//! TLS (channel binding), no mesmo formato do Windows.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::auth::dominio::{Aceitador, Autenticado, Credenciais, DominioHost, Iniciador, PassoHost, Politica};

/// A política (o administrador cria; sem o arquivo, o domínio fica desligado).
pub const POLITICA: &str = "/etc/reflex/dominio.json";
/// Onde o serviço `reflex-login` (root) aceita os tokens para o agente.
pub const SOCKET: &str = "/run/reflex/dominio.sock";

/// A política de [`POLITICA`], se existir e for válida.
pub fn politica() -> Option<Politica> {
    let texto = std::fs::read_to_string(POLITICA).ok()?;
    match Politica::de_json(&texto) {
        Ok(p) => Some(p),
        Err(e) => {
            log::warn!("{e}");
            None
        }
    }
}

/// O nome DNS completo desta máquina (`pc01.empresa.local`), pelo `hostname -f`.
pub fn nome_dns() -> Option<String> {
    let out = std::process::Command::new("hostname").arg("-f").output().ok()?;
    let nome = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !nome.is_empty()).then_some(nome)
}

/// O que o host oferece (a política com algum grupo), lido a cada conexão.
pub fn dominio_host() -> Option<DominioHost> {
    let politica = politica().filter(|p| !p.vazia())?;
    Some(DominioHost { alvo: nome_dns()?, politica, aceitador: Arc::new(|b: &[u8; 32]| aceitador(b)) })
}

unsafe extern "C" {
    fn geteuid() -> u32;
}

/// O lado do host: direto como root (o serviço da tela de login), pelo
/// serviço `reflex-login` como o usuário (o agente da sessão).
pub fn aceitador(binding: &[u8; 32]) -> Result<Box<dyn Aceitador>, String> {
    if unsafe { geteuid() } == 0 {
        Ok(Box::new(Servidor::novo(binding)?))
    } else {
        Ok(Box::new(Ajudante::conectar(binding)?))
    }
}

/// O lado do viewer, para a máquina `alvo` (nome DNS): com o ticket deste
/// usuário (o `kinit`, ou o do login pelo sssd), ou com `cred`.
pub fn iniciador(alvo: &str, binding: &[u8; 32], cred: Option<&Credenciais>) -> Result<Box<dyn Iniciador>, String> {
    Ok(Box::new(Cliente::novo(alvo, binding, cred)?))
}

// ---------------------------------------------------------------------------
// GSSAPI (RFC 2744), carregada da libgssapi_krb5
// ---------------------------------------------------------------------------

#[repr(C)]
struct Buffer {
    length: usize,
    value: *mut c_void,
}

impl Buffer {
    fn vazio() -> Self {
        Self { length: 0, value: std::ptr::null_mut() }
    }

    fn de(dados: &[u8]) -> Self {
        Self { length: dados.len(), value: dados.as_ptr() as *mut c_void }
    }
}

#[repr(C)]
struct Oid {
    length: u32,
    elements: *mut c_void,
}

#[repr(C)]
struct OidSet {
    count: usize,
    elements: *mut Oid,
}

#[repr(C)]
struct CanalBindings {
    initiator_addrtype: u32,
    initiator_address: Buffer,
    acceptor_addrtype: u32,
    acceptor_address: Buffer,
    application_data: Buffer,
}

type Nome = *mut c_void;
type Ctx = *mut c_void;
type Cred = *mut c_void;

const COMPLETE: u32 = 0;
const CONTINUE_NEEDED: u32 = 1;
const MUTUAL_FLAG: u32 = 2;
const C_INITIATE: c_int = 1;
const GSS_CODE: c_int = 1;
const MECH_CODE: c_int = 2;

/// 1.2.840.113554.1.2.1.4 (nome de serviço: `host@maquina`).
const OID_HOSTBASED: &[u8] = b"\x2a\x86\x48\x86\xf7\x12\x01\x02\x01\x04";
/// 1.2.840.113554.1.2.1.1 (nome de usuário).
const OID_USUARIO: &[u8] = b"\x2a\x86\x48\x86\xf7\x12\x01\x02\x01\x01";
/// 1.3.6.1.5.5.2 (SPNEGO: o "Negotiate" do Windows).
const OID_SPNEGO: &[u8] = b"\x2b\x06\x01\x05\x05\x02";
/// 1.2.840.113554.1.2.2 (Kerberos 5) e o OID antigo da Microsoft.
const OID_KRB5: &[u8] = b"\x2a\x86\x48\x86\xf7\x12\x01\x02\x02";
const OID_KRB5_MS: &[u8] = b"\x2a\x86\x48\x82\xf7\x12\x01\x02\x02";

fn oid(bytes: &'static [u8]) -> Oid {
    Oid { length: bytes.len() as u32, elements: bytes.as_ptr() as *mut c_void }
}

type ImportName = unsafe extern "C" fn(*mut u32, *const Buffer, *const Oid, *mut Nome) -> u32;
type InitSec = unsafe extern "C" fn(*mut u32, Cred, *mut Ctx, Nome, *const Oid, u32, u32, *const CanalBindings, *const Buffer, *mut *const Oid, *mut Buffer, *mut u32, *mut u32) -> u32;
type AcceptSec = unsafe extern "C" fn(*mut u32, *mut Ctx, Cred, *const Buffer, *const CanalBindings, *mut Nome, *mut *const Oid, *mut Buffer, *mut u32, *mut u32, *mut Cred) -> u32;
type DisplayName = unsafe extern "C" fn(*mut u32, Nome, *mut Buffer, *mut *const Oid) -> u32;
type LocalName = unsafe extern "C" fn(*mut u32, Nome, *const Oid, *mut Buffer) -> u32;
type ReleaseBuffer = unsafe extern "C" fn(*mut u32, *mut Buffer) -> u32;
type ReleaseName = unsafe extern "C" fn(*mut u32, *mut Nome) -> u32;
type DeleteSec = unsafe extern "C" fn(*mut u32, *mut Ctx, *mut Buffer) -> u32;
type ReleaseCred = unsafe extern "C" fn(*mut u32, *mut Cred) -> u32;
type AcquireComSenha = unsafe extern "C" fn(*mut u32, Nome, *const Buffer, u32, *const OidSet, c_int, *mut Cred, *mut *mut OidSet, *mut u32) -> u32;
type DisplayStatus = unsafe extern "C" fn(*mut u32, u32, c_int, *const Oid, *mut u32, *mut Buffer) -> u32;

struct Gss {
    _lib: libloading::Library,
    import_name: ImportName,
    init: InitSec,
    accept: AcceptSec,
    display_name: DisplayName,
    localname: LocalName,
    release_buffer: ReleaseBuffer,
    release_name: ReleaseName,
    delete: DeleteSec,
    release_cred: ReleaseCred,
    acquire_com_senha: AcquireComSenha,
    display_status: DisplayStatus,
}

fn gss() -> Result<&'static Gss, String> {
    static GSS: OnceLock<Result<Gss, String>> = OnceLock::new();
    GSS.get_or_init(|| unsafe {
        let lib = libloading::Library::new("libgssapi_krb5.so.2").map_err(|e| format!("sem o Kerberos (instale o pacote libgssapi-krb5-2): {e}"))?;
        macro_rules! f {
            ($nome:literal) => {
                *lib.get(concat!($nome, "\0").as_bytes()).map_err(|e| format!("{}: {e}", $nome))?
            };
        }
        Ok(Gss {
            import_name: f!("gss_import_name"),
            init: f!("gss_init_sec_context"),
            accept: f!("gss_accept_sec_context"),
            display_name: f!("gss_display_name"),
            localname: f!("gss_localname"),
            release_buffer: f!("gss_release_buffer"),
            release_name: f!("gss_release_name"),
            delete: f!("gss_delete_sec_context"),
            release_cred: f!("gss_release_cred"),
            acquire_com_senha: f!("gss_acquire_cred_with_password"),
            display_status: f!("gss_display_status"),
            _lib: lib,
        })
    })
    .as_ref()
    .map_err(Clone::clone)
}

impl Gss {
    /// Copia e libera um buffer devolvido pelo GSSAPI.
    unsafe fn tomar(&self, b: &mut Buffer) -> Vec<u8> {
        if b.value.is_null() {
            return Vec::new();
        }
        let v = unsafe { std::slice::from_raw_parts(b.value as *const u8, b.length) }.to_vec();
        let mut minor = 0;
        unsafe { (self.release_buffer)(&mut minor, b) };
        v
    }

    /// O texto de um código de status (o geral e o do Kerberos).
    fn status(&self, major: u32, minor: u32) -> String {
        let mut partes = Vec::new();
        for (codigo, tipo) in [(major, GSS_CODE), (minor, MECH_CODE)] {
            if codigo == 0 {
                continue;
            }
            let mut ctx = 0u32;
            loop {
                let (mut m, mut buf) = (0u32, Buffer::vazio());
                let r = unsafe { (self.display_status)(&mut m, codigo, tipo, std::ptr::null(), &mut ctx, &mut buf) };
                // O MIT às vezes conta o `\0` do fim no tamanho.
                let texto = String::from_utf8_lossy(&unsafe { self.tomar(&mut buf) }).trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string();
                if r != COMPLETE || texto.is_empty() {
                    break;
                }
                partes.push(texto);
                if ctx == 0 {
                    break;
                }
            }
        }
        motivo(&partes.join(": "))
    }

    fn importar(&self, texto: &str, tipo: &'static [u8]) -> Result<Nome, String> {
        let mut nome: Nome = std::ptr::null_mut();
        let mut minor = 0;
        let t = oid(tipo);
        let major = unsafe { (self.import_name)(&mut minor, &Buffer::de(texto.as_bytes()), &t, &mut nome) };
        if major != COMPLETE {
            return Err(self.status(major, minor));
        }
        Ok(nome)
    }

    fn liberar_nome(&self, nome: &mut Nome) {
        if !nome.is_null() {
            let mut minor = 0;
            unsafe { (self.release_name)(&mut minor, nome) };
        }
    }
}

/// O motivo de uma recusa do Kerberos, em português (o texto do MIT, se não
/// for um dos conhecidos).
pub fn motivo(texto: &str) -> String {
    let t = texto.to_lowercase();
    let conhecido = [
        ("preauthentication failed", "usuário ou senha incorretos"),
        ("password incorrect", "usuário ou senha incorretos"),
        // Sem pré-autenticação no KDC, a senha errada só aparece ao decifrar a resposta.
        ("decrypt integrity check failed", "usuário ou senha incorretos"),
        ("no credentials cache", "este computador não tem o login do domínio (entre com usuário e senha)"),
        ("no kerberos credentials", "este computador não tem o login do domínio (entre com usuário e senha)"),
        ("credentials cache file", "este computador não tem o login do domínio (entre com usuário e senha)"),
        // Sem ticket nenhum, o SPNEGO não tem com que negociar.
        ("cannot find mechanisms to negotiate", "este computador não tem o login do domínio (entre com usuário e senha)"),
        ("ticket expired", "o login do domínio venceu (entre de novo ou com usuário e senha)"),
        ("server not found in kerberos database", "o domínio não conhece esta máquina pelo nome (SPN)"),
        ("cannot find kdc", "sem contato com o controlador de domínio"),
        ("cannot contact any kdc", "sem contato com o controlador de domínio"),
        ("clock skew", "os relógios das duas máquinas estão diferentes demais"),
        ("channel binding", "o token veio de outro canal (channel binding)"),
        ("client not found in kerberos database", "usuário desconhecido no domínio"),
        ("revoked", "a conta está desativada ou bloqueada"),
        ("keytab", "esta máquina não tem a chave do domínio (realm join)"),
    ];
    conhecido.iter().find(|(chave, _)| t.contains(chave)).map(|(_, pt)| pt.to_string()).unwrap_or_else(|| texto.to_string())
}

/// O channel binding: só os 32 bytes do canal como dados da aplicação.
fn canal(binding: &[u8; 32]) -> CanalBindings {
    CanalBindings { initiator_addrtype: 0, initiator_address: Buffer::vazio(), acceptor_addrtype: 0, acceptor_address: Buffer::vazio(), application_data: Buffer::de(binding) }
}

struct Cliente {
    gss: &'static Gss,
    ctx: Ctx,
    alvo: Nome,
    cred: Cred,
    binding: [u8; 32],
}

// Os ponteiros do GSSAPI são de um contexto só, usado por uma thread de cada vez.
unsafe impl Send for Cliente {}

impl Cliente {
    fn novo(alvo: &str, binding: &[u8; 32], quem: Option<&Credenciais>) -> Result<Self, String> {
        let gss = gss()?;
        let alvo = gss.importar(&format!("host@{alvo}"), OID_HOSTBASED)?;
        let mut cliente = Self { gss, ctx: std::ptr::null_mut(), alvo, cred: std::ptr::null_mut(), binding: *binding };
        if let Some(c) = quem {
            // `EMPRESA\joao` vira `joao@EMPRESA` (o reino em maiúsculas).
            let (usuario, dominio) = c.separar();
            let principal = if dominio.is_empty() { usuario } else { format!("{usuario}@{}", dominio.to_uppercase()) };
            let mut nome = gss.importar(&principal, OID_USUARIO)?;
            let mut senha = c.senha.clone().into_bytes();
            // Pelo SPNEGO, o mesmo mecanismo do `init`: uma credencial só do
            // krb5 o SPNEGO não usa, e cai no ticket do login (ou em nenhum).
            let spnego = oid(OID_SPNEGO);
            let mecs = OidSet { count: 1, elements: &spnego as *const Oid as *mut Oid };
            let mut minor = 0;
            let major = unsafe {
                (gss.acquire_com_senha)(&mut minor, nome, &Buffer::de(&senha), 0, &mecs, C_INITIATE, &mut cliente.cred, std::ptr::null_mut(), std::ptr::null_mut())
            };
            senha.iter_mut().for_each(|b| *b = 0);
            gss.liberar_nome(&mut nome);
            if major != COMPLETE {
                return Err(gss.status(major, minor));
            }
        }
        Ok(cliente)
    }
}

impl Iniciador for Cliente {
    fn passo(&mut self, token: Option<&[u8]>) -> Result<(Option<Vec<u8>>, bool), String> {
        let cb = canal(&self.binding);
        let entrada = token.map(Buffer::de).unwrap_or_else(Buffer::vazio);
        let mut saida = Buffer::vazio();
        let (mut minor, mut flags) = (0u32, 0u32);
        let spnego = oid(OID_SPNEGO);
        let major = unsafe {
            (self.gss.init)(&mut minor, self.cred, &mut self.ctx, self.alvo, &spnego, MUTUAL_FLAG, 0, &cb, &entrada, std::ptr::null_mut(), &mut saida, &mut flags, std::ptr::null_mut())
        };
        let out = unsafe { self.gss.tomar(&mut saida) };
        let out = (!out.is_empty()).then_some(out);
        match major {
            COMPLETE => Ok((out, true)),
            CONTINUE_NEEDED => Ok((out, false)),
            _ => Err(self.gss.status(major, minor)),
        }
    }
}

impl Drop for Cliente {
    fn drop(&mut self) {
        let mut minor = 0;
        unsafe {
            if !self.ctx.is_null() {
                (self.gss.delete)(&mut minor, &mut self.ctx, std::ptr::null_mut());
            }
            if !self.cred.is_null() {
                (self.gss.release_cred)(&mut minor, &mut self.cred);
            }
        }
        self.gss.liberar_nome(&mut self.alvo);
    }
}

/// O aceitador direto (root: lê o `/etc/krb5.keytab`).
struct Servidor {
    gss: &'static Gss,
    ctx: Ctx,
    binding: [u8; 32],
}

unsafe impl Send for Servidor {}

impl Servidor {
    fn novo(binding: &[u8; 32]) -> Result<Self, String> {
        Ok(Self { gss: gss()?, ctx: std::ptr::null_mut(), binding: *binding })
    }

    /// O principal (`joao@EMPRESA.LOCAL`) e os grupos do usuário local dele.
    fn identidade(&self, nome: Nome) -> Result<(String, Vec<String>), String> {
        let (mut minor, mut buf) = (0u32, Buffer::vazio());
        let major = unsafe { (self.gss.display_name)(&mut minor, nome, &mut buf, std::ptr::null_mut()) };
        if major != COMPLETE {
            return Err(self.gss.status(major, minor));
        }
        let principal = String::from_utf8_lossy(&unsafe { self.gss.tomar(&mut buf) }).to_string();
        // O usuário local (o sssd mapeia o do AD); sem ele, os grupos ficam vazios.
        let mut local = Buffer::vazio();
        let major = unsafe { (self.gss.localname)(&mut minor, nome, std::ptr::null(), &mut local) };
        let local = if major == COMPLETE { String::from_utf8_lossy(&unsafe { self.gss.tomar(&mut local) }).to_string() } else { String::new() };
        let grupos = if local.is_empty() { Vec::new() } else { grupos_do_usuario(&local) };
        Ok((principal, grupos))
    }
}

impl Aceitador for Servidor {
    fn passo(&mut self, token: &[u8]) -> Result<PassoHost, String> {
        let cb = canal(&self.binding);
        let mut saida = Buffer::vazio();
        let mut nome: Nome = std::ptr::null_mut();
        let mut mec: *const Oid = std::ptr::null();
        let (mut minor, mut flags) = (0u32, 0u32);
        let major = unsafe {
            (self.gss.accept)(
                &mut minor,
                &mut self.ctx,
                std::ptr::null_mut(),
                &Buffer::de(token),
                &cb,
                &mut nome,
                &mut mec,
                &mut saida,
                &mut flags,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        let out = unsafe { self.gss.tomar(&mut saida) };
        let r = match major {
            CONTINUE_NEEDED => Ok(PassoHost::Continua(out)),
            COMPLETE => {
                let kerberos = !mec.is_null() && {
                    let m = unsafe { &*mec };
                    let bytes = unsafe { std::slice::from_raw_parts(m.elements as *const u8, m.length as usize) };
                    bytes == OID_KRB5 || bytes == OID_KRB5_MS
                };
                self.identidade(nome).map(|(usuario, grupos)| PassoHost::Pronto { resposta: (!out.is_empty()).then_some(out), quem: Autenticado { usuario, grupos, kerberos } })
            }
            _ => Err(self.gss.status(major, minor)),
        };
        self.gss.liberar_nome(&mut nome);
        r
    }
}

impl Drop for Servidor {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            let mut minor = 0;
            unsafe { (self.gss.delete)(&mut minor, &mut self.ctx, std::ptr::null_mut()) };
        }
    }
}

// ---------------------------------------------------------------------------
// Os grupos pelo NSS (o sssd traz os do AD)
// ---------------------------------------------------------------------------

#[repr(C)]
struct Passwd {
    pw_name: *mut c_char,
    pw_passwd: *mut c_char,
    pw_uid: u32,
    pw_gid: u32,
    pw_gecos: *mut c_char,
    pw_dir: *mut c_char,
    pw_shell: *mut c_char,
}

#[repr(C)]
struct Group {
    gr_name: *mut c_char,
    gr_passwd: *mut c_char,
    gr_gid: u32,
    gr_mem: *mut *mut c_char,
}

unsafe extern "C" {
    fn getpwnam_r(name: *const c_char, pwd: *mut Passwd, buf: *mut c_char, len: usize, result: *mut *mut Passwd) -> c_int;
    fn getgrouplist(user: *const c_char, group: u32, groups: *mut u32, ngroups: *mut c_int) -> c_int;
    fn getgrgid_r(gid: u32, grp: *mut Group, buf: *mut c_char, len: usize, result: *mut *mut Group) -> c_int;
}

/// Os nomes dos grupos de `usuario` (o primário e os outros).
pub fn grupos_do_usuario(usuario: &str) -> Vec<String> {
    let Ok(nome) = CString::new(usuario) else { return Vec::new() };
    let mut buf = vec![0 as c_char; 16 * 1024];
    let mut pwd: Passwd = unsafe { std::mem::zeroed() };
    let mut res: *mut Passwd = std::ptr::null_mut();
    if unsafe { getpwnam_r(nome.as_ptr(), &mut pwd, buf.as_mut_ptr(), buf.len(), &mut res) } != 0 || res.is_null() {
        return Vec::new();
    }
    let mut gids = vec![0u32; 256];
    let mut n = gids.len() as c_int;
    if unsafe { getgrouplist(nome.as_ptr(), pwd.pw_gid, gids.as_mut_ptr(), &mut n) } < 0 {
        // Mais grupos que o espaço: `n` diz quantos.
        gids = vec![0u32; n.max(0) as usize];
        if unsafe { getgrouplist(nome.as_ptr(), pwd.pw_gid, gids.as_mut_ptr(), &mut n) } < 0 {
            return Vec::new();
        }
    }
    gids.truncate(n.max(0) as usize);
    gids.into_iter()
        .filter_map(|gid| {
            let mut grp: Group = unsafe { std::mem::zeroed() };
            let mut res: *mut Group = std::ptr::null_mut();
            (unsafe { getgrgid_r(gid, &mut grp, buf.as_mut_ptr(), buf.len(), &mut res) } == 0 && !res.is_null())
                .then(|| unsafe { CStr::from_ptr(grp.gr_name) }.to_string_lossy().into_owned())
        })
        .collect()
}

// ---------------------------------------------------------------------------
// O ajudante: o serviço root aceita os tokens para o agente da sessão
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
enum Pedido {
    Comecar { binding: [u8; 32] },
    Token(Vec<u8>),
}

#[derive(Debug, Serialize, Deserialize)]
enum Resposta {
    Pronto,
    Continua(Vec<u8>),
    Fim { resposta: Option<Vec<u8>>, quem: Autenticado },
    Erro(String),
}

/// Maior mensagem aceita no socket (um token do Kerberos com o PAC cabe com folga).
const MAX_MSG: usize = 256 * 1024;

fn escrever<T: Serialize>(s: &mut impl Write, v: &T) -> std::io::Result<()> {
    let bytes = postcard::to_stdvec(v).map_err(std::io::Error::other)?;
    s.write_all(&(bytes.len() as u32).to_le_bytes())?;
    s.write_all(&bytes)
}

fn ler<T: for<'de> Deserialize<'de>>(s: &mut impl Read) -> std::io::Result<T> {
    let mut n = [0u8; 4];
    s.read_exact(&mut n)?;
    let n = u32::from_le_bytes(n) as usize;
    if n > MAX_MSG {
        return Err(std::io::Error::other("mensagem grande demais"));
    }
    let mut bytes = vec![0u8; n];
    s.read_exact(&mut bytes)?;
    postcard::from_bytes(&bytes).map_err(std::io::Error::other)
}

/// O agente pede ao serviço root.
struct Ajudante {
    sock: UnixStream,
}

impl Ajudante {
    fn conectar(binding: &[u8; 32]) -> Result<Self, String> {
        let mut sock = UnixStream::connect(SOCKET).map_err(|e| format!("o serviço reflex-login não responde ({e}): ative o acesso de novo nesta máquina"))?;
        let _ = sock.set_read_timeout(Some(Duration::from_secs(30)));
        escrever(&mut sock, &Pedido::Comecar { binding: *binding }).map_err(|e| e.to_string())?;
        match ler::<Resposta>(&mut sock).map_err(|e| e.to_string())? {
            Resposta::Pronto => Ok(Self { sock }),
            Resposta::Erro(e) => Err(e),
            outra => Err(format!("reflex-login respondeu {outra:?}")),
        }
    }
}

impl Aceitador for Ajudante {
    fn passo(&mut self, token: &[u8]) -> Result<PassoHost, String> {
        escrever(&mut self.sock, &Pedido::Token(token.to_vec())).map_err(|e| e.to_string())?;
        match ler::<Resposta>(&mut self.sock).map_err(|e| e.to_string())? {
            Resposta::Continua(t) => Ok(PassoHost::Continua(t)),
            Resposta::Fim { resposta, quem } => Ok(PassoHost::Pronto { resposta, quem }),
            Resposta::Erro(e) => Err(e),
            Resposta::Pronto => Err("reflex-login fora de ordem".into()),
        }
    }
}

/// Uma conexão do agente: um aceitador direto, passo a passo.
fn atender(mut sock: UnixStream) {
    let _ = sock.set_read_timeout(Some(Duration::from_secs(60)));
    let mut servidor = match ler::<Pedido>(&mut sock) {
        Ok(Pedido::Comecar { binding }) => match Servidor::novo(&binding) {
            Ok(s) => {
                let _ = escrever(&mut sock, &Resposta::Pronto);
                s
            }
            Err(e) => {
                let _ = escrever(&mut sock, &Resposta::Erro(e));
                return;
            }
        },
        _ => return,
    };
    while let Ok(Pedido::Token(t)) = ler::<Pedido>(&mut sock) {
        let (resposta, fim) = match servidor.passo(&t) {
            Ok(PassoHost::Continua(t)) => (Resposta::Continua(t), false),
            Ok(PassoHost::Pronto { resposta, quem }) => (Resposta::Fim { resposta, quem }, true),
            Err(e) => (Resposta::Erro(e), true),
        };
        if escrever(&mut sock, &resposta).is_err() || fim {
            return;
        }
    }
}

/// Serve o [`SOCKET`] numa thread (o serviço `reflex-login`, como root). O
/// socket é de todos: ele só confere tokens feitos para esta máquina e diz de
/// quem são, sem segredo nenhum.
pub fn servir_ajudante() -> Result<(), String> {
    let pasta = std::path::Path::new(SOCKET).parent().unwrap_or(std::path::Path::new("/run"));
    std::fs::create_dir_all(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let _ = std::fs::remove_file(SOCKET);
    let ouvinte = UnixListener::bind(SOCKET).map_err(|e| format!("{SOCKET}: {e}"))?;
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(pasta, std::fs::Permissions::from_mode(0o755));
    let _ = std::fs::set_permissions(SOCKET, std::fs::Permissions::from_mode(0o666));
    std::thread::Builder::new()
        .name("dominio".into())
        .spawn(move || {
            for sock in ouvinte.incoming().flatten() {
                let _ = std::thread::Builder::new().name("dominio-conexao".into()).spawn(move || atender(sock));
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kerberos_refusals_are_explained() {
        assert_eq!(motivo("Unspecified GSS failure: Preauthentication failed"), "usuário ou senha incorretos");
        assert_eq!(motivo("No credentials were supplied: Decrypt integrity check failed"), "usuário ou senha incorretos");
        assert!(motivo("No credentials were supplied: SPNEGO cannot find mechanisms to negotiate").contains("usuário e senha"));
        assert!(motivo("No Kerberos credentials available (default cache: KCM:)").contains("usuário e senha"));
        assert!(motivo("Server not found in Kerberos database").contains("SPN"));
        assert_eq!(motivo("algo novo"), "algo novo");
    }

    #[test]
    fn root_is_in_its_own_group() {
        assert!(grupos_do_usuario("root").iter().any(|g| g == "root"));
        assert!(grupos_do_usuario("ninguem-com-esse-nome").is_empty());
    }

    #[test]
    fn helper_messages_roundtrip() {
        let mut buf = Vec::new();
        let quem = Autenticado { usuario: "joao@EMPRESA.LOCAL".into(), grupos: vec!["suporte".into()], kerberos: true };
        escrever(&mut buf, &Resposta::Fim { resposta: Some(vec![1, 2]), quem: quem.clone() }).unwrap();
        match ler::<Resposta>(&mut buf.as_slice()).unwrap() {
            Resposta::Fim { resposta, quem: q } => assert!(resposta == Some(vec![1, 2]) && q == quem),
            outra => panic!("{outra:?}"),
        }
        let mut grande = (MAX_MSG as u32 + 1).to_le_bytes().to_vec();
        grande.extend([0u8; 8]);
        assert!(ler::<Resposta>(&mut grande.as_slice()).is_err());
    }
}
