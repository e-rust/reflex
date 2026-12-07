//! Entrar na sessão de um usuário pela tela de login do GNOME (o GDM), para o
//! serviço da tela de login do Reflex (root). O GDM não tem um comando "entre
//! como fulano": o serviço liga o login automático dele por um instante,
//! reinicia o GDM (ninguém está logado, nada se perde) e devolve a
//! configuração assim que a sessão abre. A senha já foi conferida pelo PAM.
//!
//! Se o serviço cair no meio, a cópia em [`BACKUP`] volta na próxima partida
//! ([`restore_leftover`]): o login automático nunca fica ligado.

use std::path::Path;
use std::time::{Duration, Instant};

/// Onde fica a configuração do GDM (Debian e Ubuntu; Fedora e outros).
const CONFS: [&str; 2] = ["/etc/gdm3/custom.conf", "/etc/gdm/custom.conf"];
/// A configuração original enquanto o login automático está ligado.
pub const BACKUP: &str = "/var/lib/reflex/gdm-custom.conf";
/// Quanto esperar a sessão abrir depois de reiniciar o GDM.
const WAIT: Duration = Duration::from_secs(45);

/// `conf` com o login automático de `user` na seção `[daemon]` (as chaves que
/// já existiam lá saem; o resto fica igual). Pura.
pub fn with_autologin(conf: &str, user: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_daemon = false;
    let mut found = false;
    for line in conf.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_daemon = t.eq_ignore_ascii_case("[daemon]");
            out.push(line.to_string());
            if in_daemon && !found {
                found = true;
                out.push("AutomaticLoginEnable=True".into());
                out.push(format!("AutomaticLogin={user}"));
            }
            continue;
        }
        let key = t.split('=').next().unwrap_or("").trim();
        if in_daemon && (key.eq_ignore_ascii_case("AutomaticLoginEnable") || key.eq_ignore_ascii_case("AutomaticLogin")) {
            continue;
        }
        out.push(line.to_string());
    }
    if !found {
        out.push("[daemon]".into());
        out.push("AutomaticLoginEnable=True".into());
        out.push(format!("AutomaticLogin={user}"));
    }
    out.join("\n") + "\n"
}

fn conf_path() -> Result<&'static str, String> {
    CONFS.iter().copied().find(|p| Path::new(p).exists()).ok_or_else(|| "a tela de login desta máquina não é o GDM do GNOME (o único suportado)".to_string())
}

/// Um login anterior foi interrompido com o login automático ligado: devolve a
/// configuração original.
pub fn restore_leftover() {
    let Ok(saved) = std::fs::read(BACKUP) else { return };
    match conf_path().and_then(|p| std::fs::write(p, saved).map_err(|e| format!("{p}: {e}"))) {
        Ok(()) => {
            let _ = std::fs::remove_file(BACKUP);
            log::warn!("configuração do GDM devolvida (um login anterior foi interrompido)");
        }
        Err(e) => log::error!("não deu para devolver a configuração do GDM: {e}"),
    }
}

/// Abre a sessão de `user` pela tela de login; `aberta` diz se ela já existe.
/// Bloqueia até a sessão abrir (ou desistir em [`WAIT`]).
pub fn login(user: &str, aberta: impl Fn() -> bool) -> Result<(), String> {
    let path = conf_path()?;
    let original = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    if let Some(dir) = Path::new(BACKUP).parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(BACKUP, &original).map_err(|e| format!("{BACKUP}: {e}"))?;
    let result = abrir(path, &original, user, aberta);
    // Sempre devolve, deu certo ou não.
    if let Err(e) = std::fs::write(path, &original) {
        log::error!("{path}: não devolvi a configuração ({e}); fica a cópia em {BACKUP}");
    } else {
        let _ = std::fs::remove_file(BACKUP);
    }
    result
}

fn abrir(path: &str, original: &str, user: &str, aberta: impl Fn() -> bool) -> Result<(), String> {
    std::fs::write(path, with_autologin(original, user)).map_err(|e| format!("{path}: {e}"))?;
    let out = std::process::Command::new("systemctl").args(["restart", "display-manager.service"]).output().map_err(|e| format!("systemctl: {e}"))?;
    if !out.status.success() {
        return Err(format!("o GDM não reiniciou: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if aberta() {
            log::info!("sessão de {user} aberta pela tela de login");
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!("a sessão de {user} não abriu em {} s", WAIT.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UBUNTU: &str = "# GDM configuration storage\n\n[daemon]\n# Uncomment the line below to force the login screen to use Xorg\n#WaylandEnable=false\n\n[security]\n\n[debug]\n";

    #[test]
    fn autologin_goes_in_the_daemon_section_and_keeps_the_rest() {
        let c = with_autologin(UBUNTU, "ana");
        assert!(c.contains("[daemon]\nAutomaticLoginEnable=True\nAutomaticLogin=ana\n# Uncomment"), "{c}");
        assert!(c.contains("#WaylandEnable=false") && c.contains("[security]") && c.contains("[debug]"));
    }

    #[test]
    fn an_old_autologin_is_replaced_not_repeated() {
        let c = with_autologin("[daemon]\nAutomaticLoginEnable=False\nAutomaticLogin=bia\nTimedLoginDelay=10\n", "ana");
        assert_eq!(c, "[daemon]\nAutomaticLoginEnable=True\nAutomaticLogin=ana\nTimedLoginDelay=10\n");
    }

    #[test]
    fn a_file_without_daemon_gets_one() {
        assert_eq!(with_autologin("[security]\n", "ana"), "[security]\n[daemon]\nAutomaticLoginEnable=True\nAutomaticLogin=ana\n");
    }

    #[test]
    fn keys_of_other_sections_stay() {
        let c = with_autologin("[other]\nAutomaticLogin=x\n[daemon]\n", "ana");
        assert!(c.starts_with("[other]\nAutomaticLogin=x\n[daemon]\nAutomaticLoginEnable=True"), "{c}");
    }
}