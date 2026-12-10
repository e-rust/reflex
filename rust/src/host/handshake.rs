//! Handshake do host (§11): sobre o canal de controle, conferido TLS.
//!
//! 1. recebe `Hello`, manda o `Hello` do host (com os encoders);
//! 2. identifica o viewer pela chave (certificado TLS → `AccessId`);
//! 3. se cadastrado, resolve pela política; se não (ou se a máquina exige o
//!    domínio), pede a prova (`AuthNeeded`): o convite (SPAKE2) ou a conta do
//!    domínio (tokens do Negotiate), os dois amarrados ao channel binding do TLS;
//! 4. se a política exigir confirmação, pede ao usuário local (callback);
//! 5. manda `AuthResult`.
//!
//! Tudo o que toca o sistema (relógio, confirmação, binding) entra por
//! parâmetro, então o fluxo roda inteiro sobre um `tokio::io::duplex`.

use crate::auth::dominio::{self, Autenticado, DominioHost, PassoHost};
use crate::auth::identity::AccessId;
use crate::auth::invite::InviteState;
use crate::auth::pake::{Pake, Role};
use crate::auth::policy::{decide, Grant};
use crate::auth::store::StoreData;
use crate::proto::frame::{read_known, write_msg, FrameError};
use crate::proto::msg::{AuthResult, Control, Hello};
#[cfg(test)]
use crate::proto::msg::Caps;
use tokio::io::{AsyncRead, AsyncWrite};

/// O que o host precisa saber do ambiente (injetado pra testar).
pub struct Env<'a> {
    pub store: &'a StoreData,
    pub host_hello: Hello,
    /// Channel binding do TLS (igual nos dois lados só no mesmo canal).
    pub binding: [u8; 32],
    pub now: u64,
    /// A conta do domínio, se a política da máquina tem grupos.
    pub dominio: Option<DominioHost>,
}

/// Rodadas da troca de tokens (o Kerberos usa 1, o NTLM 2).
const MAX_PASSOS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// `dominio`: a conta do domínio, se entrou por ela (o vigia do horário
    /// confere os grupos dela de novo).
    Granted { peer: AccessId, grant: Grant, session_id: u64, decoders: Vec<crate::proto::codec::CodecCap>, dominio: Option<Autenticado> },
    Denied(String),
    /// Código de convite errado (conta para trocar o código depois de alguns).
    WrongCode,
}

#[derive(Debug, thiserror::Error)]
pub enum HandshakeError {
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error("viewer mandou {0} em vez de {1}")]
    Unexpected(&'static str, &'static str),
    #[error("conta do domínio: {0}")]
    Domain(String),
}

fn control_name(c: &Control) -> &'static str {
    match c {
        Control::Hello(_) => "Hello",
        Control::InviteStart { .. } => "InviteStart",
        Control::InviteConfirm { .. } => "InviteConfirm",
        Control::DomainToken { .. } => "DomainToken",
        _ => "outra",
    }
}

