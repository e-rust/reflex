//! Acesso pela conta do domínio (Active Directory): a regra dos grupos e a
//! troca de tokens do Negotiate (Kerberos), ver o README ("Conta do domínio").
//!
//! A política vem da GPO no Windows (`HKLM\SOFTWARE\Policies\Reflex`) e de
//! `/etc/reflex/dominio.json` no Linux; aqui ela é só dados, e a decisão é
//! pura. A autenticação em si (o SSPI no Windows, o GSSAPI no Linux) fica em
//! `platform::*::negociar`, atrás de [`Aceitador`] e [`Iniciador`].

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::auth::policy::{mask, Denied, Grant};
use crate::auth::store::StoreData;
use crate::proto::perms::{Level, Perms};

/// Quem do domínio entra, e com que nível.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Politica {
    /// Grupos (ou usuários) que só veem a tela.
    pub ver: Vec<String>,
    /// Grupos com teclado, mouse, clipboard e arquivos.
    pub controle_total: Vec<String>,
    /// Grupos com tudo, inclusive administrar a máquina.
    pub master: Vec<String>,
    /// Alguém na máquina clica Permitir antes (menos para os master).
    pub pedir_confirmacao: bool,
    /// Recusa o NTLM: só o Kerberos.
    pub somente_kerberos: bool,
    /// Só a conta do domínio: os IDs cadastrados e o convite deixam de valer.
    pub exigir_dominio: bool,
}

impl Politica {
    /// A de `/etc/reflex/dominio.json` (Linux).
    pub fn de_json(texto: &str) -> Result<Self, String> {
        serde_json::from_str(texto).map_err(|e| format!("dominio.json: {e}"))
    }

    /// Nenhum grupo: ninguém do domínio entra, então nem se oferece.
    pub fn vazia(&self) -> bool {
        self.ver.is_empty() && self.controle_total.is_empty() && self.master.is_empty()
    }

    /// O maior nível entre os grupos de `quem`.
    pub fn nivel(&self, quem: &Autenticado) -> Option<Level> {
        let tem = |lista: &[String]| lista.iter().any(|g| quem.pertence(g));
        if tem(&self.master) {
            Some(Level::Master)
        } else if tem(&self.controle_total) {
            Some(Level::FullControl)
        } else if tem(&self.ver) {
            Some(Level::View)
        } else {
            None
        }
    }
}

/// Quem a troca de tokens provou ser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Autenticado {
    /// `EMPRESA\joao` (Windows) ou `joao@EMPRESA.LOCAL` (Linux).
    pub usuario: String,
    /// Os grupos, pelo nome e, no Windows, também pelo SID
    /// (`EMPRESA\Suporte`, `S-1-5-21-…`).
    pub grupos: Vec<String>,
    /// Entrou pelo Kerberos (e não pelo NTLM).
    pub kerberos: bool,
}

impl Autenticado {
    /// `nome` (da política) é o próprio usuário ou um dos grupos dele.
    pub fn pertence(&self, nome: &str) -> bool {
        std::iter::once(&self.usuario).chain(&self.grupos).any(|g| mesmo_nome(g, nome))
    }
}

/// Separa o domínio do nome: `EMPRESA\x`, `x@empresa.local` ou só `x`.
fn partes(nome: &str) -> (Option<String>, String) {
    let n = nome.trim().to_lowercase();
    if let Some((d, x)) = n.split_once('\\') {
        return (Some(d.to_string()), x.to_string());
    }
    if let Some((x, d)) = n.rsplit_once('@') {
        return (Some(d.to_string()), x.to_string());
    }
    (None, n)
}

/// O mesmo domínio, pelo nome NetBIOS (`EMPRESA`) ou DNS (`empresa.local`).
fn mesmo_dominio(a: &str, b: &str) -> bool {
    let curto = |d: &str| d.split('.').next().unwrap_or(d).to_string();
    a == b || curto(a) == curto(b)
}

/// O mesmo usuário ou grupo, sem diferença de maiúsculas. Com o domínio de um
/// lado só (`Suporte` × `EMPRESA\Suporte`), vale o nome curto.
pub fn mesmo_nome(a: &str, b: &str) -> bool {
    let (da, xa) = partes(a);
    let (db, xb) = partes(b);
    if xa.is_empty() || xa != xb {
        return false;
    }
    match (da, db) {
        (Some(da), Some(db)) => mesmo_dominio(&da, &db),
        _ => true,
    }
}

