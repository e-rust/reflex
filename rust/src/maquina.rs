//! A aba "Esta máquina" (§5.2, §5.3) sem a tela: o que mostrar ([`Resumo`],
//! montado por funções puras) e as idas ao serviço pelo pipe de configuração
//! ([`ler`], [`alternar_compartilhar`]), que rodam fora da thread da tela.

use crate::platform::service_ctrl::{self, ServiceState};
use crate::proto::msg::{AdminRequest, AdminResponse, InviteInfo, MachineStatus, UserInfo};
use crate::proto::perms::Level;
use crate::configclient;
use crate::generated::ListViewItem;

/// Tudo o que a aba mostra, já em texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub servico: String,
    pub id: String,
    pub enderecos: String,
    /// O que o "Copiar" dos endereços põe no clipboard: um endereço por linha
    /// (vazio: nenhum para copiar).
    pub copiar: String,
    /// Os usuários, um item do `ListView` cada (nome; nível e ID).
    pub usuarios: Vec<ListViewItem>,
    pub convite: String,
    pub botao_compartilhar: &'static str,
    /// Dá pra ligar/desligar o compartilhamento (o serviço respondeu).
    pub pode_compartilhar: bool,
    /// O acesso a esta máquina está desligado: mostra o "Ativar acesso".
    pub pode_ativar: bool,
    /// Há um código ativo (a escolha de perguntar vale para o próximo).
    pub compartilhando: bool,
}

/// O que o serviço respondeu (ou não).
pub struct Leitura {
    pub estado: ServiceState,
    pub status: Result<MachineStatus, String>,
    pub usuarios: Vec<UserInfo>,
}

/// Lê o serviço: o estado, o status e os usuários. Bloqueia (pipe): chame fora da tela.
pub fn ler() -> Leitura {
    let estado = service_ctrl::state();
    if estado == ServiceState::NotInstalled {
        return Leitura { estado, status: Err(String::new()), usuarios: Vec::new() };
    }
    let status = configclient::status().map_err(|e| e.to_string());
    let usuarios = match configclient::admin(AdminRequest::ListUsers) {
        Ok(AdminResponse::Users(u)) => u,
        _ => Vec::new(),
    };
    Leitura { estado, status, usuarios }
}

/// Liga ou desliga o compartilhamento de acesso (convite de uso único, controle
/// total); `perguntar`: quem entrar pelo código espera alguém aqui clicar
/// Permitir. `Err` com o motivo. Bloqueia (pipe).
pub fn alternar_compartilhar(perguntar: bool) -> Result<(), String> {
    let ligado = configclient::status().ok().and_then(|s| s.invite).is_some();
    let pedido = AdminRequest::SetSharing { enabled: !ligado, level: Level::FullControl, confirm: perguntar };
    match configclient::admin(pedido) {
        Ok(AdminResponse::Err(e)) => Err(e),
        Ok(_) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Liga o acesso a esta máquina: o `reflex --install` deste executável. No
/// Windows o serviço pede administrador, então o Windows pergunta (UAC) e a
/// instalação roda à parte; no Linux é o serviço do usuário, sem senha.
/// `Err` com o motivo. Bloqueia: chame fora da tela.
pub fn ativar() -> Result<(), String> {
    instalar()?;
    // O serviço acabou de subir: a aba relê quando ele já responde (ou desiste
    // em alguns segundos e mostra o que conseguiu ler).
    for _ in 0..40 {
        if configclient::status().is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    Ok(())
}

/// O `--install` deste executável.
fn instalar() -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        match crate::platform::elevation::run_elevated(&exe, "--install")? {
            0 => Ok(()),
            code => Err(falha_ao_ativar(code, &exe, &crate::logger::log_dir(true).join("install.log"))),
        }
    }
    #[cfg(target_os = "linux")]
    {
        crate::install_linux::install()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err("o acesso a esta máquina ainda não existe neste sistema".into())
    }
}

/// A mensagem quando o `--install` elevado sai com erro: ele roda sem janela,
/// então o motivo fica no log e no terminal. Pura.
#[cfg_attr(not(windows), allow(dead_code))]
fn falha_ao_ativar(code: u32, exe: &std::path::Path, log: &std::path::Path) -> String {
    format!(
        "A instalação do serviço terminou com o código {code}.\n\nO motivo fica em {} ou aparece rodando, num terminal como administrador:\n\"{}\" --install",
        log.display(),
        exe.display()
    )
}

/// O texto do nível de acesso.
pub fn nivel(level: Level) -> &'static str {
    match level {
        Level::Master => "Master",
        Level::FullControl => "Controle total",
        Level::View => "Visualização",
    }
}

