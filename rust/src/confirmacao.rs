//! A pergunta "deixar entrar?" na máquina acessada (§11.4): quem entra pelo
//! código de convite, num compartilhamento que pediu para perguntar, só entra
//! depois que alguém aqui clica Permitir.
//!
//! O agente não tem tela: ele abre `reflex --confirmar "<nome>" <nível>` na
//! sessão do usuário (no Linux o agente já é o usuário; no Windows o agente é
//! SYSTEM e abre como o usuário logado) e espera o código de saída: 0 permite,
//! qualquer outro recusa. Sem resposta em [`TEMPO`], recusa.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use crate::proto::perms::Level;

/// Quanto a pergunta espera antes de recusar sozinha.
pub const TEMPO: Duration = Duration::from_secs(60);

/// O código de saída do `--confirmar` que permite.
pub const PERMITIU: i32 = 0;

/// Quem pede e com que nível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedido {
    pub nome: String,
    pub nivel: Level,
}

/// O pedido deste processo (`--confirmar`), para o form ler.
static PEDIDO: OnceLock<Pedido> = OnceLock::new();

/// Guarda o pedido antes de subir a interface.
pub fn definir(pedido: Pedido) {
    let _ = PEDIDO.set(pedido);
}

/// O pedido deste processo, se é o `--confirmar`.
pub fn pedido() -> Option<&'static Pedido> {
    PEDIDO.get()
}

/// A resposta da janela (recusa até alguém clicar Permitir).
static PERMITIDO: AtomicBool = AtomicBool::new(false);

/// A janela respondeu.
pub fn responder(permitir: bool) {
    PERMITIDO.store(permitir, Ordering::SeqCst);
}

/// O código de saída do `--confirmar`: [`PERMITIU`] só se clicaram Permitir.
pub fn codigo_de_saida() -> i32 {
    if PERMITIDO.load(Ordering::SeqCst) { PERMITIU } else { 1 }
}

/// O nível na linha de comando (o mesmo do `--add-user`). Pura.
fn nivel_cli(nivel: Level) -> &'static str {
    match nivel {
        Level::Master => "master",
        Level::FullControl => "full",
        Level::View => "view",
    }
}

/// Os argumentos do `--confirmar`, numa linha (o Windows passa assim). O nome
/// vem do host, mas sem aspas, para não quebrar a linha. Pura.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn linha_de_comando(pedido: &Pedido) -> String {
    format!("--confirmar \"{}\" {}", pedido.nome.replace('"', "'"), nivel_cli(pedido.nivel))
}

/// Lê os argumentos depois de `--confirmar`. Pura.
pub fn ler(args: &[String]) -> Result<Pedido, String> {
    match args {
        [nome, nivel] => {
            let nivel = crate::cli::parse_level(nivel).ok_or_else(|| format!("nível desconhecido: {nivel}"))?;
            Ok(Pedido { nome: nome.clone(), nivel })
        }
        _ => Err("uso: reflex --confirmar <nome> <master|full|view>".into()),
    }
}

/// O texto da pergunta. Pura.
pub fn texto(pedido: &Pedido) -> String {
    let o_que = match pedido.nivel {
        Level::View => "ver a tela",
        _ => "ver a tela e usar o teclado e o mouse",
    };
    format!("{} entrou com o código de convite e quer {o_que} desta máquina.", pedido.nome)
}

/// A contagem até recusar sozinha. Pura.
pub fn contagem(restam: u64) -> String {
    match restam {
        0 => "Recusado: ninguém respondeu.".into(),
        1 => "Recusa sozinho em 1 segundo.".into(),
        n => format!("Recusa sozinho em {n} segundos."),
    }
}

/// Pergunta na sessão do usuário e espera a resposta (bloqueia: chame fora do
/// runtime async). Sem tela ou sem usuário logado, recusa.
pub fn perguntar(pedido: &Pedido) -> bool {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            log::warn!("confirmação: sem o exe ({e}); recusado");
            return false;
        }
    };
    let permitiu = abrir(&exe, pedido);
    log::info!("confirmação de {} ({:?}): {}", pedido.nome, pedido.nivel, if permitiu { "permitido" } else { "recusado" });
    permitiu
}

/// Linux: o agente é o usuário da sessão gráfica; abre direto.
#[cfg(not(windows))]
fn abrir(exe: &std::path::Path, pedido: &Pedido) -> bool {
    let mut filho = match std::process::Command::new(exe).arg("--confirmar").arg(&pedido.nome).arg(nivel_cli(pedido.nivel)).spawn() {
        Ok(f) => f,
        Err(e) => {
            log::warn!("confirmação: não abriu ({e}); recusado");
            return false;
        }
    };
    // A janela recusa sozinha no tempo; a folga cobre uma janela travada.
    let limite = std::time::Instant::now() + TEMPO + Duration::from_secs(10);
    loop {
        match filho.try_wait() {
            Ok(Some(status)) => return status.code() == Some(PERMITIU),
            Ok(None) if std::time::Instant::now() < limite => std::thread::sleep(Duration::from_millis(200)),
            _ => {
                let _ = filho.kill();
                return false;
            }
        }
    }
}

/// Windows: o agente é SYSTEM; a pergunta abre como o usuário logado na
/// sessão do console (sem ninguém logado, na tela de login, recusa).
#[cfg(windows)]
fn abrir(exe: &std::path::Path, pedido: &Pedido) -> bool {
    use crate::platform::session;
    let Some(sessao) = session::active_console_session().filter(|s| session::has_logged_user(*s)) else {
        log::info!("confirmação: ninguém logado; recusado");
        return false;
    };
    let filho = match session::spawn_user_in_session(sessao, exe, &linha_de_comando(pedido)) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("confirmação: não abriu ({e}); recusado");
            return false;
        }
    };
    let ms = (TEMPO + Duration::from_secs(10)).as_millis() as u32;
    if !filho.wait(ms) {
        filho.kill();
        return false;
    }
    filho.exit_code() == Some(PERMITIU as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedido(nome: &str, nivel: Level) -> Pedido {
        Pedido { nome: nome.into(), nivel }
    }

    #[test]
    fn the_command_line_goes_and_comes_back() {
        let p = pedido("Convidado 4CG7", Level::FullControl);
        let linha = linha_de_comando(&p);
        assert_eq!(linha, "--confirmar \"Convidado 4CG7\" full");
        assert_eq!(ler(&["Convidado 4CG7".into(), "full".into()]), Ok(p));
    }

    #[test]
    fn quotes_in_the_name_cannot_break_the_line() {
        assert_eq!(linha_de_comando(&pedido("a\" --install \"b", Level::View)), "--confirmar \"a' --install 'b\" view");
    }

    #[test]
    fn bad_arguments_are_refused() {
        assert!(ler(&[]).is_err());
        assert!(ler(&["Ana".into(), "dono".into()]).is_err());
    }

    #[test]
    fn the_question_says_who_and_what() {
        assert!(texto(&pedido("Convidado 4CG7", Level::View)).starts_with("Convidado 4CG7 entrou com o código"));
        assert!(texto(&pedido("X", Level::View)).contains("ver a tela desta"));
        assert!(texto(&pedido("X", Level::FullControl)).contains("teclado e o mouse"));
        assert_eq!(contagem(2), "Recusa sozinho em 2 segundos.");
        assert_eq!(contagem(1), "Recusa sozinho em 1 segundo.");
        assert!(contagem(0).starts_with("Recusado"));
    }
}