/// Roda o handshake. `confirm` é chamado quando a política pede confirmação do
/// usuário local; devolve `true` se alguém permitiu.
pub async fn run<S, R, F, Fut>(write: &mut S, read: &mut R, env: &Env<'_>, peer_cert: &[u8], next_session_id: u64, confirm: F) -> Result<Outcome, HandshakeError>
where
    S: AsyncWrite + Unpin,
    R: AsyncRead + Unpin,
    F: FnOnce(Grant) -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    // 1. Hello ↔ Hello.
    let hello: Hello = match read_known::<_, Control>(read).await? {
        Control::Hello(h) => h,
        other => return Err(HandshakeError::Unexpected(control_name(&other), "Hello")),
    };
    let decoders = hello.caps.decoders.clone();
    write_msg(write, &Control::Hello(env.host_hello.clone())).await?;
    if let Some(reason) = crate::proto::version_mismatch(hello.proto, "o viewer") {
        write_msg(write, &Control::AuthResult(AuthResult::denied(&reason))).await?;
        return Ok(Outcome::Denied(reason));
    }

    let peer = AccessId::of_cert(peer_cert);
    let exige_dominio = env.dominio.as_ref().is_some_and(|d| d.politica.exigir_dominio);
    let registered = !exige_dominio && env.store.find(&peer).is_some();
    let mut autenticado = None;

    // Máquina gerenciada: quem tem regra, mas fora do horário, sabe o motivo
    // já, e o convite não o põe para dentro. Com a conta do domínio aberta,
    // ainda pode entrar por ela (pelos grupos que valem agora).
    let bloqueado = env.store.bloqueio(&peer).filter(|_| !registered);
    if let Some(motivo) = bloqueado.filter(|_| env.dominio.is_none()) {
        write_msg(write, &Control::AuthResult(AuthResult::denied(motivo))).await?;
        return Ok(Outcome::Denied(motivo.to_string()));
    }
    let convite = !exige_dominio && bloqueado.is_none();

    // 2/3. Quem não é cadastrado prova pelo convite (SPAKE2) ou pela conta do
    // domínio: o host diz quais valem, e o viewer sem nenhum desiste (sem
    // ficar esperando um pelo outro).
    let decision = if registered {
        decide(env.store, &peer, false, env.now)
    } else {
        let domain = env.dominio.as_ref().map(|d| d.alvo.clone());
        write_msg(write, &Control::AuthNeeded { invite: convite, domain }).await?;
        match (read_known::<_, Control>(read).await?, &env.dominio) {
            (Control::InviteStart { spake }, _) if convite => {
                if !prove_invite(write, read, spake, &env.store.invite, &env.binding, env.now).await? {
                    write_msg(write, &Control::AuthResult(AuthResult::denied("código de convite incorreto (ou vencido: ele troca a cada 10 min)"))).await?;
                    return Ok(Outcome::WrongCode);
                }
                decide(env.store, &peer, true, env.now)
            }
            (Control::DomainToken { token }, Some(d)) => match prove_domain(write, read, d, &env.binding, token).await? {
                Ok(quem) => {
                    log::info!("conta do domínio {} ({}; {} grupos)", quem.usuario, if quem.kerberos { "Kerberos" } else { "NTLM" }, quem.grupos.len());
                    let decisao = dominio::decidir(env.store, &d.politica, &quem, env.now);
                    autenticado = Some(quem);
                    decisao
                }
                Err(motivo) => {
                    let reason = format!("a conta do domínio não foi aceita: {motivo}");
                    write_msg(write, &Control::AuthResult(AuthResult::denied(&reason))).await?;
                    return Ok(Outcome::Denied(reason));
                }
            },
            (other, _) => return Err(HandshakeError::Unexpected(control_name(&other), "InviteStart ou DomainToken")),
        }
    };

    // 4. Política.
    let grant = match decision {
        Ok(g) => g,
        Err(e) => {
            write_msg(write, &Control::AuthResult(AuthResult::denied(e.to_string()))).await?;
            return Ok(Outcome::Denied(e.to_string()));
        }
    };

    // 5. Confirmação do usuário local, se preciso.
    if grant.needs_confirmation {
        write_msg(write, &Control::AwaitingConfirmation).await?;
        if !confirm(grant.clone()).await {
            write_msg(write, &Control::AuthResult(AuthResult::denied("o usuário na máquina recusou"))).await?;
            return Ok(Outcome::Denied("recusado na máquina".into()));
        }
    }

    write_msg(
        write,
        &Control::AuthResult(AuthResult { ok: true, reason: String::new(), session_id: next_session_id, level: Some(grant.level), perms: grant.perms }),
    )
    .await?;
    Ok(Outcome::Granted { peer, grant, session_id: next_session_id, decoders, dominio: autenticado })
}

/// A troca de tokens do Negotiate, a partir do 1º do viewer: `Ok(Ok(quem))`
/// se provou a conta, `Ok(Err(motivo))` se o SSPI/GSSAPI recusou. Cada passo
/// pode falar com o controlador de domínio: roda fora da thread do tokio.
async fn prove_domain<S, R>(write: &mut S, read: &mut R, d: &DominioHost, binding: &[u8; 32], first: Vec<u8>) -> Result<Result<Autenticado, String>, HandshakeError>
where
    S: AsyncWrite + Unpin,
    R: AsyncRead + Unpin,
{
    let mut aceitador = match (d.aceitador)(binding) {
        Ok(a) => a,
        Err(e) => return Ok(Err(e)),
    };
    let mut token = first;
    for _ in 0..MAX_PASSOS {
        let (a, passo) = tokio::task::spawn_blocking(move || {
            let r = aceitador.passo(&token);
            (aceitador, r)
        })
        .await
        .map_err(|e| HandshakeError::Domain(e.to_string()))?;
        aceitador = a;
        match passo {
            Err(e) => return Ok(Err(e)),
            Ok(PassoHost::Continua(out)) => {
                write_msg(write, &Control::DomainToken { token: out }).await?;
                token = match read_known::<_, Control>(read).await? {
                    Control::DomainToken { token } => token,
                    other => return Err(HandshakeError::Unexpected(control_name(&other), "DomainToken")),
                };
            }
            Ok(PassoHost::Pronto { resposta, quem }) => {
                if let Some(r) = resposta {
                    write_msg(write, &Control::DomainToken { token: r }).await?;
                }
                return Ok(Ok(quem));
            }
        }
    }
    Ok(Err("troca de tokens longa demais".into()))
}

