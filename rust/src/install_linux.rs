//! Instalar o lado controlado no Linux (docs/linux.md): um serviço do usuário
//! no systemd que roda `reflex --agent` junto com a sessão gráfica (o agente
//! precisa do D-Bus dela pra falar com o Mutter), sem root; e, com a senha de
//! administrador (o `pkexec`), o serviço da tela de login, do sistema, que
//! atende enquanto ninguém entrou (`reflex --login-service`).
//!
//! | `--install`         | cria e liga o serviço do usuário; pede o da tela de login |
//! | `--uninstall`       | desliga e apaga os dois (os dados ficam) |
//! | `--install-login`   | root: o serviço da tela de login (`pkexec`) |
//! | `--uninstall-login` | root: tira o serviço da tela de login |

use std::path::{Path, PathBuf};

use crate::hoststore;
use crate::platform::paths;
use crate::platform::service_ctrl::SERVICE_NAME;

/// A unidade do systemd do usuário. Pura.
pub fn unit_text(exe: &Path) -> String {
    format!(
        "[Unit]\n\
         Description=Reflex (acesso remoto a esta sessão)\n\
         PartOf=graphical-session.target\n\
         After=graphical-session.target\n\
         \n\
         [Service]\n\
         ExecStart=\"{}\" --agent\n\
         Restart=on-failure\n\
         RestartSec=3\n\
         \n\
         [Install]\n\
         WantedBy=graphical-session.target\n",
        exe.display()
    )
}

/// O serviço da tela de login, do sistema.
pub const LOGIN_SERVICE: &str = "reflex-login.service";
const LOGIN_UNIT: &str = "/etc/systemd/system/reflex-login.service";
/// Onde o serviço da tela de login grava o log (fora da pasta do usuário).
const LOGIN_LOG_DIR: &str = "/var/log/reflex";

/// A unidade do serviço da tela de login: root, com o HOME do usuário (os
/// cadastros dele, só lidos) e o log em [`LOGIN_LOG_DIR`]. Pura.
pub fn login_unit_text(exe: &Path, user: &str, home: &str) -> String {
    format!(
        "[Unit]\n\
         Description=Reflex (entrar pela tela de login)\n\
         After=network-online.target display-manager.service\n\
         Wants=network-online.target\n\
         \n\
         [Service]\n\
         ExecStart=\"{}\" --login-service {user}\n\
         Environment=HOME={home}\n\
         Environment={}={LOGIN_LOG_DIR}\n\
         Restart=always\n\
         RestartSec=2\n\
         \n\
         [Install]\n\
         WantedBy=multi-user.target\n",
        exe.display(),
        crate::logger::LOG_DIR_VAR
    )
}

/// Nome de usuário válido para a linha da unidade (sem espaço nem aspas). Pura.
fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '@'))
}

fn system_ctl(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("systemctl").args(args).output().map_err(|e| format!("systemctl: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("systemctl {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim())) }
}

/// Root (pelo `pkexec`): cria e liga o serviço da tela de login para `user`.
pub fn install_login(user: &str, home: &str) -> Result<(), String> {
    if !safe_name(user) || !home.starts_with('/') || home.contains(['"', '\n', ' ']) {
        return Err(format!("usuário ou pasta inválidos: {user} {home}"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(LOGIN_LOG_DIR).map_err(|e| format!("{LOGIN_LOG_DIR}: {e} (precisa de administrador)"))?;
    std::fs::write(LOGIN_UNIT, login_unit_text(&exe, user, home)).map_err(|e| format!("{LOGIN_UNIT}: {e} (precisa de administrador)"))?;
    system_ctl(&["daemon-reload"])?;
    system_ctl(&["enable", "--now", LOGIN_SERVICE])?;
    println!("Serviço da tela de login ligado para {user} ({LOGIN_UNIT}).");
    Ok(())
}

/// Root (pelo `pkexec`): desliga e apaga o serviço da tela de login.
pub fn uninstall_login() -> Result<(), String> {
    let _ = system_ctl(&["disable", "--now", LOGIN_SERVICE]);
    if Path::new(LOGIN_UNIT).exists() {
        std::fs::remove_file(LOGIN_UNIT).map_err(|e| format!("{LOGIN_UNIT}: {e} (precisa de administrador)"))?;
    }
    let _ = system_ctl(&["daemon-reload"]);
    Ok(())
}

/// Pede ao `pkexec` (a senha de administrador, na janela do sistema) para
/// rodar este executável com `args` como root.
fn pkexec(args: &[&str]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let out = std::process::Command::new("pkexec").arg(&exe).args(args).output().map_err(|e| format!("pkexec: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(()),
        // 126: a pessoa cancelou ou não autorizou; 127: sem quem pergunte (sem sessão gráfica).
        Some(126) | Some(127) => Err("a senha de administrador não foi dada".into()),
        _ => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
    }
}

/// O usuário desta sessão e a pasta dele.
fn this_user() -> Result<(String, String), String> {
    let user = std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).map_err(|_| "sem USER".to_string())?;
    let home = std::env::var("HOME").map_err(|_| "sem HOME".to_string())?;
    Ok((user, home))
}

/// `~/.config/systemd/user/reflex.service`.
fn unit_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("sem HOME")?;
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(home).join(".config"));
    Ok(config.join("systemd").join("user").join(SERVICE_NAME))
}

fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("systemctl").arg("--user").args(args).output().map_err(|e| format!("systemctl: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("systemctl --user {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()))
    }
}