/// Decide o acesso de quem provou a conta do domínio: o nível do maior grupo;
/// a pausa e o que a máquina desligou valem como para os cadastrados.
pub fn decidir(store: &StoreData, pol: &Politica, quem: &Autenticado, now: u64) -> Result<Grant, Denied> {
    if pol.somente_kerberos && !quem.kerberos {
        return Err(Denied::KerberosOnly);
    }
    let nivel = pol.nivel(quem).ok_or(Denied::OutsideGroups)?;
    if nivel.is_master() {
        return Ok(Grant { name: quem.usuario.clone(), level: Level::Master, perms: Perms::ALL, needs_confirmation: false, via_invite: false });
    }
    if store.config.paused_until > now {
        return Err(Denied::Paused);
    }
    Ok(Grant {
        name: quem.usuario.clone(),
        level: nivel,
        perms: mask(&store.config, nivel.default_perms()),
        needs_confirmation: pol.pedir_confirmacao,
        via_invite: false,
    })
}

/// Usuário e senha digitados (fora do domínio, ou outra conta).
#[derive(Clone, PartialEq, Eq)]
pub struct Credenciais {
    /// `EMPRESA\joao` ou `joao@empresa.local`.
    pub usuario: String,
    pub senha: String,
}

impl std::fmt::Debug for Credenciais {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credenciais").field("usuario", &self.usuario).finish_non_exhaustive()
    }
}

impl Credenciais {
    /// (usuário, domínio) como o SSPI pede; o domínio vazio se não veio.
    pub fn separar(&self) -> (String, String) {
        let u = self.usuario.trim();
        if let Some((d, x)) = u.split_once('\\') {
            return (x.to_string(), d.to_string());
        }
        if let Some((x, d)) = u.rsplit_once('@') {
            return (x.to_string(), d.to_string());
        }
        (u.to_string(), String::new())
    }
}

/// Um passo do host na troca de tokens.
#[derive(Debug)]
pub enum PassoHost {
    /// Manda este token e espera o próximo.
    Continua(Vec<u8>),
    /// Provado; `resposta` é o último token (a prova mútua do Kerberos).
    Pronto { resposta: Option<Vec<u8>>, quem: Autenticado },
}

/// O lado do host (o `AcceptSecurityContext` / `gss_accept_sec_context`).
pub trait Aceitador: Send {
    fn passo(&mut self, token: &[u8]) -> Result<PassoHost, String>;
}

/// O lado do viewer (o `InitializeSecurityContext` / `gss_init_sec_context`).
pub trait Iniciador: Send {
    /// `None` no 1º passo. Devolve o token a mandar (se houver) e se terminou.
    fn passo(&mut self, token: Option<&[u8]>) -> Result<(Option<Vec<u8>>, bool), String>;
}

/// Cria o aceitador de uma conexão, amarrado ao canal TLS dela.
pub type NovoAceitador = Arc<dyn Fn(&[u8; 32]) -> Result<Box<dyn Aceitador>, String> + Send + Sync>;

/// O que o host oferece a quem não é cadastrado.
#[derive(Clone)]
pub struct DominioHost {
    /// O nome DNS da máquina (`pc01.empresa.local`): o alvo do Kerberos.
    pub alvo: String,
    pub politica: Politica,
    pub aceitador: NovoAceitador,
}

