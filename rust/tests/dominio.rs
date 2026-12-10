//! A conta do domínio de ponta a ponta: host e viewer de verdade na loopback
//! (TLS, handshake, tokens do Negotiate amarrados ao canal, a regra dos
//! grupos): `cargo test --test dominio -- --ignored`.
//!
//! - Windows: sem domínio, o Negotiate cai no NTLM com o login atual, e o
//!   grupo é Usuários Autenticados (S-1-5-11).
//! - Linux: precisa de um reino Kerberos (um KDC, a chave da máquina no
//!   `/etc/krb5.keytab` e um ticket no `KRB5CCNAME`), rodando como root (o
//!   host lê o keytab). As variáveis dizem o resto: `REFLEX_ALVO_TESTE` (o
//!   nome da máquina no reino), `REFLEX_GRUPO_TESTE` (um grupo do usuário) e,
//!   para a conta digitada, `REFLEX_USUARIO_TESTE` e `REFLEX_SENHA_TESTE`.

use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use reflex::auth::dominio::{DominioHost, Politica};
use reflex::auth::identity::Identity;
use reflex::host::server::{self, HostDeps};
use reflex::net::{LocalCert, Listener, TransportMode};
use reflex::proto::perms::Level;
use reflex::viewer::client::{self, Credential};
use reflex::viewer::hosts::Hosts;
use reflex::viewer::ViewerError;

fn cert(name: &str) -> (LocalCert, Identity) {
    let id = Identity::generate(name).unwrap();
    (LocalCert { cert_der: id.cert_der.clone(), key_der: id.key_der.clone() }, id)
}

/// Um grupo que o usuário do teste tem.
fn grupo() -> String {
    std::env::var("REFLEX_GRUPO_TESTE").unwrap_or_else(|_| "S-1-5-11".into())
}

/// A conta digitada do teste (Linux), se as variáveis vieram.
#[cfg(target_os = "linux")]
fn conta(senha_certa: bool) -> Option<reflex::auth::dominio::Credenciais> {
    let usuario = std::env::var("REFLEX_USUARIO_TESTE").ok()?;
    let senha = std::env::var("REFLEX_SENHA_TESTE").ok()?;
    Some(reflex::auth::dominio::Credenciais { usuario, senha: if senha_certa { senha } else { format!("{senha}-errada") } })
}

/// Sobe um host que aceita a conta do domínio com `politica` e conecta um
/// viewer não cadastrado (pelo login atual).
async fn conectar(politica: Politica) -> Result<Level, ViewerError> {
    conectar_com(politica, Credential::Key).await
}

/// O mesmo, com a credencial `cred` (a chave tenta o login atual).
async fn conectar_com(politica: Politica, cred: Credential) -> Result<Level, ViewerError> {
    let (host_cert, host_id) = cert("host");
    let (viewer_cert, _) = cert("viewer");
    let listener = Listener::bind("127.0.0.1:0".parse().unwrap(), &host_cert).await.unwrap();
    let addr: std::net::SocketAddr = format!("127.0.0.1:{}", listener.port()).parse().unwrap();
    let alvo = std::env::var("REFLEX_ALVO_TESTE").ok().or_else(reflex::platform::negociar::nome_dns).unwrap_or_else(|| "localhost".into());
    let dominio = DominioHost { alvo, politica, aceitador: Arc::new(reflex::platform::negociar::aceitador) };
    let deps = Arc::new(HostDeps {
        store: server::mem_store(b"segredo"),
        machine_name: "pc-teste".into(),
        app_version: "0.1".into(),
        encoders: Vec::new(),
        monitors: Arc::new(Vec::new),
        confirm: Arc::new(|_| {
            let (tx, rx) = tokio::sync::oneshot::channel();
            let _ = tx.send(true);
            rx
        }),
        next_session_id: Arc::new(AtomicU64::new(0)),
        user: None,
        hub: Arc::default(),
        invites: true,
        dominio: Arc::new(move || Some(dominio.clone())),
    });
    tokio::spawn(server::serve(listener, deps));
    let check = Hosts::verifier(host_id.access_id().to_string());
    let connected = client::connect_and_auth(addr, &viewer_cert, check, TransportMode::Tcp, "0.1", Vec::new(), cred, || {}).await?;
    Ok(connected.level)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "usa o Kerberos/SSPI desta máquina"]
async fn current_login_in_a_listed_group_enters_with_its_level() {
    let level = conectar(Politica { controle_total: vec![grupo()], ..Default::default() }).await.unwrap();
    assert_eq!(level, Level::FullControl);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "usa o Kerberos/SSPI desta máquina"]
async fn current_login_outside_the_groups_is_refused() {
    let e = conectar(Politica { master: vec!["S-1-5-21-1-2-3-4-5".into()], ..Default::default() }).await.unwrap_err();
    assert!(e.to_string().contains("grupo"), "{e}");
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "usa o Kerberos desta máquina"]
async fn kerberos_is_accepted_when_the_policy_wants_it() {
    let level = conectar(Politica { ver: vec![grupo()], somente_kerberos: true, ..Default::default() }).await.unwrap();
    assert_eq!(level, Level::View);
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "usa o Kerberos desta máquina"]
async fn typed_account_enters_and_a_wrong_password_asks_again() {
    let pol = Politica { master: vec![grupo()], ..Default::default() };
    let level = conectar_com(pol.clone(), Credential::Domain(conta(true).expect("REFLEX_USUARIO_TESTE e REFLEX_SENHA_TESTE"))).await.unwrap();
    assert_eq!(level, Level::Master);
    match conectar_com(pol, Credential::Domain(conta(false).unwrap())).await {
        Err(ViewerError::DomainLogin(motivo)) => assert!(motivo.contains("incorret"), "{motivo}"),
        outro => panic!("{:?}", outro.map_err(|e| e.to_string())),
    }
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "usa o SSPI desta máquina (Negotiate local)"]
async fn ntlm_is_refused_when_the_policy_wants_kerberos() {
    // Fora do domínio o Negotiate é NTLM.
    let e = conectar(Politica { ver: vec!["S-1-5-11".into()], somente_kerberos: true, ..Default::default() }).await.unwrap_err();
    assert!(e.to_string().contains("Kerberos"), "{e}");
}
