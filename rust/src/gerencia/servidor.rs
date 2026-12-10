//! O gerenciador na rede: escuta na porta [`PORTA`](super::proto::PORTA)
//! com o certificado desta máquina e atende quem entra (prova a senha por
//! SPAKE2), as máquinas gerenciadas (o elo: a política vai por ele), os
//! viewers (os contatos) e os gerentes (os pedidos).
//!
//! A base fica na memória ([`Central`]) e vai para o disco a cada mudança; a
//! cada mudança que chega às máquinas, a política nova vai pelo elo de cada
//! máquina conectada (ou `Removida`, se ela saiu da base).

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;

use super::base::{Arquivo, Base};
use super::proto::{DoGerenciador, Ola, ParaGerenciador, VERSAO};
use crate::auth::gerencia::{Agora, Custo, Tentativas};
use crate::auth::identity::AccessId;
use crate::auth::pake::{Pake, Role};
use crate::auth::store::Storage;
use crate::net::{Connection, Listener};
use crate::proto::frame::{read_known, write_msg};

/// Quanto se espera cada mensagem de quem conecta.
const ESPERA_MENSAGEM: Duration = Duration::from_secs(30);
/// De quanto em quanto tempo o elo pinga a máquina.
const PING: Duration = Duration::from_secs(30);

/// O gerenciador rodando: a base, as máquinas conectadas agora e as
/// tentativas de senha por endereço.
pub struct Central<S: Storage> {
    arquivo: Arquivo<S>,
    base: Mutex<Base>,
    online: Mutex<Vec<(AccessId, u64, mpsc::UnboundedSender<DoGerenciador>)>>,
    proximo_elo: AtomicU64,
    tentativas: Mutex<HashMap<IpAddr, Tentativas>>,
    /// O custo da senha nova, quando um gerente troca.
    custo: Custo,
}

fn agora() -> u64 {
    crate::auth::unix_now()
}

impl<S: Storage> Central<S> {
    /// A base do arquivo; `None` se não há gerenciador aqui.
    pub fn abrir(arquivo: Arquivo<S>, custo: Custo) -> Result<Option<Self>, String> {
        let Some(base) = arquivo.carregar()? else { return Ok(None) };
        Ok(Some(Self { arquivo, base: Mutex::new(base), online: Mutex::default(), proximo_elo: AtomicU64::new(1), tentativas: Mutex::default(), custo }))
    }

    pub fn nome(&self) -> String {
        self.base.lock().map(|b| b.nome.clone()).unwrap_or_default()
    }

    /// Uma cópia da base (para ler sem segurar a trava).
    pub fn base(&self) -> Base {
        self.base.lock().expect("trava da base").clone()
    }

    /// As máquinas com o elo aberto agora.
    pub fn online(&self) -> Vec<AccessId> {
        let mut ids: Vec<AccessId> = self.online.lock().expect("trava do elo").iter().map(|(id, _, _)| id.clone()).collect();
        ids.dedup();
        ids
    }

    /// Muda a base, grava e, se a política mudou, manda a nova a cada máquina
    /// conectada.
    fn alterar<T>(&self, f: impl FnOnce(&mut Base, &[AccessId]) -> T) -> T {
        let online = self.online();
        let mut base = self.base.lock().expect("trava da base");
        let antes = base.versao;
        let r = f(&mut base, &online);
        if let Err(e) = self.arquivo.gravar(&base) {
            log::error!("gerenciador: base não gravada: {e}");
        }
        if base.versao != antes {
            for (id, _, tx) in self.online.lock().expect("trava do elo").iter() {
                let msg = base.politica_de(id).map_or(DoGerenciador::Removida, DoGerenciador::Politica);
                let _ = tx.send(msg);
            }
        }
        r
    }

    fn espera(&self, ip: IpAddr) -> Option<u64> {
        self.tentativas.lock().ok()?.get(&ip).and_then(|t| t.espera(agora()))
    }

    fn falhou(&self, ip: IpAddr) {
        if let Ok(mut t) = self.tentativas.lock() {
            t.entry(ip).or_default().falhou(agora());
        }
    }

    fn acertou(&self, ip: IpAddr) {
        if let Ok(mut t) = self.tentativas.lock() {
            t.remove(&ip);
        }
    }
}

/// Atende até o listener fechar.
pub async fn servir<S: Storage + Send + Sync + 'static>(mut listener: Listener, central: Arc<Central<S>>) {
    while let Some(entrada) = listener.accept().await {
        match entrada {
            Ok(conn) => {
                let central = central.clone();
                tokio::spawn(async move {
                    if let Err(e) = atender(conn.clone(), central).await {
                        log::info!("gerenciador: {} — {e}", conn.remote_addr());
                    }
                });
            }
            Err(e) => log::debug!("gerenciador: conexão recusada no TLS: {e}"),
        }
    }
}

