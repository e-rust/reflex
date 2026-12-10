//! A conta do domínio digitada, sem a tela: a máquina de lá aceita a conta do
//! domínio, mas este computador não tem o login dela (fora do domínio, ou sem
//! o ticket do Kerberos). A janela `frmDominio` pede usuário e senha; este
//! módulo guarda o pedido atual e o que fazer com eles (conectar de novo).

use std::sync::{Arc, Mutex};

use crate::auth::dominio::Credenciais;

/// O que a janela mostra e o que fazer com o que for digitado.
pub struct Pedido {
    /// O endereço da máquina (como foi digitado).
    pub maquina: String,
    /// Por que pediu (a recusa anterior, ou a falta do login aqui).
    pub motivo: String,
    /// O usuário da tentativa anterior (para não digitar de novo).
    pub usuario: String,
    conectar: Box<dyn Fn(Credenciais) + Send + Sync>,
}

impl Pedido {
    pub fn new(maquina: &str, motivo: &str, usuario: &str, conectar: impl Fn(Credenciais) + Send + Sync + 'static) -> Self {
        Self { maquina: maquina.to_string(), motivo: motivo.to_string(), usuario: usuario.to_string(), conectar: Box::new(conectar) }
    }

    /// O título da janela. Pura.
    pub fn titulo(&self) -> String {
        format!("{} pede a conta do domínio", self.maquina)
    }
}

/// Confere o que foi digitado: `Err` com o que falta. Pura.
pub fn conferir(usuario: &str, senha: &str) -> Result<Credenciais, &'static str> {
    let usuario = usuario.trim();
    if usuario.is_empty() {
        return Err("Digite o usuário do domínio.");
    }
    if !usuario.contains('\\') && !usuario.contains('@') {
        return Err("Digite o usuário com o domínio: EMPRESA\\usuário ou usuário@empresa.local.");
    }
    if senha.is_empty() {
        return Err("Digite a senha.");
    }
    Ok(Credenciais { usuario: usuario.to_string(), senha: senha.to_string() })
}

static ATUAL: Mutex<Option<Arc<Pedido>>> = Mutex::new(None);

/// Troca o pedido atual.
pub fn definir(pedido: Option<Pedido>) {
    if let Ok(mut a) = ATUAL.lock() {
        *a = pedido.map(Arc::new);
    }
}

/// O pedido atual.
pub fn atual() -> Option<Arc<Pedido>> {
    ATUAL.lock().ok().and_then(|a| a.clone())
}

/// Conecta com as credenciais pelo pedido atual (e o esquece). `false`: não
/// havia pedido.
pub fn entrar(cred: Credenciais) -> bool {
    let pedido = ATUAL.lock().ok().and_then(|mut a| a.take());
    match pedido {
        Some(p) => {
            (p.conectar)(cred);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_account_needs_the_domain_and_the_password() {
        assert!(conferir(" ", "x").is_err());
        assert!(conferir("joao", "x").unwrap_err().contains("EMPRESA"));
        assert!(conferir("EMPRESA\\joao", "").is_err());
        let c = conferir(" joao@empresa.local ", "segredo").unwrap();
        assert_eq!(c.usuario, "joao@empresa.local");
    }

    #[test]
    fn entering_uses_the_current_request_once() {
        let usado = Arc::new(Mutex::new(None::<String>));
        let u = usado.clone();
        definir(Some(Pedido::new("pc01", "sem login", "", move |c| *u.lock().unwrap() = Some(c.usuario))));
        assert_eq!(atual().unwrap().titulo(), "pc01 pede a conta do domínio");
        assert!(entrar(Credenciais { usuario: "EMPRESA\\joao".into(), senha: "x".into() }));
        assert_eq!(usado.lock().unwrap().as_deref(), Some("EMPRESA\\joao"));
        assert!(atual().is_none() && !entrar(Credenciais { usuario: "a@b".into(), senha: "x".into() }));
    }
}
