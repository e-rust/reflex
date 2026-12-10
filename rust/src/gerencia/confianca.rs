//! O gerenciador que este viewer conhece: o endereço e a chave (o ID) vista
//! na primeira conversa. Depois, só aquele certificado vale naquele endereço
//! (como os hosts salvos). Um endereço novo começa de novo.
//!
//! Os contatos vêm com o ID de cada máquina: conectar por eles já confere o
//! certificado, sem a pergunta da primeira vez ([`semear_host`]).

use serde::{Deserialize, Serialize};

use crate::auth::identity::AccessId;
use crate::viewer::hosts::{Hosts, SavedHost};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conhecido {
    pub endereco: String,
    pub chave: Option<AccessId>,
}

impl Conhecido {
    /// A chave a exigir ao falar com `endereco` (a guardada, se é o mesmo). Pura.
    pub fn chave_para(&self, endereco: &str) -> Option<AccessId> {
        self.chave.clone().filter(|_| mesmo_endereco(&self.endereco, endereco))
    }

    /// O que guardar depois de falar com o gerenciador em `endereco`, que
    /// apresentou `chave`. Pura.
    pub fn depois_de_falar(&self, endereco: &str, chave: AccessId) -> Conhecido {
        Conhecido { endereco: endereco.trim().to_string(), chave: Some(chave) }
    }
}

fn mesmo_endereco(a: &str, b: &str) -> bool {
    let n = |e: &str| super::proto::normalizar_endereco(e).unwrap_or_default().to_lowercase();
    n(a) == n(b)
}

fn arquivo() -> std::path::PathBuf {
    crate::platform::paths::user_dir().join("gerenciador.json")
}

pub fn carregar() -> Conhecido {
    std::fs::read(arquivo()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn gravar(c: &Conhecido) {
    let caminho = arquivo();
    if let Some(dir) = caminho.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match serde_json::to_vec_pretty(c) {
        Ok(b) => {
            if let Err(e) = std::fs::write(&caminho, b) {
                log::warn!("guardar o gerenciador: {e}");
            }
        }
        Err(e) => log::warn!("guardar o gerenciador: {e}"),
    }
}

/// O host do contato, salvo com o ID que o gerenciador informou (se ainda não
/// conhece aquele endereço). Pura (dado `hosts`).
pub fn semear(hosts: &mut Hosts, endereco: &str, nome: &str, impressao: &str) -> bool {
    if impressao.is_empty() || hosts.get(endereco).is_some() {
        return false;
    }
    hosts.remember(SavedHost { nickname: nome.to_string(), address: endereco.to_string(), fingerprint: impressao.to_string(), codec: Default::default(), last_seen: 0 });
    true
}

/// [`semear`] no arquivo dos hosts deste viewer.
pub fn semear_host(endereco: &str, nome: &str, impressao: &str) {
    let caminho = crate::sessao::hosts_file();
    let mut hosts = Hosts::load(&caminho);
    if semear(&mut hosts, endereco, nome, impressao) {
        if let Err(e) = hosts.save(&caminho) {
            log::warn!("salvar o host do contato: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_pinned_to_the_address() {
        let c = Conhecido::default().depois_de_falar(" central ", AccessId::of_cert(&[1]));
        assert_eq!(c.chave_para("central:47900"), Some(AccessId::of_cert(&[1])));
        assert_eq!(c.chave_para("CENTRAL"), Some(AccessId::of_cert(&[1])));
        assert_eq!(c.chave_para("outro"), None);
    }

    #[test]
    fn contacts_seed_unknown_hosts_only() {
        let mut h = Hosts::default();
        assert!(semear(&mut h, "pc:47800", "pc", "AAAA-BBBB-CCCC-DDDD"));
        assert_eq!(h.get("pc:47800").unwrap().fingerprint, "AAAA-BBBB-CCCC-DDDD");
        assert!(!semear(&mut h, "pc:47800", "pc", "OUTR-OOID-XXXX-YYYY"), "o que já se conhece não muda");
        assert!(!semear(&mut h, "x:1", "x", ""));
    }
}
