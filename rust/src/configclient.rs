//! Cliente síncrono do canal de configuração (§5.3). A aba "Esta máquina" usa
//! isto pra falar com o serviço (no Linux, o agente): abre o pipe nomeado (no
//! Linux, o socket Unix), manda um [`ConfigRequest`] e lê o
//! [`ConfigResponse`], com o mesmo enquadramento `u32`+corpo do serviço.
//!
//! Síncrono (std) de propósito: roda nas respostas de evento da interface, sem
//! runtime async. Se o serviço não está instalado/rodando, abrir falha e a aba
//! mostra "acesso desativado".

use std::io::Write;

use crate::proto::frame;
use crate::proto::msg::{AdminRequest, AdminResponse, ConfigRequest, ConfigResponse, MachineStatus};

#[derive(Debug)]
pub enum ConfigError {
    NotRunning,
    Io(String),
    Protocol(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotRunning => write!(f, "o serviço não está em execução"),
            ConfigError::Io(e) => write!(f, "comunicação com o serviço: {e}"),
            ConfigError::Protocol(e) => write!(f, "resposta inesperada: {e}"),
        }
    }
}

/// Windows: o pipe nomeado do serviço.
#[cfg(windows)]
fn connect() -> Result<std::fs::File, ConfigError> {
    std::fs::OpenOptions::new().read(true).write(true).open(crate::platform::paths::CONFIG_PIPE).map_err(|_| ConfigError::NotRunning)
}

/// Linux: o socket Unix do agente, na pasta da sessão do usuário.
#[cfg(unix)]
fn connect() -> Result<std::os::unix::net::UnixStream, ConfigError> {
    let stream = std::os::unix::net::UnixStream::connect(crate::platform::paths::config_socket()).map_err(|_| ConfigError::NotRunning)?;
    // O agente responde na hora; sem resposta, a aba não fica esperando para sempre.
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    Ok(stream)
}

/// Uma ida e volta no canal de configuração.
pub fn request(req: &ConfigRequest) -> Result<ConfigResponse, ConfigError> {
    let pipe = connect()?;
    ida_e_volta(pipe, req)
}

/// O gerenciamento: o serviço fala com o gerenciador pela rede, então a
/// resposta pode demorar (chame fora da thread da tela).
pub fn gerencia(p: crate::gerencia::proto::PedidoLocal) -> Result<crate::gerencia::proto::RespostaLocal, ConfigError> {
    let pipe = connect()?;
    #[cfg(unix)]
    let _ = pipe.set_read_timeout(Some(std::time::Duration::from_secs(90)));
    match ida_e_volta(pipe, &ConfigRequest::Gerencia(p))? {
        ConfigResponse::Gerencia(r) => Ok(r),
        ConfigResponse::Admin(AdminResponse::Err(e)) => Err(ConfigError::Protocol(e)),
        other => Err(ConfigError::Protocol(format!("o serviço desta máquina não conhece o gerenciamento (atualize o Reflex): {other:?}"))),
    }
}

fn ida_e_volta<P: std::io::Read + Write>(mut pipe: P, req: &ConfigRequest) -> Result<ConfigResponse, ConfigError> {
    let out = frame::encode(req).map_err(|e| ConfigError::Protocol(e.to_string()))?;
    pipe.write_all(&out).map_err(|e| ConfigError::Io(e.to_string()))?;
    pipe.flush().map_err(|e| ConfigError::Io(e.to_string()))?;
    let body = frame::read_body_sync(&mut pipe).map_err(|e| ConfigError::Io(e.to_string()))?;
    frame::decode(&body).map_err(|e| ConfigError::Protocol(e.to_string()))
}

/// Atalhos tipados.
pub fn status() -> Result<MachineStatus, ConfigError> {
    match request(&ConfigRequest::Status)? {
        ConfigResponse::Status(s) => Ok(s),
        ConfigResponse::NeedsAdmin => Err(ConfigError::Protocol("precisa de administrador".into())),
        ConfigResponse::Admin(AdminResponse::Err(e)) => Err(ConfigError::Protocol(e)),
        other => Err(ConfigError::Protocol(format!("{other:?}"))),
    }
}

pub fn admin(req: AdminRequest) -> Result<AdminResponse, ConfigError> {
    match request(&ConfigRequest::Admin(req))? {
        ConfigResponse::Admin(a) => Ok(a),
        ConfigResponse::NeedsAdmin => Ok(AdminResponse::Err("é preciso executar como administrador".into())),
        other => Err(ConfigError::Protocol(format!("{other:?}"))),
    }
}
