//! Modo `--agent` (§4.1): o servidor do host — escuta QUIC/TCP, autentica,
//! captura e injeta input.
//!
//! - Windows: roda na sessão do console como SYSTEM (o serviço o lança), e
//!   assim enxerga a tela de login (DXGI) e injeta input nela;
//! - Linux: roda como o usuário da sessão gráfica (o systemd do usuário o
//!   lança) e fala com o Mutter pelo D-Bus dela.

use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use crate::host::server::{self, HostDeps};
use crate::media::caps;
use crate::net::{Listener, LocalCert};
use crate::platform::secret::Scope;
use crate::platform::paths;
use crate::proto::DEFAULT_PORT;

use crate::hoststore::{hostname, open_store};
use crate::identity_store::load_or_create_identity;

/// O certificado desta máquina (o ID dela): o host e o gerenciador.
pub(crate) fn machine_cert() -> Result<LocalCert, String> {
    let dir = paths::machine_dir();
    let name = hostname();
    let id = load_or_create_identity(&dir.join("identity.bin"), &name, Scope::Machine)?;
    Ok(LocalCert { cert_der: id.cert_der, key_der: id.key_der })
}

pub fn run() -> i32 {
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            log::error!("runtime: {e}");
            return 1;
        }
    };
    rt.block_on(async {
        match serve().await {
            Ok(()) => 0,
            Err(e) => {
                log::error!("agente: {e}");
                1
            }
        }
    })
}

async fn serve() -> Result<(), String> {
    // Linux: a sessão do Mutter abre já (no login a tela está desbloqueada; com
    // ela bloqueada o GNOME não deixaria) e fica aberta.
    #[cfg(target_os = "linux")]
    {
        if let Err(e) = crate::platform::mutter::shared() {
            log::warn!("sessão de acesso remoto: {e} (tenta de novo na 1ª conexão)");
        }
        // A aba "Esta máquina" fala com o agente (no Windows, com o serviço).
        std::thread::spawn(crate::config_pipe::serve);
        // O gerenciamento: o elo com o gerenciador e, se houver, o gerenciador daqui.
        std::thread::spawn(crate::gerencia::maquina::rodar);
    }
    let cert = machine_cert()?;
    let store = open_store()?;
    let port = store.load().map_err(|e| e.to_string())?.config.port;
    let addr = std::net::SocketAddr::new([0, 0, 0, 0].into(), if port == 0 { DEFAULT_PORT } else { port });
    let listener = Listener::bind(addr, &cert).await.map_err(|e| e.to_string())?;
    log::info!("agente escutando em {addr}");

    let deps = Arc::new(HostDeps {
        store,
        machine_name: hostname(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        encoders: caps::encoders().iter().map(|c| c.cap).collect(),
        monitors: Arc::new(crate::host::screen::monitors),
        // A confirmação do usuário local: a janela de pergunta na sessão dele
        // (`--confirmar`, numa thread: espera a resposta). Sem ninguém, nega.
        confirm: Arc::new(|grant| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let pedido = crate::confirmacao::Pedido { nome: grant.name, nivel: grant.level };
            std::thread::spawn(move || {
                let _ = tx.send(crate::confirmacao::perguntar(&pedido));
            });
            rx
        }),
        next_session_id: Arc::new(AtomicU64::new(0)),
        // Clipboard e arquivos: pelo processo do usuário desta sessão (Windows).
        #[cfg(windows)]
        user: Some(crate::host::user_bridge::UserBridge::start(crate::platform::session::current_session())),
        #[cfg(not(windows))]
        user: None,
        hub: Arc::default(),
        invites: true,
        dominio: Arc::new(crate::platform::negociar::dominio_host),
    });
    server::serve(listener, deps).await;
    Ok(())
}

/// Linux: o serviço da tela de login (`--login-service <usuário>`, root, pelo
/// systemd do sistema). Enquanto `user` não tem sessão gráfica, atende na
/// porta do Reflex: quem tem acesso à tela bloqueada recebe "tela de login",
/// manda a senha, e o serviço entra na sessão (PAM + GDM). Com a sessão aberta,
/// sai: o systemd o reinicia esperando, e o agente da sessão fica com a porta.
#[cfg(target_os = "linux")]
pub fn run_login(user: &str) -> i32 {
    crate::platform::lock::set_login_user(user);
    crate::platform::gdm::restore_leftover();
    // A conta do domínio: o agente da sessão (sem root) pede aqui.
    if let Err(e) = crate::platform::negociar::servir_ajudante() {
        log::warn!("conta do domínio para o agente: {e}");
    }
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            log::error!("runtime: {e}");
            return 1;
        }
    };
    rt.block_on(async {
        match serve_login().await {
            Ok(()) => 0,
            Err(e) => {
                log::error!("tela de login: {e}");
                1
            }
        }
    })
}

/// A sessão gráfica do usuário está aberta? (fora da thread do runtime: D-Bus).
#[cfg(target_os = "linux")]
async fn session_open() -> bool {
    tokio::task::spawn_blocking(crate::platform::lock::session_open).await.unwrap_or(false)
}

#[cfg(target_os = "linux")]
async fn serve_login() -> Result<(), String> {
    use crate::auth::store::{FileStorage, ReadOnly, SignedFile};
    let pause = || tokio::time::sleep(std::time::Duration::from_secs(2));
    // Com a sessão aberta, o agente dela atende.
    while session_open().await {
        pause().await;
    }
    // Os cadastros e a identidade são os do agente (a pasta do usuário, pelo
    // HOME da unidade), só lidos: um arquivo de root ali não abriria mais para ele.
    let dir = paths::machine_dir();
    if !dir.join("store.json").exists() {
        return Err(format!("{} não tem os cadastros: ative o acesso nesta máquina primeiro", dir.display()));
    }
    let secret = crate::identity_store::load_or_create_secret(&dir.join("secret.bin"))?;
    let store = SignedFile::new(ReadOnly(FileStorage { path: dir.join("store.json") }), secret);
    let cert = machine_cert()?;
    let port = store.load().map_err(|e| e.to_string())?.config.port;
    let addr = std::net::SocketAddr::new([0, 0, 0, 0].into(), if port == 0 { DEFAULT_PORT } else { port });
    // O agente que acabou de sair pode ainda estar soltando a porta.
    let listener = loop {
        match Listener::bind(addr, &cert).await {
            Ok(l) => break l,
            Err(_) if session_open().await => return Ok(()),
            Err(_) => pause().await,
        }
    };
    log::info!("tela de login: ninguém entrou; escutando em {addr}");
    let deps = Arc::new(HostDeps {
        store,
        machine_name: hostname(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        encoders: caps::encoders().iter().map(|c| c.cap).collect(),
        // Sem sessão não há tela: o viewer recebe só o pedido da senha.
        monitors: Arc::new(Vec::new),
        // Ninguém na máquina para perguntar: quem não é cadastrado não entra.
        confirm: Arc::new(|_| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = tx.send(false);
            rx
        }),
        next_session_id: Arc::new(AtomicU64::new(0)),
        user: None,
        hub: Arc::default(),
        invites: false,
        dominio: Arc::new(crate::platform::negociar::dominio_host),
    });
    tokio::spawn(server::serve(listener, deps));
    // A sessão abriu (pela senha ou por alguém na máquina): sai, soltando a
    // porta e as conexões (o viewer reconecta no agente da sessão).
    while !session_open().await {
        pause().await;
    }
    log::info!("tela de login: a sessão abriu; o agente dela assume");
    log::logger().flush();
    std::process::exit(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostname_is_not_empty() {
        assert!(!hostname().is_empty());
    }
}
