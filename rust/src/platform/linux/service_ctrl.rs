//! O serviço do Reflex no systemd do usuário (`reflex.service`, instalado por
//! `install_linux`).

pub use crate::platform::service_state::ServiceState;

/// Nome da unidade do systemd.
pub const SERVICE_NAME: &str = "reflex.service";

/// O estado pelo `systemctl --user show` (sem o systemctl, "não instalado").
/// O `is-active` não serve: responde "inactive" também para a unidade que
/// não existe.
pub fn state() -> ServiceState {
    match std::process::Command::new("systemctl").args(["--user", "show", "-p", "LoadState,ActiveState", SERVICE_NAME]).output() {
        Ok(out) => from_show(&String::from_utf8_lossy(&out.stdout)),
        Err(_) => ServiceState::NotInstalled,
    }
}

/// A resposta do `systemctl show -p LoadState,ActiveState` → estado. Pura.
fn from_show(answer: &str) -> ServiceState {
    let value = |key: &str| answer.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('=')).unwrap_or("");
    if value("LoadState") != "loaded" {
        // "not-found" (sem a unidade), "masked", "error" ou nenhuma resposta.
        return ServiceState::NotInstalled;
    }
    from_is_active(value("ActiveState"))
}

/// O `ActiveState` (o mesmo do `systemctl is-active`) → estado. Pura.
fn from_is_active(answer: &str) -> ServiceState {
    match answer {
        "active" | "reloading" => ServiceState::Running,
        "inactive" | "failed" => ServiceState::Stopped,
        "activating" | "deactivating" => ServiceState::Other,
        _ => ServiceState::NotInstalled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn systemctl_answers_become_states() {
        assert_eq!(from_is_active("active"), ServiceState::Running);
        assert_eq!(from_is_active("failed"), ServiceState::Stopped);
        assert_eq!(from_is_active("activating"), ServiceState::Other);
        assert_eq!(from_is_active("unknown"), ServiceState::NotInstalled);
    }

    #[test]
    fn a_missing_unit_is_not_installed_even_though_it_is_inactive() {
        assert_eq!(from_show("LoadState=not-found\nActiveState=inactive\n"), ServiceState::NotInstalled);
        assert_eq!(from_show("LoadState=loaded\nActiveState=inactive\n"), ServiceState::Stopped);
        assert_eq!(from_show("ActiveState=active\nLoadState=loaded\n"), ServiceState::Running);
        assert_eq!(from_show(""), ServiceState::NotInstalled);
    }
}
