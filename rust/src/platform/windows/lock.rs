//! No Windows o serviço roda como SYSTEM e a tela de bloqueio e a de login
//! chegam no vídeo: a senha vai digitada nelas, como na máquina. Nada a pedir à
//! parte (o `Control::LockState` é do Linux).

use crate::platform::lock_state::LockState;

/// Sempre `None`: a tela bloqueada aparece no vídeo.
pub fn state() -> Option<LockState> {
    None
}

/// Não se aplica: a senha vai pela própria tela.
pub fn unlock(_password: &str) -> Result<(), String> {
    Err("nesta máquina a senha vai digitada na própria tela".into())
}