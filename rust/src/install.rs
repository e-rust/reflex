//! Instalar e administrar esta máquina pela linha de comando (Windows):
//!
//! | `--install`   | copia o exe (como `ReflexServico.exe`) e as DLLs para `%ProgramFiles%\Reflex`, instala e inicia o serviço de lá, política do Ctrl+Alt+Del, firewall (admin; o "Ativar acesso" da janela pede pelo UAC) |
//! | `--uninstall` | para e remove o serviço e as regras de firewall (admin) |
//! | `--baixar-openh264 [pasta]` | baixa o openh264 da Cisco |
//!
//! `--add-user` e `--status` (os dados do host) estão no [`crate::cli`].

use std::path::{Path, PathBuf};

use crate::platform::{elevation, paths, sas, service_ctrl};

use crate::hoststore;
use crate::vdd;

/// Nome das regras de firewall (o mesmo pra criar e remover).
const FIREWALL_RULE: &str = "Reflex";

pub fn require_admin() -> Result<(), String> {
    if elevation::is_elevated() {
        Ok(())
    } else {
        Err("este comando precisa de um terminal como administrador".into())
    }
}

/// Roda `netsh` e devolve erro legível se falhar.
fn netsh(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("netsh").args(args).output().map_err(|e| format!("netsh: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("netsh {}: {}", args.join(" "), String::from_utf8_lossy(&out.stdout).trim()))
    }
}

/// Liberação de entrada pro exe (UDP do QUIC e TCP da reserva).
fn add_firewall_rules(exe: &std::path::Path) -> Result<(), String> {
    let program = format!("program={}", exe.display());
    for proto in ["UDP", "TCP"] {
        netsh(&["advfirewall", "firewall", "add", "rule", &format!("name={FIREWALL_RULE}"), "dir=in", "action=allow", &program, &format!("protocol={proto}"), "profile=any"])?;
    }
    Ok(())
}

fn remove_firewall_rules() {
    let _ = netsh(&["advfirewall", "firewall", "delete", "rule", &format!("name={FIREWALL_RULE}")]);
}

/// A pasta do serviço: `%ProgramFiles%\Reflex`. O serviço roda como SYSTEM, e
/// só administrador grava aqui; da pasta do instalador por usuário
/// (`%LOCALAPPDATA%`), qualquer programa da pessoa trocaria o exe dele.
fn service_dir() -> PathBuf {
    let base = std::env::var_os("ProgramW6432").or_else(|| std::env::var_os("ProgramFiles")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    base.join("Reflex")
}

/// O exe do serviço tem nome próprio: o instalador do app, ao atualizar, fecha
/// os `Reflex.exe` do usuário, e os do serviço (SYSTEM) ele não conseguiria
/// fechar — a atualização travaria.
pub const SERVICE_EXE: &str = "ReflexServico.exe";

/// O que vai para a pasta do serviço, entre os arquivos da pasta do exe, e com
/// que nome: o próprio exe (como [`SERVICE_EXE`]) e as DLLs (FFmpeg,
/// openh264). Pura.
pub fn service_files(exe_name: &str, names: &[String]) -> Vec<(String, String)> {
    names
        .iter()
        .filter_map(|n| {
            if n.eq_ignore_ascii_case(exe_name) {
                Some((n.clone(), SERVICE_EXE.to_string()))
            } else if n.to_ascii_lowercase().ends_with(".dll") {
                Some((n.clone(), n.clone()))
            } else {
                None
            }
        })
        .collect()
}

/// Copia `src` para `dst`. Em uso (um agente ainda rodando), o Windows deixa
/// renomear o arquivo aberto: o antigo vira `.antigo` e a cópia entra no lugar.
fn copy_replacing(src: &Path, dst: &Path) -> Result<(), String> {
    if std::fs::copy(src, dst).is_ok() {
        return Ok(());
    }
    let old = dst.with_extension("antigo");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(dst, &old).map_err(|e| format!("{}: {e}", dst.display()))?;
    std::fs::copy(src, dst).map(|_| ()).map_err(|e| format!("{}: {e}", dst.display()))
}

/// Põe o exe e as DLLs na [`service_dir`] e devolve o exe de lá (o mesmo, se
/// já roda de lá).
fn copy_to_service_dir(exe: &Path) -> Result<PathBuf, String> {
    let src = exe.parent().ok_or("pasta do exe")?;
    let dst = service_dir();
    let name = exe.file_name().ok_or("nome do exe")?.to_string_lossy().into_owned();
    if std::fs::canonicalize(src).ok() == std::fs::canonicalize(&dst).ok() {
        return Ok(exe.to_path_buf());
    }
    std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    // O serviço antigo segura o exe dele: para (e espera parar) antes de trocar.
    if service_ctrl::stop().is_ok() {
        for _ in 0..50 {
            if service_ctrl::state() == service_ctrl::ServiceState::Stopped {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
    let names: Vec<String> = std::fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))?.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    for (from, to) in service_files(&name, &names) {
        copy_replacing(&src.join(&from), &dst.join(&to))?;
    }
    // O exe com o nome do app, de antes do `ReflexServico.exe`, não serve mais.
    if !name.eq_ignore_ascii_case(SERVICE_EXE) {
        let _ = std::fs::remove_file(dst.join(&name));
    }
    Ok(dst.join(SERVICE_EXE))
}

pub fn install() -> Result<(), String> {
    require_admin()?;
    let exe = copy_to_service_dir(&std::env::current_exe().map_err(|e| e.to_string())?)?;
    println!("Serviço em {}", exe.display());
    // Gera identidade e store já como admin, pra o --status funcionar antes da 1ª conexão.
    hoststore::open_store()?;
    let fp = hoststore::machine_fingerprint()?;
    remove_firewall_rules();
    add_firewall_rules(&exe)?;
    if let Err(e) = sas::enable_policy() {
        println!("aviso: política do Ctrl+Alt+Del não gravada ({e})");
    }
    // H.264 pela CPU (máquina sem placa de vídeo): o openh264 baixado da Cisco
    // agora (a licença de patente só vale assim). Com placa, não faz falta.
    if let Some(dir) = exe.parent() {
        match crate::media::openh264enc::download(dir) {
            Ok(path) => println!("Encoder H.264 por CPU: {}", path.display()),
            Err(e) => println!("aviso: openh264 não baixado ({e}); sem placa de vídeo, esta máquina não vai conseguir mandar vídeo"),
        }
    }
    // Opcional: sem ele a máquina sem monitor só mostra preto, mas o resto funciona.
    match vdd::install() {
        Ok(()) => println!("Monitor virtual: {}", vdd::status_label()),
        Err(e) => println!("aviso: monitor virtual não instalado ({e})"),
    }
    service_ctrl::install(&exe)?;
    match service_ctrl::start() {
        Ok(()) => {}
        // 1056 = ERROR_SERVICE_ALREADY_RUNNING.
        Err(e) if e.contains("1056") => {}
        Err(e) => return Err(format!("serviço instalado mas não iniciou: {e}")),
    }
    println!("Serviço instalado e iniciado.");
    println!("ID desta máquina: {fp}");
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    require_admin()?;
    service_ctrl::uninstall()?;
    remove_firewall_rules();
    if let Err(e) = vdd::uninstall() {
        println!("aviso: monitor virtual não removido ({e})");
    }
    println!("Serviço removido. Os dados ficam em {}", paths::machine_dir().display());
    Ok(())
}

/// `--baixar-openh264 [pasta]`: baixa o openh264 da Cisco (padrão: a pasta do
/// exe). Em desenvolvimento: `runtime\`, ao lado do exe que a IDE compila.
pub fn download_openh264(args: &[String]) -> Result<(), String> {
    let dir = match args.first() {
        Some(d) => std::path::PathBuf::from(d),
        None => std::env::current_exe().map_err(|e| e.to_string())?.parent().ok_or("pasta do exe")?.to_path_buf(),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    println!("Baixando de {}…", crate::media::openh264enc::DOWNLOAD_URL);
    let path = crate::media::openh264enc::download(&dir)?;
    println!("Pronto (hash conferido): {}", path.display());
    Ok(())
}

/// O monitor virtual (a linha do `--status`).
pub fn virtual_monitor_label() -> String {
    vdd::status_label()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_service_takes_the_exe_under_its_own_name_and_the_dlls_only() {
        let all = names(&["Reflex.exe", "avcodec-61.dll", "OPENH264-2.7.0-WIN64.DLL", "uninstall.exe", "README.md", "reflex.antigo"]);
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            service_files("Reflex.exe", &all),
            vec![pair("Reflex.exe", SERVICE_EXE), pair("avcodec-61.dll", "avcodec-61.dll"), pair("OPENH264-2.7.0-WIN64.DLL", "OPENH264-2.7.0-WIN64.DLL")]
        );
    }

    #[test]
    fn the_service_folder_is_under_program_files() {
        let dir = service_dir();
        let program_files = std::env::var_os("ProgramW6432").or_else(|| std::env::var_os("ProgramFiles")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        assert_eq!(dir, program_files.join("Reflex"));
    }
}
