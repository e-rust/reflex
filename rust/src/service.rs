//! Modo `--service` (§4.1, §5.3): o serviço do Windows (sessão 0). Ele não
//! captura; supervisiona. Mantém um `--agent` (SYSTEM) e, quando há usuário
//! logado, um `--user` na sessão de console ativa, e os relança quando a
//! sessão troca (login, logoff, bloqueio, troca de usuário).
//!
//! A decisão "o que deve estar rodando agora" é um passo puro ([`plan`]),
//! separado das chamadas ao Windows, e por isso testável.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use aylis::platform_console::{ServiceControl, run_windows_service};

use crate::platform::session::{self, Child};

/// O que o supervisor quer rodando na sessão de console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Desired {
    pub session: Option<u32>,
    pub want_agent: bool,
    pub want_user: bool,
}

/// Decide o alvo a partir do estado do Windows. Puro.
pub fn plan(console_session: Option<u32>, has_user: bool) -> Desired {
    match console_session {
        // Há uma sessão de console (mesmo na tela de login): agente sempre;
        // o processo do usuário só quando há alguém logado.
        Some(s) => Desired { session: Some(s), want_agent: true, want_user: has_user },
        None => Desired { session: None, want_agent: false, want_user: false },
    }
}

/// Um processo supervisionado e em qual sessão foi lançado.
#[derive(Default)]
struct Slot {
    child: Option<Child>,
    session: Option<u32>,
}

impl Slot {
    /// Precisa (re)lançar? Sim se o alvo mudou de sessão, o processo morreu,
    /// ou não devia estar rodando.
    fn needs_restart(&self, want: bool, session: Option<u32>) -> bool {
        match (&self.child, want) {
            (None, true) => true,
            (Some(_), false) => true,
            (Some(c), true) => self.session != session || !c.is_running(),
            (None, false) => false,
        }
    }

    fn stop(&mut self) {
        if let Some(c) = self.child.take() {
            c.kill();
        }
        self.session = None;
    }
}

struct Supervisor {
    exe: PathBuf,
    agent: Slot,
    user: Slot,
}

impl Supervisor {
    fn new(exe: PathBuf) -> Self {
        Self { exe, agent: Slot::default(), user: Slot::default() }
    }

    /// Reavalia e aplica o plano (lança/mata o que precisar).
    fn reconcile(&mut self) {
        let d = plan(session::active_console_session(), console_has_user());
        let session = d.session;

        if self.agent.needs_restart(d.want_agent, session) {
            self.agent.stop();
            if let (true, Some(s)) = (d.want_agent, session) {
                match session::spawn_system_in_session(s, &self.exe, "--agent") {
                    Ok(c) => {
                        self.agent.child = Some(c);
                        self.agent.session = Some(s);
                        log::info!("agente lançado na sessão {s}");
                    }
                    Err(e) => log::warn!("lançar agente: {e}"),
                }
            }
        }
        if self.user.needs_restart(d.want_user, session) {
            self.user.stop();
            if let (true, Some(s)) = (d.want_user, session) {
                match session::spawn_user_in_session(s, &self.exe, "--user") {
                    Ok(c) => {
                        self.user.child = Some(c);
                        self.user.session = Some(s);
                        log::info!("processo do usuário lançado na sessão {s}");
                    }
                    Err(e) => log::warn!("lançar processo do usuário: {e}"),
                }
            }
        }
    }

    fn stop_all(&mut self) {
        self.agent.stop();
        self.user.stop();
    }
}

fn console_has_user() -> bool {
    session::active_console_session().map(session::has_logged_user).unwrap_or(false)
}

/// De quanto em quanto tempo o supervisor confere os processos sem ninguém avisar.
const CHECK: Duration = Duration::from_secs(2);

/// Espera a próxima conferência: [`CHECK`], ou antes quando o Windows avisa que
/// uma sessão mudou (entrou, saiu, trocou de usuário). `false`: é pra parar.
fn wait_next(controls: &Receiver<ServiceControl>, every: Duration) -> bool {
    match controls.recv_timeout(every) {
        Ok(ServiceControl::Stop) => false,
        Ok(_) | Err(RecvTimeoutError::Timeout) => true,
        Err(RecvTimeoutError::Disconnected) => {
            // Em primeiro plano ninguém manda pedidos.
            std::thread::sleep(every);
            true
        }
    }
}

/// Laço do supervisor até pedirem pra parar. Usado pelo serviço e dá pra rodar
/// em primeiro plano (depuração: `reflex --service` num terminal admin).
fn supervise(controls: &Receiver<ServiceControl>) {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("reflex.exe"));
    let mut sup = Supervisor::new(exe);
    let mut screen = crate::vdd::Watcher::default();
    loop {
        sup.reconcile();
        screen.tick();
        if !wait_next(controls, CHECK) {
            break;
        }
    }
    sup.stop_all();
}

/// Ponto de entrada do `--service`. Iniciado pelo SCM, atende como serviço (a
/// ponte com o SCM é a do Aylis); rodado à mão (terminal admin, depuração), o
/// despachante recusa e o supervisor fica em primeiro plano.
pub fn run_service() -> i32 {
    let served = run_windows_service(|status, set_control| {
        let (send, controls) = channel();
        set_control(Arc::new(move |request| {
            let _ = send.send(request);
        }));
        status.running(false);
        run_supervisor(&controls);
        status.stopped(0);
    });
    if let Err(e) = served {
        log::info!("supervisor em primeiro plano ({e})");
        run_supervisor(&channel().1);
    }
    0
}

/// Pipe de configuração numa thread e o supervisor na atual, até o pedido de parar.
fn run_supervisor(controls: &Receiver<ServiceControl>) {
    std::thread::spawn(crate::config_pipe::serve);
    // O gerenciamento: o elo com o gerenciador e, se houver, o gerenciador daqui.
    std::thread::spawn(crate::gerencia::maquina::rodar);
    log::info!("supervisor iniciado");
    supervise(controls);
    log::info!("supervisor encerrado");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_console_session_wants_nothing() {
        assert_eq!(plan(None, false), Desired { session: None, want_agent: false, want_user: false });
    }

    #[test]
    fn login_screen_wants_agent_only() {
        // Sessão de console existe (winlogon), mas ninguém logado.
        assert_eq!(plan(Some(1), false), Desired { session: Some(1), want_agent: true, want_user: false });
    }

    #[test]
    fn logged_in_wants_both() {
        assert_eq!(plan(Some(2), true), Desired { session: Some(2), want_agent: true, want_user: true });
    }

    #[test]
    fn a_session_change_wakes_the_supervisor_and_stop_ends_it() {
        let long = Duration::from_secs(60);
        let (send, controls) = channel();
        send.send(ServiceControl::Session(aylis::platform_console::SessionChange::Logon, 1)).unwrap();
        send.send(ServiceControl::Stop).unwrap();
        let start = std::time::Instant::now();
        assert!(wait_next(&controls, long)); // confere já, sem esperar o prazo
        assert!(!wait_next(&controls, long));
        assert!(start.elapsed() < Duration::from_secs(10));
        // Ninguém pediu nada (com e sem quem peça): segue conferindo.
        assert!(wait_next(&controls, Duration::from_millis(1)));
        drop(send);
        assert!(wait_next(&controls, Duration::from_millis(1)));
    }

    #[test]
    fn slot_restart_rules() {
        let s = Slot::default();
        assert!(s.needs_restart(true, Some(1))); // nada rodando, quer
        assert!(!s.needs_restart(false, Some(1))); // nada rodando, não quer
        // sem Child, want=false → não precisa relançar.
        assert!(!s.needs_restart(false, None));
    }
}