impl std::fmt::Debug for DominioHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DominioHost").field("alvo", &self.alvo).field("politica", &self.politica).finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joao(grupos: &[&str], kerberos: bool) -> Autenticado {
        Autenticado { usuario: "EMPRESA\\joao".into(), grupos: grupos.iter().map(|g| g.to_string()).collect(), kerberos }
    }

    fn politica() -> Politica {
        Politica {
            ver: vec!["EMPRESA\\Atendimento".into()],
            controle_total: vec!["suporte@empresa.local".into()],
            master: vec!["S-1-5-21-1-2-3-512".into()],
            ..Default::default()
        }
    }

    #[test]
    fn names_match_across_netbios_dns_and_case() {
        assert!(mesmo_nome("EMPRESA\\Suporte", "suporte@empresa.local"));
        assert!(mesmo_nome("Suporte", "EMPRESA\\SUPORTE"));
        assert!(mesmo_nome("S-1-5-32-544", "s-1-5-32-544"));
        assert!(!mesmo_nome("EMPRESA\\Suporte", "OUTRA\\Suporte"));
        assert!(!mesmo_nome("EMPRESA\\Suporte", "EMPRESA\\Suporte2"));
        assert!(!mesmo_nome("", "EMPRESA\\"));
    }

    #[test]
    fn the_highest_group_wins() {
        let p = politica();
        assert_eq!(p.nivel(&joao(&["EMPRESA\\Atendimento"], true)), Some(Level::View));
        assert_eq!(p.nivel(&joao(&["EMPRESA\\Atendimento", "EMPRESA\\Suporte"], true)), Some(Level::FullControl));
        assert_eq!(p.nivel(&joao(&["S-1-5-21-1-2-3-512", "EMPRESA\\Suporte"], true)), Some(Level::Master));
        assert_eq!(p.nivel(&joao(&["EMPRESA\\Financeiro"], true)), None);
    }

    #[test]
    fn a_user_can_be_listed_by_name() {
        let p = Politica { controle_total: vec!["joao@empresa.local".into()], ..Default::default() };
        assert_eq!(p.nivel(&joao(&[], true)), Some(Level::FullControl));
    }

    #[test]
    fn outside_the_groups_is_denied() {
        let r = decidir(&StoreData::default(), &politica(), &joao(&["EMPRESA\\Financeiro"], true), 0);
        assert_eq!(r, Err(Denied::OutsideGroups));
    }

    #[test]
    fn ntlm_is_refused_when_kerberos_only() {
        let p = Politica { somente_kerberos: true, ..politica() };
        assert_eq!(decidir(&StoreData::default(), &p, &joao(&["EMPRESA\\Suporte"], false), 0), Err(Denied::KerberosOnly));
        assert!(decidir(&StoreData::default(), &p, &joao(&["EMPRESA\\Suporte"], true), 0).is_ok());
    }

    #[test]
    fn grant_follows_the_machine_settings_and_the_confirmation() {
        let mut s = StoreData::default();
        s.config.allow_files = false;
        let p = Politica { pedir_confirmacao: true, ..politica() };
        let g = decidir(&s, &p, &joao(&["EMPRESA\\Suporte"], true), 0).unwrap();
        assert_eq!(g.level, Level::FullControl);
        assert!(g.needs_confirmation && !g.via_invite);
        assert!(!g.perms.contains(Perms::FILES) && g.perms.contains(Perms::INPUT));
        assert_eq!(g.name, "EMPRESA\\joao");
    }

    #[test]
    fn master_ignores_pause_and_confirmation() {
        let mut s = StoreData::default();
        s.config.paused_until = 100;
        let p = Politica { pedir_confirmacao: true, ..politica() };
        let g = decidir(&s, &p, &joao(&["S-1-5-21-1-2-3-512"], true), 50).unwrap();
        assert!(g.level.is_master() && !g.needs_confirmation);
        assert_eq!(decidir(&s, &p, &joao(&["EMPRESA\\Suporte"], true), 50), Err(Denied::Paused));
    }

    #[test]
    fn policy_reads_from_json_with_defaults() {
        let p = Politica::de_json(r#"{"controle_total": ["Suporte"], "exigir_dominio": true}"#).unwrap();
        assert_eq!(p.controle_total, vec!["Suporte"]);
        assert!(p.exigir_dominio && !p.somente_kerberos && !p.vazia());
        assert!(Politica::default().vazia());
        assert!(Politica::de_json("{").is_err());
    }

    #[test]
    fn typed_user_splits_into_name_and_domain() {
        let c = |u: &str| Credenciais { usuario: u.into(), senha: "x".into() }.separar();
        assert_eq!(c("EMPRESA\\joao"), ("joao".into(), "EMPRESA".into()));
        assert_eq!(c("joao@empresa.local"), ("joao".into(), "empresa.local".into()));
        assert_eq!(c(" joao "), ("joao".into(), String::new()));
        assert!(!format!("{:?}", Credenciais { usuario: "a".into(), senha: "segredo".into() }).contains("segredo"));
    }
}