pub fn install() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // Identidade e store já agora, pra o --status funcionar antes da 1ª conexão.
    hoststore::open_store()?;
    let fp = hoststore::machine_fingerprint()?;
    let unit = unit_path()?;
    if let Some(dir) = unit.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&unit, unit_text(&exe)).map_err(|e| format!("{}: {e}", unit.display()))?;
    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", "--now", SERVICE_NAME])?;
    println!("Serviço do usuário instalado e ligado ({}).", unit.display());
    // A tela de login (antes de alguém entrar) precisa de um serviço do
    // sistema: pede a senha de administrador. Sem ela, o resto funciona.
    match this_user().and_then(|(user, home)| pkexec(&["--install-login", &user, &home])) {
        Ok(()) => println!("Acesso pela tela de login ligado."),
        Err(e) => println!("Acesso pela tela de login não ligado ({e}); com a sessão aberta tudo funciona."),
    }
    println!("ID desta máquina: {fp}");
    println!("Cadastre quem vai acessar com: reflex --add-user <ID> <nome> <master|full|view>");
    println!("Com o firewall (ufw) ligado, libere a porta: sudo ufw allow {}/udp && sudo ufw allow {}/tcp", crate::proto::DEFAULT_PORT, crate::proto::DEFAULT_PORT);
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    let unit = unit_path()?;
    let _ = systemctl(&["disable", "--now", SERVICE_NAME]);
    if unit.exists() {
        std::fs::remove_file(&unit).map_err(|e| format!("{}: {e}", unit.display()))?;
    }
    let _ = systemctl(&["daemon-reload"]);
    if Path::new(LOGIN_UNIT).exists()
        && let Err(e) = pkexec(&["--uninstall-login"])
    {
        println!("O serviço da tela de login ficou ({e}).");
    }
    println!("Serviço removido. Os dados ficam em {}", paths::machine_dir().display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_runs_the_agent_with_the_graphical_session() {
        let t = unit_text(Path::new("/opt/reflex/reflex"));
        assert!(t.contains("ExecStart=\"/opt/reflex/reflex\" --agent\n"), "{t}");
        assert!(t.contains("WantedBy=graphical-session.target"));
        assert!(t.contains("PartOf=graphical-session.target"));
    }

    #[test]
    fn the_login_unit_runs_as_root_with_the_users_data_and_logs_outside() {
        let t = login_unit_text(Path::new("/opt/reflex-remoto/Reflex"), "ana", "/home/ana");
        assert!(t.contains("ExecStart=\"/opt/reflex-remoto/Reflex\" --login-service ana\n"), "{t}");
        assert!(t.contains("Environment=HOME=/home/ana\n") && t.contains("Environment=REFLEX_LOG_DIR=/var/log/reflex\n"), "{t}");
        assert!(t.contains("Restart=always") && t.contains("WantedBy=multi-user.target") && !t.contains("User="));
    }

    #[test]
    fn only_plain_user_names_go_into_the_unit() {
        assert!(safe_name("ana.maria") && safe_name("joao_2"));
        assert!(!safe_name("ana maria") && !safe_name("x\"; rm") && !safe_name(""));
    }
}