/// O aviso, no fim da linha do serviço, de que ninguém administra a máquina.
/// Numa máquina gerenciada o gerenciador é quem administra: a tela tira o aviso.
pub const SEM_MASTER: &str = " — sem master (cadastre um administrador)";

/// O que a aba mostra para uma leitura. Pura.
pub fn resumo(leitura: &Leitura) -> Resumo {
    let servico = format!("Serviço: {}", leitura.estado.label());
    if leitura.estado == ServiceState::NotInstalled {
        return Resumo {
            servico,
            id: "ID desta máquina: — (ative o acesso para gerar)".into(),
            enderecos: "Endereços: —".into(),
            copiar: String::new(),
            usuarios: Vec::new(),
            convite: String::new(),
            botao_compartilhar: "Compartilhar acesso",
            pode_compartilhar: false,
            pode_ativar: true,
            compartilhando: false,
        };
    }
    match &leitura.status {
        Ok(s) => {
            let enderecos = if s.addresses.is_empty() { vec![format!("{}:{}", s.machine_name, s.port)] } else { s.addresses.clone() };
            let (convite, botao) = convite(s.invite.as_ref());
            Resumo {
                servico: if s.has_master { servico } else { format!("{servico}{SEM_MASTER}") },
                id: format!("ID desta máquina: {}", s.fingerprint),
                enderecos: format!("Endereços: {}", enderecos.join("   ")),
                copiar: enderecos.join("\n"),
                usuarios: lista_usuarios(&leitura.usuarios),
                convite,
                botao_compartilhar: botao,
                pode_compartilhar: true,
                pode_ativar: false,
                compartilhando: s.invite.is_some(),
            }
        }
        Err(e) => Resumo {
            servico,
            id: format!("Não foi possível ler o serviço: {e}"),
            enderecos: "Endereços: —".into(),
            copiar: String::new(),
            usuarios: Vec::new(),
            convite: String::new(),
            botao_compartilhar: "Compartilhar acesso",
            pode_compartilhar: false,
            pode_ativar: false,
            compartilhando: false,
        },
    }
}

/// O texto do convite e o do botão (ligado: "Parar de compartilhar").
fn convite(invite: Option<&InviteInfo>) -> (String, &'static str) {
    match invite {
        Some(inv) => {
            let entrada = if inv.confirm { "pergunta aqui antes" } else { "entra sem perguntar" };
            (format!("Código: {}\n{}, {entrada}\nTroca a cada 10 min", inv.code, nivel(inv.level)), "Parar de compartilhar")
        }
        None => (String::new(), "Compartilhar acesso"),
    }
}