async fn ler<R: AsyncRead + Unpin>(r: &mut R) -> Result<ParaGerenciador, String> {
    match tokio::time::timeout(ESPERA_MENSAGEM, read_known::<_, ParaGerenciador>(r)).await {
        Ok(Ok(m)) => Ok(m),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("sem resposta".into()),
    }
}

async fn mandar<W: AsyncWrite + Unpin>(w: &mut W, msg: &DoGerenciador) -> Result<(), String> {
    write_msg(w, msg).await.map_err(|e| e.to_string())
}

/// Recusa com o motivo e espera o outro lado ler (fechar já perderia a mensagem).
async fn recusar<W: AsyncWrite + Unpin, R: AsyncRead + Unpin>(w: &mut W, r: &mut R, motivo: &str) -> Result<(), String> {
    mandar(w, &DoGerenciador::Recusado(motivo.to_string())).await?;
    let _ = tokio::time::timeout(Duration::from_secs(2), read_known::<_, ParaGerenciador>(r)).await;
    Err(motivo.to_string())
}

async fn atender<S: Storage + Send + Sync + 'static>(conn: Arc<dyn Connection>, central: Arc<Central<S>>) -> Result<(), String> {
    let (mut w, mut r) = conn.accept_bi().await.map_err(|e| e.to_string())?;
    let quem = AccessId::of_cert(&conn.peer_cert());
    let ola = match tokio::time::timeout(ESPERA_MENSAGEM, read_known::<_, Ola>(&mut r)).await {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => return Err(e.to_string()),
        Err(_) => return Err("sem resposta".into()),
    };
    let versao = match &ola {
        Ola::Entrar { versao, .. } | Ola::Host { versao, .. } | Ola::Saiu { versao } | Ola::Viewer { versao } | Ola::Gerente { versao } => *versao,
    };
    if versao != VERSAO {
        return recusar(&mut w, &mut r, "o Reflex desta máquina e o do gerenciador são de versões diferentes: atualize os dois").await;
    }
    match ola {
        Ola::Entrar { maquina, usuarios, .. } => {
            let ip = conn.remote_addr().ip();
            if let Some(s) = central.espera(ip) {
                return recusar(&mut w, &mut r, &format!("muitas tentativas com a senha errada; tente de novo daqui a {s} s")).await;
            }
            let base = central.base();
            mandar(&mut w, &DoGerenciador::Desafio { nome: base.nome.clone(), sal: base.senha.sal.clone(), custo: base.senha.custo }).await?;
            let ParaGerenciador::Spake(dela) = ler(&mut r).await? else { return Err("esperava o SPAKE2".into()) };
            let (pake, minha) = Pake::start_secret(&base.senha.verificador, Role::Host);
            mandar(&mut w, &DoGerenciador::Spake(minha)).await?;
            let Ok(confirmado) = pake.finish(&dela, &conn.channel_binding()) else { return recusar(&mut w, &mut r, "mensagem SPAKE2 inválida").await };
            let ParaGerenciador::Prova(prova) = ler(&mut r).await? else { return Err("esperava a prova".into()) };
            if !confirmado.verify_peer(&prova) {
                central.falhou(ip);
                return recusar(&mut w, &mut r, "a senha do gerenciador não confere").await;
            }
            central.acertou(ip);
            mandar(&mut w, &DoGerenciador::Prova(confirmado.my_proof())).await?;
            let politica = central.alterar(|b, _| {
                b.entrou(quem.clone(), maquina, &usuarios, agora());
                b.politica_de(&quem)
            });
            let politica = politica.ok_or("a máquina não ficou na base")?;
            mandar(&mut w, &DoGerenciador::BemVindo { nome: base.nome, politica }).await?;
            // Espera a máquina fechar (ela grava antes).
            let _ = tokio::time::timeout(Duration::from_secs(5), read_known::<_, ParaGerenciador>(&mut r)).await;
            Ok(())
        }
        Ola::Saiu { .. } => {
            central.alterar(|b, _| b.saiu(&quem, agora()));
            mandar(&mut w, &DoGerenciador::Ok).await?;
            let _ = tokio::time::timeout(Duration::from_secs(2), read_known::<_, ParaGerenciador>(&mut r)).await;
            Ok(())
        }
        Ola::Viewer { .. } => loop {
            match ler(&mut r).await {
                Ok(ParaGerenciador::Contatos) => {
                    let contatos = central.base().contatos_de(&quem, &central.online(), &Agora::local());
                    mandar(&mut w, &DoGerenciador::Contatos(contatos)).await?;
                }
                Ok(_) => {}
                Err(_) => return Ok(()),
            }
        },
        Ola::Gerente { .. } => {
            if !central.base().e_gerente(&quem) {
                return recusar(&mut w, &mut r, &format!("este viewer ({quem}) não é gerente de {}", central.nome())).await;
            }
            mandar(&mut w, &DoGerenciador::Ok).await?;
            loop {
                let pedido = match ler(&mut r).await {
                    Ok(ParaGerenciador::Pedido(p)) => p,
                    Ok(_) => continue,
                    Err(_) => return Ok(()),
                };
                // A troca de senha deriva com Argon2: fora da thread do tokio.
                let c = central.clone();
                let q = quem.clone();
                let resposta = tokio::task::spawn_blocking(move || {
                    let custo = c.custo;
                    c.alterar(|b, online| b.pedido(&q, pedido, online, agora(), custo))
                })
                .await
                .map_err(|e| e.to_string())?;
                mandar(&mut w, &DoGerenciador::Resposta(resposta)).await?;
            }
        }
        Ola::Host { maquina, politica, .. } => elo(conn, central, quem, maquina, politica, w, r).await,
    }
}

