//! A tela bloqueada da sessão gráfica deste usuário, pelo logind (o D-Bus do
//! sistema). Com ela bloqueada o GNOME recusa a sessão de acesso remoto, então o
//! viewer não vê a tela para digitar a senha: o host recebe a senha, confere
//! pelo PAM e pede ao logind que desbloqueie (o `loginctl unlock-session`; o
//! dono da sessão pode, sem root).

use std::sync::{Mutex, OnceLock};

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedObjectPath;

use crate::platform::lock_state::LockState;

const LOGIN1: &str = "org.freedesktop.login1";
const MANAGER_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";

unsafe extern "C" {
    fn getuid() -> u32;
}

/// A conexão com o D-Bus do sistema, aberta uma vez (o host pergunta o estado
/// a cada segundo).
fn system() -> Result<Connection, String> {
    static CONN: Mutex<Option<Connection>> = Mutex::new(None);
    let mut slot = CONN.lock().map_err(|_| "D-Bus do sistema envenenado".to_string())?;
    if let Some(c) = slot.as_ref() {
        return Ok(c.clone());
    }
    let c = Connection::system().map_err(|e| format!("sem o D-Bus do sistema ({e})"))?;
    *slot = Some(c.clone());
    Ok(c)
}

/// Sessão de gente na frente da tela: classe "user" (não a do GDM) e gráfica. Pura.
pub fn is_graphical(class: &str, kind: &str) -> bool {
    class == "user" && matches!(kind, "wayland" | "x11")
}

/// O serviço da tela de login (`--login-service`): o usuário cuja sessão ele abre.
static LOGIN_USER: OnceLock<String> = OnceLock::new();

/// Liga o modo da tela de login: sem a sessão gráfica de `user`, a tela pede a
/// senha dele para entrar.
pub fn set_login_user(user: &str) {
    let _ = LOGIN_USER.set(user.to_string());
}

/// De quem é a sessão procurada: o agente procura a do próprio usuário; o
/// serviço da tela de login (root), a do usuário configurado.
#[derive(Clone, Copy)]
enum Dono<'a> {
    Uid(u32),
    Nome(&'a str),
}

fn dono() -> Dono<'static> {
    match LOGIN_USER.get() {
        Some(nome) => Dono::Nome(nome),
        None => Dono::Uid(unsafe { getuid() }),
    }
}

/// A sessão gráfica de `dono`: o caminho dela, o usuário e se está bloqueada.
fn graphical_session(conn: &Connection, dono: Dono) -> Result<Option<(OwnedObjectPath, String, bool)>, String> {
    let reply = conn.call_method(Some(LOGIN1), MANAGER_PATH, Some(MANAGER), "ListSessions", &()).map_err(|e| format!("logind: {e}"))?;
    let sessions: Vec<(String, u32, String, String, OwnedObjectPath)> = reply.body().deserialize().map_err(|e| format!("logind: {e}"))?;
    for (_, owner, user, seat, path) in sessions {
        let dela = match dono {
            Dono::Uid(uid) => owner == uid,
            Dono::Nome(nome) => user == nome,
        };
        if !dela || seat.is_empty() {
            continue;
        }
        let (graphical, locked) = {
            let session = Proxy::new(conn, LOGIN1, path.as_str(), SESSION).map_err(|e| format!("logind: {e}"))?;
            let class: String = session.get_property("Class").unwrap_or_default();
            let kind: String = session.get_property("Type").unwrap_or_default();
            (is_graphical(&class, &kind), session.get_property::<bool>("LockedHint").unwrap_or(false))
        };
        if graphical {
            return Ok(Some((path, user, locked)));
        }
    }
    Ok(None)
}

/// O estado da tela (`None`: nenhuma sessão e não é o serviço da tela de
/// login, ou o logind não respondeu). No serviço da tela de login, sem a
/// sessão do usuário, é a tela de login.
pub fn state() -> Option<LockState> {
    let conn = system().ok()?;
    match (graphical_session(&conn, dono()).ok()?, LOGIN_USER.get()) {
        (Some((_, user, locked)), _) => Some(LockState { locked, user, login_screen: false }),
        (None, Some(user)) => Some(LockState { locked: true, user: user.clone(), login_screen: true }),
        (None, None) => None,
    }
}

/// A sessão gráfica procurada está aberta (o serviço da tela de login sai e
/// deixa a porta para o agente dela).
pub fn session_open() -> bool {
    system().ok().and_then(|conn| graphical_session(&conn, dono()).ok()).flatten().is_some()
}

/// Com `password` certa: desbloqueia a sessão (bloqueada) ou, no serviço da
/// tela de login, entra na sessão do usuário (pelo GDM).
pub fn unlock(password: &str) -> Result<(), String> {
    let conn = system()?;
    match graphical_session(&conn, dono())? {
        Some((path, user, locked)) => {
            if !locked {
                return Ok(());
            }
            super::pam::check(&user, password)?;
            conn.call_method(Some(LOGIN1), path.as_str(), Some(SESSION), "Unlock", &()).map_err(|e| format!("o logind não desbloqueou ({e})"))?;
            log::info!("tela de {user} desbloqueada pelo viewer");
            Ok(())
        }
        None => {
            let user = LOGIN_USER.get().ok_or("nenhuma sessão gráfica aberta nesta máquina")?;
            super::pam::check(user, password)?;
            log::info!("senha de {user} conferida: entrando pela tela de login");
            super::gdm::login(user, session_open)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_users_graphical_session_counts() {
        assert!(is_graphical("user", "wayland"));
        assert!(is_graphical("user", "x11"));
        // O GDM (classe greeter) e o SSH (tipo tty) não são a tela do usuário.
        assert!(!is_graphical("greeter", "wayland"));
        assert!(!is_graphical("user", "tty"));
    }
}