/// SPAKE2 do lado do host, com o código de agora (`now`), a partir da 1ª
/// mensagem do viewer: `Ok(true)` se ele provou o mesmo código.
async fn prove_invite<S, R>(write: &mut S, read: &mut R, viewer_msg: Vec<u8>, invite: &InviteState, binding: &[u8], now: u64) -> Result<bool, HandshakeError>
where
    S: AsyncWrite + Unpin,
    R: AsyncRead + Unpin,
{
    // O código atual do host; se o compartilhar está desligado, usa um código
    // impossível pra manter o protocolo simétrico (vai falhar de qualquer jeito).
    let code = invite.current_code(now).unwrap_or_default();
    let (pake, host_msg) = Pake::start(&code, Role::Host);
    write_msg(write, &Control::InviteReply { spake: host_msg }).await?;
    let confirmed = match pake.finish(&viewer_msg, binding) {
        Ok(c) => c,
        Err(_) => return Ok(false),
    };
    write_msg(write, &Control::InviteConfirm { mac: confirmed.my_proof() }).await?;
    let peer_confirm = match read_known::<_, Control>(read).await? {
        Control::InviteConfirm { mac } => mac,
        other => return Err(HandshakeError::Unexpected(control_name(&other), "InviteConfirm")),
    };
    Ok(confirmed.verify_peer(&peer_confirm))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::pake::{Pake as VPake, Role as VRole};
    use crate::auth::store::{Actor, User};
    use crate::proto::perms::{Level, Perms};

    fn hello() -> Hello {
        Hello { proto: crate::proto::PROTOCOL_VERSION, app_version: "t".into(), machine_name: "host".into(), caps: Caps::default() }
    }

    fn store_with(users: &[(u8, Level)]) -> StoreData {
        let mut s = StoreData::default();
        for &(n, lvl) in users {
            s.add_user(&Actor::LocalAdmin, User::new(AccessId::of_cert(&[n]), "u", lvl)).unwrap();
        }
        s
    }

    /// Roda o handshake do host contra um "viewer" de teste e devolve os dois lados.
    async fn exchange(store: StoreData, peer_cert: Vec<u8>, viewer: impl FnOnce(tokio::io::DuplexStream) -> tokio::task::JoinHandle<AuthResult> + Send, confirm: bool) -> (Outcome, AuthResult) {
        exchange_with(store, None, peer_cert, viewer, confirm).await
    }

    async fn exchange_with(
        store: StoreData,
        dominio: Option<DominioHost>,
        peer_cert: Vec<u8>,
        viewer: impl FnOnce(tokio::io::DuplexStream) -> tokio::task::JoinHandle<AuthResult> + Send,
        confirm: bool,
    ) -> (Outcome, AuthResult) {
        let (host_io, viewer_io) = tokio::io::duplex(8192);
        let (mut r, mut w) = tokio::io::split(host_io);
        let env = Env { store: &store, host_hello: hello(), binding: [7u8; 32], now: 100, dominio };
        let v = viewer(viewer_io);
        let outcome = run(&mut w, &mut r, &env, &peer_cert, 42, |_g| async move { confirm }).await.unwrap();
        (outcome, v.await.unwrap())
    }

    /// Viewer mínimo: manda Hello, lê Hello, (opcional convite), lê o AuthResult.
    fn plain_viewer(binding: [u8; 32], invite_code: Option<String>, registered: bool) -> impl FnOnce(tokio::io::DuplexStream) -> tokio::task::JoinHandle<AuthResult> {
        move |io| {
            tokio::spawn(async move {
                let (mut r, mut w) = tokio::io::split(io);
                write_msg(&mut w, &Control::Hello(hello())).await.unwrap();
                let _: Control = read_known(&mut r).await.unwrap(); // Hello do host
                if !registered {
                    // O host pede a prova a quem não é cadastrado.
                    assert!(matches!(read_known::<_, Control>(&mut r).await.unwrap(), Control::AuthNeeded { invite: true, .. }));
                    let code = invite_code.clone().unwrap_or_default();
                    let (pake, msg) = VPake::start(&code, VRole::Viewer);
                    write_msg(&mut w, &Control::InviteStart { spake: msg }).await.unwrap();
                    let reply = match read_known::<_, Control>(&mut r).await.unwrap() {
                        Control::InviteReply { spake } => spake,
                        other => return deny_or(other),
                    };
                    let confirmed = pake.finish(&reply, &binding).unwrap();
                    // host manda InviteConfirm (ou AuthResult de negação)
                    match read_known::<_, Control>(&mut r).await.unwrap() {
                        Control::InviteConfirm { .. } => {}
                        Control::AuthResult(ar) => return ar,
                        _ => return AuthResult::denied("x"),
                    }
                    write_msg(&mut w, &Control::InviteConfirm { mac: confirmed.my_proof() }).await.unwrap();
                }
                loop {
                    match read_known::<_, Control>(&mut r).await.unwrap() {
                        Control::AwaitingConfirmation => continue,
                        Control::AuthResult(ar) => return ar,
                        _ => return AuthResult::denied("inesperado"),
                    }
                }
            })
        }
    }

    fn deny_or(_c: Control) -> AuthResult {
        AuthResult::denied("fluxo inesperado")
    }

    #[tokio::test]
    async fn registered_user_is_granted_by_key() {
        let store = store_with(&[(1, Level::FullControl)]);
        let (outcome, ar) = exchange(store, vec![1], plain_viewer([7u8; 32], None, true), false).await;
        assert!(matches!(outcome, Outcome::Granted { .. }));
        assert!(ar.ok && ar.session_id == 42 && ar.level == Some(Level::FullControl));
        assert!(ar.perms.contains(Perms::INPUT));
    }

    #[tokio::test]
    async fn outside_the_managed_schedule_the_reason_comes_at_once() {
        let mut store = store_with(&[]);
        store.bloqueios.push((AccessId::of_cert(&[3]), "fora do horário liberado para você nesta máquina (seg–sex, 08:00–18:00)".into()));
        // Sem pedir convite: o host já responde com o motivo.
        let (outcome, ar) = exchange(store, vec![3], plain_viewer([7u8; 32], None, true), false).await;
        assert!(matches!(&outcome, Outcome::Denied(m) if m.contains("fora do horário")), "{outcome:?}");
        assert!(!ar.ok && ar.reason.contains("08:00–18:00"));
    }

    #[tokio::test]
    async fn unknown_key_without_invite_is_denied() {
        let store = store_with(&[(1, Level::Master)]);
        let (outcome, ar) = exchange(store, vec![9], plain_viewer([7u8; 32], Some(String::new()), false), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok);
    }

    #[tokio::test]
    async fn the_code_shown_now_is_the_one_accepted_and_not_one_from_the_future() {
        let mut store = store_with(&[]);
        store.invite.enable(Level::View, false, 100);
        // O `now` do teste é 100: o código de daqui a uma hora já é outro.
        let later = store.invite.current_code(100 + 3600).unwrap();
        let (outcome, _) = exchange(store, vec![51], plain_viewer([7u8; 32], Some(later), false), false).await;
        assert!(matches!(outcome, Outcome::WrongCode), "{outcome:?}");
    }

    #[tokio::test]
    async fn correct_invite_grants_access() {
        let mut store = store_with(&[]);
        store.invite.enable(Level::View, true, 100);
        // O código que a tela mostra agora (o `now` do teste é 100).
        let code = store.invite.current_code(100).unwrap();
        let (outcome, ar) = exchange(store, vec![50], plain_viewer([7u8; 32], Some(code), false), true).await;
        assert!(matches!(outcome, Outcome::Granted { .. }), "{outcome:?}");
        assert!(ar.ok && ar.level == Some(Level::View));
    }

    #[tokio::test]
    async fn wrong_invite_code_is_denied() {
        let mut store = store_with(&[]);
        store.invite.enable(Level::View, true, 100);
        let (outcome, ar) = exchange(store, vec![50], plain_viewer([7u8; 32], Some("000-000-000".into()), false), false).await;
        assert!(matches!(outcome, Outcome::WrongCode));
        assert!(!ar.ok && ar.reason.contains("incorreto"));
    }

    #[tokio::test]
    async fn confirmation_required_user_refuses() {
        let mut store = store_with(&[]);
        let mut u = User::new(AccessId::of_cert(&[2]), "s", Level::FullControl);
        u.confirm = true;
        store.add_user(&Actor::LocalAdmin, u).unwrap();
        let (outcome, ar) = exchange(store, vec![2], plain_viewer([7u8; 32], None, true), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok && ar.reason.contains("recusou"));
    }

    // --- Conta do domínio: um Negotiate de mentira em duas rodadas (como o
    // NTLM): o viewer manda "oi:<binding>", o host desafia, o viewer responde
    // "<usuario>|<binding>" e o host conhece só "joao".

    struct AceitadorFalso {
        binding: [u8; 32],
        desafiou: bool,
    }

    impl dominio::Aceitador for AceitadorFalso {
        fn passo(&mut self, token: &[u8]) -> Result<PassoHost, String> {
            if !self.desafiou {
                self.desafiou = true;
                return if token.ends_with(&self.binding) { Ok(PassoHost::Continua(b"desafio".to_vec())) } else { Err("canal diferente".into()) };
            }
            let texto = String::from_utf8_lossy(token);
            let usuario = texto.split('|').next().unwrap_or_default();
            if usuario != "joao" {
                return Err("usuário ou senha incorretos".into());
            }
            Ok(PassoHost::Pronto {
                resposta: Some(b"prova".to_vec()),
                quem: Autenticado { usuario: "EMPRESA\\joao".into(), grupos: vec!["EMPRESA\\Suporte".into()], kerberos: false },
            })
        }
    }

    fn dominio_falso(politica: dominio::Politica) -> DominioHost {
        DominioHost {
            alvo: "pc01.empresa.local".into(),
            politica,
            aceitador: std::sync::Arc::new(|b: &[u8; 32]| Ok(Box::new(AceitadorFalso { binding: *b, desafiou: false }) as Box<dyn dominio::Aceitador>)),
        }
    }

    fn suporte() -> dominio::Politica {
        dominio::Politica { controle_total: vec!["Suporte".into()], ..Default::default() }
    }

    /// Viewer pela conta do domínio: confere o `AuthNeeded`, troca os tokens.
    fn domain_viewer(binding: [u8; 32], usuario: &'static str, espera_convite: bool) -> impl FnOnce(tokio::io::DuplexStream) -> tokio::task::JoinHandle<AuthResult> {
        move |io| {
            tokio::spawn(async move {
                let (mut r, mut w) = tokio::io::split(io);
                write_msg(&mut w, &Control::Hello(hello())).await.unwrap();
                let _: Control = read_known(&mut r).await.unwrap();
                match read_known::<_, Control>(&mut r).await.unwrap() {
                    Control::AuthNeeded { invite, domain } => {
                        assert_eq!(invite, espera_convite);
                        assert_eq!(domain.as_deref(), Some("pc01.empresa.local"));
                    }
                    other => panic!("{other:?}"),
                }
                let mut oi = b"oi:".to_vec();
                oi.extend_from_slice(&binding);
                write_msg(&mut w, &Control::DomainToken { token: oi }).await.unwrap();
                loop {
                    match read_known::<_, Control>(&mut r).await.unwrap() {
                        Control::DomainToken { token } if token == b"desafio" => {
                            let mut t = format!("{usuario}|").into_bytes();
                            t.extend_from_slice(&binding);
                            write_msg(&mut w, &Control::DomainToken { token: t }).await.unwrap();
                        }
                        Control::DomainToken { .. } | Control::AwaitingConfirmation => continue,
                        Control::AuthResult(ar) => return ar,
                        other => panic!("{other:?}"),
                    }
                }
            })
        }
    }

    #[tokio::test]
    async fn domain_account_in_a_group_is_granted() {
        let (outcome, ar) = exchange_with(StoreData::default(), Some(dominio_falso(suporte())), vec![60], domain_viewer([7u8; 32], "joao", true), false).await;
        match outcome {
            Outcome::Granted { grant, .. } => assert_eq!(grant.name, "EMPRESA\\joao"),
            other => panic!("{other:?}"),
        }
        assert!(ar.ok && ar.level == Some(Level::FullControl));
    }

    #[tokio::test]
    async fn domain_account_outside_the_groups_is_denied() {
        let pol = dominio::Politica { ver: vec!["Financeiro".into()], ..Default::default() };
        let (outcome, ar) = exchange_with(StoreData::default(), Some(dominio_falso(pol)), vec![61], domain_viewer([7u8; 32], "joao", true), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok && ar.reason.contains("grupo"), "{}", ar.reason);
    }

    #[tokio::test]
    async fn wrong_domain_password_is_denied_with_the_reason() {
        let (outcome, ar) = exchange_with(StoreData::default(), Some(dominio_falso(suporte())), vec![62], domain_viewer([7u8; 32], "maria", true), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok && ar.reason.contains("incorretos"), "{}", ar.reason);
    }

    #[tokio::test]
    async fn token_from_another_channel_is_denied() {
        let (outcome, ar) = exchange_with(StoreData::default(), Some(dominio_falso(suporte())), vec![63], domain_viewer([9u8; 32], "joao", true), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok && ar.reason.contains("canal"), "{}", ar.reason);
    }

    #[tokio::test]
    async fn required_domain_ignores_the_registered_key_and_the_invite() {
        // O ID 1 é master cadastrado, mas a máquina exige o domínio.
        let store = store_with(&[(1, Level::Master)]);
        let pol = dominio::Politica { exigir_dominio: true, ..suporte() };
        let (outcome, ar) = exchange_with(store, Some(dominio_falso(pol)), vec![1], domain_viewer([7u8; 32], "joao", false), false).await;
        assert!(matches!(outcome, Outcome::Granted { .. }));
        assert_eq!(ar.level, Some(Level::FullControl));
    }

    #[tokio::test]
    async fn outside_the_schedule_the_invite_is_not_offered_but_the_domain_is() {
        // Gerenciada, o ID 65 fora do horário: com o domínio aberto, o host
        // não oferece o convite (que furaria o horário), só a conta.
        let mut store = store_with(&[]);
        store.invite.enable(Level::Master, false, 100);
        store.bloqueios.push((AccessId::of_cert(&[65]), "fora do horário".into()));
        let (outcome, ar) = exchange_with(store, Some(dominio_falso(suporte())), vec![65], domain_viewer([7u8; 32], "joao", false), false).await;
        assert!(matches!(outcome, Outcome::Granted { .. }), "{outcome:?}");
        assert_eq!(ar.level, Some(Level::FullControl));
    }

    #[tokio::test]
    async fn outside_the_schedule_an_invite_attempt_is_refused_even_with_the_domain() {
        let mut store = store_with(&[]);
        store.invite.enable(Level::Master, false, 100);
        let code = store.invite.current_code(100).unwrap();
        store.bloqueios.push((AccessId::of_cert(&[66]), "fora do horário".into()));
        let viewer = move |io: tokio::io::DuplexStream| {
            tokio::spawn(async move {
                let (mut r, mut w) = tokio::io::split(io);
                write_msg(&mut w, &Control::Hello(hello())).await.unwrap();
                let _: Control = read_known(&mut r).await.unwrap();
                assert!(matches!(read_known::<_, Control>(&mut r).await.unwrap(), Control::AuthNeeded { invite: false, .. }));
                // Tenta o convite assim mesmo.
                let (_pake, msg) = VPake::start(&code, VRole::Viewer);
                write_msg(&mut w, &Control::InviteStart { spake: msg }).await.unwrap();
                AuthResult::denied("fim")
            })
        };
        let (host_io, viewer_io) = tokio::io::duplex(8192);
        let (mut r, mut w) = tokio::io::split(host_io);
        let env = Env { store: &store, host_hello: hello(), binding: [7u8; 32], now: 100, dominio: Some(dominio_falso(suporte())) };
        let v = viewer(viewer_io);
        let resultado = run(&mut w, &mut r, &env, &[66], 42, |_g| async move { true }).await;
        v.await.unwrap();
        assert!(matches!(resultado, Err(HandshakeError::Unexpected(..))), "{:?}", resultado.map(|_| ()));
    }

    #[tokio::test]
    async fn domain_confirmation_asks_the_local_user() {
        let pol = dominio::Politica { pedir_confirmacao: true, ..suporte() };
        let (outcome, ar) = exchange_with(StoreData::default(), Some(dominio_falso(pol)), vec![64], domain_viewer([7u8; 32], "joao", true), false).await;
        assert!(matches!(outcome, Outcome::Denied(_)));
        assert!(!ar.ok && ar.reason.contains("recusou"));
    }

    #[tokio::test]
    async fn confirmation_required_user_accepts() {
        let mut store = store_with(&[]);
        let mut u = User::new(AccessId::of_cert(&[2]), "s", Level::FullControl);
        u.confirm = true;
        store.add_user(&Actor::LocalAdmin, u).unwrap();
        let (outcome, ar) = exchange(store, vec![2], plain_viewer([7u8; 32], None, true), true).await;
        assert!(matches!(outcome, Outcome::Granted { .. }));
        assert!(ar.ok);
    }
}
