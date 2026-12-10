//! Servidor do canal de configuração (§5.3). A aba "Esta máquina" conecta
//! aqui.
//!
//! - Windows: o pipe nomeado, no modo `--service`. Leituras (status, listar)
//!   são livres; alterações só de um cliente administrador (conferido por
//!   `pipe::client_is_admin`).
//! - Linux: um socket Unix na pasta da sessão, no `--agent`. O agente roda
//!   como o usuário e os dados são dele; o socket (0600, numa pasta 0700) só
//!   aceita o próprio usuário, que vale como o administrador local.

use crate::auth::admin::{self, NoSessions};
use crate::auth::store::Actor;
use crate::proto::msg::{ConfigRequest, ConfigResponse};

#[cfg(windows)]
pub use windows_pipe::serve;
#[cfg(unix)]
pub use unix_socket::serve;

#[cfg(unix)]
mod unix_socket {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};

    use super::{respond, Actor, ConfigRequest};
    use crate::proto::frame;

    /// Laço do servidor (bloqueante — chame numa thread).
    pub fn serve() {
        let path = crate::platform::paths::config_socket();
        // O socket de um agente anterior que não saiu limpo.
        let _ = std::fs::remove_file(&path);
        let listener = match UnixListener::bind(&path) {
            Ok(l) => l,
            Err(e) => {
                log::error!("socket de configuração {}: {e}", path.display());
                return;
            }
        };
        if let Err(e) = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)) {
            log::warn!("permissão de {}: {e}", path.display());
        }
        log::info!("configuração em {}", path.display());
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || handle_client(stream));
        }
    }

    fn handle_client(mut stream: UnixStream) {
        while let Ok(body) = frame::read_body_sync(&mut stream) {
            let Ok(req) = frame::decode::<ConfigRequest>(&body) else { break };
            let Ok(out) = frame::encode(&respond(req, &Actor::LocalAdmin)) else { break };
            if stream.write_all(&out).is_err() {
                break;
            }
        }
    }
}

#[cfg(windows)]
mod windows_pipe {
    use super::{respond, Actor, ConfigRequest};
    use crate::platform::paths::CONFIG_PIPE;
    use crate::platform::pipe::{self};
    use crate::proto::frame;
    use tokio::net::windows::named_pipe::NamedPipeServer;

    /// Laço do servidor de pipe (bloqueante — chame numa thread).
    pub fn serve() {
        let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(rt) => rt,
            Err(e) => {
                log::error!("runtime do pipe: {e}");
                return;
            }
        };
        rt.block_on(async {
            let mut first = true;
            loop {
                let server = match pipe::create_server(CONFIG_PIPE, first, pipe::CONFIG_PIPE_SDDL) {
                    Ok(s) => s,
                    Err(e) => {
                        log::error!("pipe {CONFIG_PIPE}: {e}");
                        return;
                    }
                };
                first = false;
                if server.connect().await.is_err() {
                    continue;
                }
                tokio::spawn(handle_client(server));
            }
        });
    }

    async fn handle_client(mut server: NamedPipeServer) {
        // Admin é por conexão: a identidade do cliente não muda no meio.
        let is_admin = pipe::client_is_admin(&server);
        let actor = if is_admin { Actor::LocalAdmin } else { Actor::LocalUser };

        loop {
            let body = match pipe::read_frame(&mut server).await {
                Ok(b) => b,
                Err(_) => break,
            };
            let req: ConfigRequest = match frame::decode(&body) {
                Ok(r) => r,
                Err(_) => break,
            };
            // O gerenciamento fala com a rede e deriva senhas: fora da thread do pipe.
            let quem = actor.clone();
            let Ok(resp) = tokio::task::spawn_blocking(move || respond(req, &quem)).await else { break };
            let Ok(out) = frame::encode_body(&resp) else { break };
            if pipe::write_frame(&mut server, &out).await.is_err() {
                break;
            }
        }
    }
}

fn respond(req: ConfigRequest, actor: &Actor) -> ConfigResponse {
    let now = crate::auth::unix_now();
    match req {
        ConfigRequest::Status => match crate::hoststore::status(now) {
            Ok(s) => ConfigResponse::Status(s),
            Err(e) => ConfigResponse::Admin(crate::proto::msg::AdminResponse::Err(e)),
        },
        ConfigRequest::Admin(a) => {
            let store = match crate::hoststore::open_store() {
                Ok(s) => s,
                Err(e) => return ConfigResponse::Admin(crate::proto::msg::AdminResponse::Err(e)),
            };
            ConfigResponse::Admin(admin::handle(&store, actor, &NoSessions, a, now))
        }
        ConfigRequest::Gerencia(p) => ConfigResponse::Gerencia(crate::gerencia::maquina::pedido_local(p, actor)),
    }
}