/// Os usuários como itens do `ListView`: o nome e, embaixo, `Nível · ID`.
fn lista_usuarios(usuarios: &[UserInfo]) -> Vec<ListViewItem> {
    usuarios.iter().map(|u| ListViewItem { title: u.name.clone(), detail: format!("{} · {}", nivel(u.level), u.access_id) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(invite: Option<InviteInfo>, has_master: bool) -> MachineStatus {
        MachineStatus {
            fingerprint: "ABCD-1234".into(),
            machine_name: "PC-SALA".into(),
            port: 47800,
            has_master,
            user_count: 1,
            invite,
            addresses: vec!["192.168.0.10:47800".into()],
        }
    }

    fn usuario(nome: &str, level: Level) -> UserInfo {
        UserInfo { access_id: "VUNS-P7N6".into(), name: nome.into(), level, perms: Default::default(), confirm: false, last_seen: 0 }
    }

    #[test]
    fn service_not_installed_has_nothing_to_share() {
        let r = resumo(&Leitura { estado: ServiceState::NotInstalled, status: Err(String::new()), usuarios: vec![] });
        assert!(r.id.contains("ative o acesso"));
        assert!(!r.pode_compartilhar);
        assert!(r.pode_ativar);
        assert!(r.usuarios.is_empty());
    }

    #[test]
    fn installed_service_hides_the_activate_button() {
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(None, true)), usuarios: vec![] });
        assert!(!r.pode_ativar);
        let r = resumo(&Leitura { estado: ServiceState::Stopped, status: Err("parado".into()), usuarios: vec![] });
        assert!(!r.pode_ativar);
    }

    #[test]
    fn failed_activation_says_where_to_look() {
        let m = falha_ao_ativar(1, std::path::Path::new(r"C:\Program Files\Reflex\Reflex.exe"), std::path::Path::new(r"C:\ProgramData\Reflex\logs\install.log"));
        assert!(m.contains("código 1"), "{m}");
        assert!(m.contains(r"C:\ProgramData\Reflex\logs\install.log"), "{m}");
        assert!(m.contains(r#""C:\Program Files\Reflex\Reflex.exe" --install"#), "{m}");
    }

    #[test]
    fn running_service_lists_users_and_addresses() {
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(None, true)), usuarios: vec![usuario("Ana; Paula", Level::Master)] });
        assert_eq!(r.id, "ID desta máquina: ABCD-1234");
        assert_eq!(r.enderecos, "Endereços: 192.168.0.10:47800");
        assert_eq!(r.usuarios, [ListViewItem { title: "Ana; Paula".into(), detail: "Master · VUNS-P7N6".into() }]);
        assert_eq!(r.botao_compartilhar, "Compartilhar acesso");
        assert!(r.pode_compartilhar);
    }

    #[test]
    fn active_invite_shows_the_code_and_the_stop_button() {
        let inv = InviteInfo { code: "123-456".into(), level: Level::FullControl, next_rotation: 0, confirm: true };
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(Some(inv.clone()), true)), usuarios: vec![] });
        assert!(r.convite.starts_with("Código: 123-456"));
        assert!(r.convite.contains("pergunta aqui antes"), "{}", r.convite);
        assert_eq!(r.botao_compartilhar, "Parar de compartilhar");
        assert!(r.compartilhando);
        let direto = InviteInfo { confirm: false, ..inv };
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(Some(direto), true)), usuarios: vec![] });
        assert!(r.convite.contains("entra sem perguntar"), "{}", r.convite);
    }

    #[test]
    fn missing_master_is_pointed_out() {
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(None, false)), usuarios: vec![] });
        assert!(r.servico.contains("sem master"));
    }

    #[test]
    fn unreadable_service_shows_the_reason() {
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Err("o serviço não está em execução".into()), usuarios: vec![] });
        assert!(r.id.contains("o serviço não está em execução"));
        assert!(!r.pode_compartilhar);
        assert!(r.copiar.is_empty());
    }

    #[test]
    fn copy_gives_one_address_per_line_or_the_machine_name() {
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(status(None, true)), usuarios: vec![] });
        assert_eq!(r.copiar, "192.168.0.10:47800");
        let varios = MachineStatus { addresses: vec!["192.168.0.10:47800".into(), "10.0.0.5:47800".into()], ..status(None, true) };
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(varios), usuarios: vec![] });
        assert_eq!(r.enderecos, "Endereços: 192.168.0.10:47800   10.0.0.5:47800");
        assert_eq!(r.copiar, "192.168.0.10:47800\n10.0.0.5:47800");
        // Sem endereço de rede: o nome da máquina, que também conecta.
        let sem_rede = MachineStatus { addresses: vec![], ..status(None, true) };
        let r = resumo(&Leitura { estado: ServiceState::Running, status: Ok(sem_rede), usuarios: vec![] });
        assert_eq!(r.copiar, "PC-SALA:47800");
        let r = resumo(&Leitura { estado: ServiceState::NotInstalled, status: Err(String::new()), usuarios: vec![] });
        assert!(r.copiar.is_empty());
    }
}
