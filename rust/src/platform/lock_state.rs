//! A tela pede senha? O que `crate::platform::lock` informa ao host, que repassa
//! ao viewer (`Control::LockState`).

/// O estado da tela que o viewer não consegue ver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockState {
    /// A tela pede a senha.
    pub locked: bool,
    /// De quem é a senha.
    pub user: String,
    /// É a tela de login (ninguém entrou), não a de bloqueio.
    pub login_screen: bool,
}