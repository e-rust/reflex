//! A senha da tela de lá, sem a tela: quando a máquina remota está bloqueada
//! (ou na tela de login, no Linux) o viewer não vê onde digitar, e a janela
//! `frmSenha` pede a senha aqui. Este módulo guarda o pedido atual e para onde
//! a senha vai (a conexão, como `Control::Unlock`).

use std::sync::{Arc, Mutex};

/// O que a janela da senha mostra e para onde a senha vai.
pub struct Pedido {
    /// O endereço da máquina (como foi digitado).
    pub maquina: String,
    /// De quem é a senha.
    pub usuario: String,
    /// A tela de login (ninguém entrou), não a de bloqueio.
    pub login: bool,
    enviar: Box<dyn Fn(String) + Send + Sync>,
}

impl Pedido {
    pub fn new(maquina: &str, usuario: &str, login: bool, enviar: impl Fn(String) + Send + Sync + 'static) -> Self {
        Self { maquina: maquina.to_string(), usuario: usuario.to_string(), login, enviar: Box::new(enviar) }
    }

    /// O título da janela. Pura.
    pub fn titulo(&self) -> String {
        if self.login { format!("{} está na tela de login", self.maquina) } else { format!("A tela de {} está bloqueada", self.maquina) }
    }

    /// O que fazer. Pura.
    pub fn instrucao(&self) -> String {
        let acao = if self.login { "entrar" } else { "desbloquear" };
        format!("Digite a senha de {} nesta máquina para {acao}. Ela vai cifrada e não fica guardada.", self.usuario)
    }

    /// O texto do botão. Pura.
    pub fn botao(&self) -> &'static str {
        if self.login { "Entrar" } else { "Desbloquear" }
    }
}

/// O motivo da recusa como frase: inicial maiúscula e ponto final. Pura.
pub fn frase(motivo: &str) -> String {
    let motivo = motivo.trim().trim_end_matches('.');
    let mut letras = motivo.chars();
    match letras.next() {
        Some(primeira) => format!("{}{}.", primeira.to_uppercase(), letras.as_str()),
        None => String::new(),
    }
}

static ATUAL: Mutex<Option<Arc<Pedido>>> = Mutex::new(None);

/// Troca o pedido atual (`None`: a tela de lá voltou a aparecer).
pub fn definir(pedido: Option<Pedido>) {
    if let Ok(mut a) = ATUAL.lock() {
        *a = pedido.map(Arc::new);
    }
}

/// O pedido atual.
pub fn atual() -> Option<Arc<Pedido>> {
    ATUAL.lock().ok().and_then(|a| a.clone())
}

/// Manda a senha pela conexão do pedido atual. `false`: não há pedido.
pub fn enviar(senha: String) -> bool {
    match atual() {
        Some(p) => {
            (p.enviar)(senha);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_say_which_screen_and_whose_password() {
        let bloqueio = Pedido::new("192.168.0.5:47800", "ana", false, |_| {});
        assert_eq!(bloqueio.titulo(), "A tela de 192.168.0.5:47800 está bloqueada");
        assert!(bloqueio.instrucao().contains("senha de ana") && bloqueio.instrucao().contains("desbloquear"));
        assert_eq!(bloqueio.botao(), "Desbloquear");
        let login = Pedido::new("pc-sala", "ana", true, |_| {});
        assert_eq!(login.titulo(), "pc-sala está na tela de login");
        assert_eq!(login.botao(), "Entrar");
    }

    #[test]
    fn a_refusal_reads_as_a_sentence() {
        assert_eq!(frase("senha incorreta"), "Senha incorreta.");
        assert_eq!(frase("espere 30 s."), "Espere 30 s.");
        assert_eq!(frase("  "), "");
    }

    #[test]
    fn the_password_goes_to_the_current_request_only() {
        let (tx, rx) = std::sync::mpsc::channel();
        definir(Some(Pedido::new("m", "u", false, move |s| tx.send(s).unwrap())));
        assert!(enviar("segredo".into()));
        assert_eq!(rx.recv().unwrap(), "segredo");
        definir(None);
        assert!(!enviar("outra".into()));
    }
}