/// O elo com uma máquina gerenciada: manda a política quando muda e recebe o
/// log dela, até cair.
async fn elo<S: Storage + Send + Sync + 'static>(
    conn: Arc<dyn Connection>,
    central: Arc<Central<S>>,
    quem: AccessId,
    maquina: super::proto::InfoMaquina,
    tem: u64,
    mut w: crate::net::BoxWrite,
    mut r: crate::net::BoxRead,
) -> Result<(), String> {
    let conhecida = central.alterar(|b, _| b.contato(&quem, maquina, agora()));
    if !conhecida {
        log::info!("gerenciador: {quem} não está na base; avisando que foi removida");
        mandar(&mut w, &DoGerenciador::Removida).await?;
        let _ = tokio::time::timeout(Duration::from_secs(5), read_known::<_, ParaGerenciador>(&mut r)).await;
        return Ok(());
    }
    let (tx, mut rx) = mpsc::unbounded_channel();
    let numero = central.proximo_elo.fetch_add(1, Ordering::Relaxed);
    {
        // Registra e, sob a mesma trava da base, confere a versão: nenhuma
        // mudança entre uma coisa e outra se perde.
        let base = central.base.lock().expect("trava da base");
        central.online.lock().expect("trava do elo").push((quem.clone(), numero, tx.clone()));
        if base.versao > tem {
            if let Some(p) = base.politica_de(&quem) {
                let _ = tx.send(DoGerenciador::Politica(p));
            }
        }
    }
    log::info!("gerenciador: elo com {quem} ({})", conn.remote_addr());
    let (in_tx, mut in_rx) = mpsc::unbounded_channel();
    let leitor = tokio::spawn(async move {
        while let Ok(m) = read_known::<_, ParaGerenciador>(&mut r).await {
            if in_tx.send(m).is_err() {
                break;
            }
        }
    });
    let mut ping = tokio::time::interval(PING);
    let fim = loop {
        tokio::select! {
            m = rx.recv() => {
                let Some(m) = m else { break Ok(()) };
                let removida = m == DoGerenciador::Removida;
                if let Err(e) = mandar(&mut w, &m).await {
                    break Err(e);
                }
                if removida {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    break Ok(());
                }
            }
            m = in_rx.recv() => match m {
                Some(ParaGerenciador::Log(linhas)) => central.alterar(|b, _| b.log_da_maquina(&quem, linhas)),
                Some(_) => {}
                None => break Ok(()),
            },
            _ = ping.tick() => {
                if let Err(e) = mandar(&mut w, &DoGerenciador::Ping).await {
                    break Err(e);
                }
            }
        }
    };
    leitor.abort();
    central.online.lock().expect("trava do elo").retain(|(_, n, _)| *n != numero);
    log::info!("gerenciador: elo com {quem} fechou");
    fim
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::gerencia::Horario;
    use crate::auth::identity::Identity;
    use crate::auth::store::MemStorage;
    use crate::gerencia::cliente;
    use crate::gerencia::proto::{InfoMaquina, Onde, PedidoGerente, Pessoa, Quem, Regra, RespostaGerente};
    use crate::net::LocalCert;
    use crate::proto::perms::Level;

    const SENHA: &str = "a senha do gerente";

    fn cert(nome: &str) -> (LocalCert, AccessId) {
        let id = Identity::generate(nome).unwrap();
        let acesso = id.access_id();
        (LocalCert { cert_der: id.cert_der, key_der: id.key_der }, acesso)
    }

    fn info() -> InfoMaquina {
        InfoMaquina { nome: "caixa".into(), porta: 47800, enderecos: vec!["10.0.0.5:47800".into()] }
    }

    /// A próxima mensagem do elo que não é ping.
    async fn proxima(r: &mut crate::net::BoxRead) -> DoGerenciador {
        loop {
            let m = tokio::time::timeout(Duration::from_secs(10), read_known::<_, DoGerenciador>(r)).await.expect("o elo não mandou nada").unwrap();
            if m != DoGerenciador::Ping {
                return m;
            }
        }
    }

    fn uma(r: (AccessId, Vec<RespostaGerente>)) -> RespostaGerente {
        r.1.into_iter().next().unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn enter_link_contacts_and_manager_requests() {
        let (cg, idg) = cert("gerenciador");
        let (cm, idm) = cert("maquina");
        let (cv, idv) = cert("viewer");
        let arquivo = Arquivo::new(MemStorage::default(), b"k".to_vec());
        arquivo.gravar(&Base::nova("Central", SENHA, idv.clone(), 1000, Custo::LEVE).unwrap()).unwrap();
        let central = Arc::new(Central::abrir(arquivo, Custo::LEVE).unwrap().unwrap());
        let listener = Listener::bind("127.0.0.1:0".parse().unwrap(), &cg).await.unwrap();
        let end = format!("127.0.0.1:{}", listener.port());
        tokio::spawn(servir(listener, central.clone()));

        // A senha errada não entra.
        let e = cliente::entrar(&end, "outra senha qualquer", &cm, info(), vec![]).await.unwrap_err();
        assert!(e.contains("não confere"), "{e}");
        assert!(central.base().maquinas.is_empty());

        // A certa entra, e a máquina fica sabendo quem é o gerenciador.
        let (g, politica) = cliente::entrar(&end, SENHA, &cm, info(), vec![]).await.unwrap();
        assert_eq!((g.nome.as_str(), &g.chave), ("Central", &idg));
        assert!(politica.entradas.is_empty());
        assert!(crate::auth::gerencia::senha_confere(&politica.senha_saida, SENHA));

        // O elo da máquina.
        let mut elo = cliente::conectar(&end, &cm, Some(idg.clone())).await.unwrap();
        write_msg(&mut elo.w, &Ola::Host { versao: VERSAO, maquina: info(), politica: politica.numero }).await.unwrap();

        // O gerente libera o viewer nela, em horário comercial.
        let r = uma(cliente::pedir(&end, &cv, Some(idg.clone()), vec![PedidoGerente::SalvarPessoa(Pessoa { id: 0, nome: "Ana".into(), viewers: vec![idv.clone()], ativa: true })]).await.unwrap());
        assert_eq!(r, RespostaGerente::Ok);
        let ana = central.base().pessoas[0].id;
        let comercial = Horario { dias: 0b11111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 };
        let regra = Regra { id: 0, quem: Quem::Pessoa(ana), onde: Onde::Maquina(idm.clone()), nivel: Level::FullControl, confirmar: false, quando: comercial };
        assert_eq!(uma(cliente::pedir(&end, &cv, None, vec![PedidoGerente::SalvarRegra(regra)]).await.unwrap()), RespostaGerente::Ok);

        // A política nova chega pelo elo (a da pessoa e depois a da regra).
        let p = loop {
            match proxima(&mut elo.r).await {
                DoGerenciador::Politica(p) if !p.entradas.is_empty() => break p,
                DoGerenciador::Politica(_) => {}
                m => panic!("{m:?}"),
            }
        };
        assert_eq!((p.entradas[0].viewer.clone(), p.entradas[0].quando), (idv.clone(), comercial));
        assert!(p.numero > politica.numero);

        // O viewer vê a máquina nos contatos, online.
        let (_, contatos) = cliente::contatos(&end, &cv, Some(idg.clone())).await.unwrap();
        assert_eq!(contatos.len(), 1);
        assert_eq!((contatos[0].nome.as_str(), contatos[0].online, contatos[0].impressao.clone()), ("caixa", true, idm.to_string()));
        // A máquina não é gerente.
        assert!(cliente::pedir(&end, &cm, None, vec![PedidoGerente::Estado]).await.unwrap_err().contains("não é gerente"));
        // Outro gerenciador no mesmo endereço não passa.
        assert!(cliente::contatos(&end, &cv, Some(idm.clone())).await.is_err());

        // Tirada pelo gerente: o elo recebe `Removida`.
        assert_eq!(uma(cliente::pedir(&end, &cv, None, vec![PedidoGerente::RemoverMaquina(idm.clone())]).await.unwrap()), RespostaGerente::Ok);
        assert_eq!(proxima(&mut elo.r).await, DoGerenciador::Removida);
        assert!(central.base().maquinas.is_empty());
    }
}
