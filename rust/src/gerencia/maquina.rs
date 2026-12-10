//! O gerenciamento no processo de fundo desta máquina (o serviço no Windows,
//! o agente no Linux): o elo com o gerenciador, quando ela é gerenciada, e o
//! gerenciador daqui, quando há um. E os pedidos da tela (pelo pipe de
//! configuração): entrar, criar o gerenciador, o estado.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::base::{Arquivo, Base};
use super::cliente;
use super::proto::{InfoMaquina, PedidoLocal, RespostaLocal, PORTA, VERSAO};
use super::servidor::{self, Central};
use crate::auth::gerencia::{Custo, Gerenciador};
use crate::auth::store::{Actor, FileStorage, SignedFile, StoreData, StoreError};
use crate::net::{Listener, LocalCert};
use crate::proto::frame::write_msg;
use crate::proto::msg::LogEntry;

/// Entre as conferências, quando a máquina não é gerenciada.
const OCIOSO: Duration = Duration::from_secs(5);
/// A espera depois de uma queda do elo: dobra até [`ESPERA_MAXIMA`].
const ESPERA_INICIAL: Duration = Duration::from_secs(5);
const ESPERA_MAXIMA: Duration = Duration::from_secs(60);
/// De quanto em quanto tempo o elo manda o log e confere o store.
const RODADA: Duration = Duration::from_secs(20);
/// De quanto em quanto tempo o "último contato" é gravado.
const GRAVAR_CONTATO: Duration = Duration::from_secs(300);

fn agora() -> u64 {
    crate::auth::unix_now()
}

/// A base do gerenciador desta máquina.
pub fn arquivo_da_base() -> Result<Arquivo<FileStorage>, String> {
    let dir = crate::platform::paths::machine_dir();
    let segredo = crate::identity_store::load_or_create_secret(&dir.join("secret.bin"))?;
    Ok(Arquivo::new(FileStorage { path: dir.join("gerenciador.json") }, segredo))
}

/// O que esta máquina conta de si ao gerenciador (bloqueia: DNS).
pub fn info_maquina(d: &StoreData) -> InfoMaquina {
    let porta = if d.config.port == 0 { crate::proto::DEFAULT_PORT } else { d.config.port };
    InfoMaquina { nome: crate::hoststore::hostname(), porta, enderecos: crate::hoststore::local_addresses(porta) }
}

/// O log de `d` que ainda não foi ao gerenciador. Pura.
pub fn log_pendente(d: &StoreData) -> Vec<LogEntry> {
    let Some(g) = &d.gerencia else { return Vec::new() };
    d.log.iter().filter(|l| l.time > g.log_enviado).cloned().collect()
}

/// A thread do gerenciamento (não volta).
pub fn rodar() {
    let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            log::error!("gerenciamento: runtime: {e}");
            return;
        }
    };
    rt.block_on(async {
        let cert = loop {
            match crate::agent::machine_cert() {
                Ok(c) => break c,
                Err(e) => {
                    log::warn!("gerenciamento: certificado da máquina: {e}");
                    tokio::time::sleep(ESPERA_MAXIMA).await;
                }
            }
        };
        tokio::spawn(gerenciador_quando_houver(cert.clone()));
        elo_da_maquina(cert).await;
    });
}

/// Sobe o gerenciador quando a base aparece e o derruba quando ela some.
async fn gerenciador_quando_houver(cert: LocalCert) {
    let mut rodando: Option<tokio::task::JoinHandle<()>> = None;
    let mut avisou = false;
    loop {
        let existe = arquivo_da_base().map(|a| a.carregar());
        match (existe, rodando.as_ref()) {
            (Ok(Ok(Some(_))), None) => match subir(&cert).await {
                Ok(t) => {
                    rodando = Some(t);
                    avisou = false;
                }
                Err(e) if !avisou => {
                    log::error!("gerenciador: {e}");
                    avisou = true;
                }
                Err(_) => {}
            },
            (Ok(Ok(None)), Some(t)) => {
                log::info!("gerenciador: a base foi apagada; parando");
                t.abort();
                rodando = None;
            }
            (Ok(Err(e)) | Err(e), _) if !avisou => {
                log::error!("gerenciador: {e}");
                avisou = true;
            }
            _ => {}
        }
        if rodando.as_ref().is_some_and(|t| t.is_finished()) {
            rodando = None;
        }
        tokio::time::sleep(OCIOSO).await;
    }
}

async fn subir(cert: &LocalCert) -> Result<tokio::task::JoinHandle<()>, String> {
    let central = Central::abrir(arquivo_da_base()?, Custo::PRODUCAO)?.ok_or("sem base")?;
    let addr = std::net::SocketAddr::new([0, 0, 0, 0].into(), PORTA);
    let listener = Listener::bind(addr, cert).await.map_err(|e| format!("porta {PORTA}: {e}"))?;
    log::info!("gerenciador {} escutando em {addr}", central.nome());
    Ok(tokio::spawn(servidor::servir(listener, Arc::new(central))))
}

/// O elo desta máquina com o gerenciador dela, para sempre: avisa a saída
/// pendente, liga quando é gerenciada e religa quando cai.
async fn elo_da_maquina(cert: LocalCert) {
    let mut espera = ESPERA_INICIAL;
    loop {
        match uma_vez(&cert).await {
            Ok(true) => espera = ESPERA_INICIAL,
            Ok(false) => espera = OCIOSO,
            Err(e) => {
                log::info!("gerenciamento: {e}; tentando de novo em {} s", espera.as_secs());
                tokio::time::sleep(espera).await;
                espera = (espera * 2).min(ESPERA_MAXIMA);
                continue;
            }
        }
        tokio::time::sleep(espera).await;
    }
}

/// `Ok(false)`: não é gerenciada; `Ok(true)`: o elo abriu e fechou direito.
async fn uma_vez(cert: &LocalCert) -> Result<bool, String> {
    let file = crate::hoststore::open_store()?;
    let d = file.load().map_err(|e| e.to_string())?;
    if let Some(g) = d.aviso_de_saida.clone() {
        match cliente::avisar_saida(&g, cert).await {
            Ok(()) => {
                log::info!("gerenciamento: {} sabe que esta máquina saiu", g.nome);
                file.update(|d| {
                    if d.aviso_de_saida.as_ref() == Some(&g) {
                        d.aviso_de_saida = None;
                    }
                    Ok(())
                })
                .map_err(|e| e.to_string())?;
            }
            // Fora do gerenciamento, tenta de novo mais devagar; num gerenciador
            // novo, o elo dele vem primeiro.
            Err(e) if d.gerencia.is_none() => return Err(format!("aviso de saída para {}: {e}", g.nome)),
            Err(e) => log::info!("gerenciamento: aviso de saída para {}: {e}", g.nome),
        }
    }
    let Some(g) = d.gerencia.map(|g| g.gerenciador) else { return Ok(false) };
    ligar(&file, &g, cert).await.map(|()| true)
}

/// O elo aberto: aplica a política que chega, manda o log, e fecha se a
/// máquina sair do gerenciamento por aqui.
async fn ligar(file: &SignedFile<FileStorage>, g: &Gerenciador, cert: &LocalCert) -> Result<(), String> {
    let cliente::Conversa { conn, mut w, mut r, .. } = cliente::conectar(&g.endereco, cert, Some(g.chave.clone())).await?;
    let d = file.load().map_err(|e| e.to_string())?;
    let numero = d.gerencia.as_ref().map_or(0, |x| x.politica);
    let info = tokio::task::spawn_blocking(move || info_maquina(&d)).await.map_err(|e| e.to_string())?;
    write_msg(&mut w, &super::proto::Ola::Host { versao: VERSAO, maquina: info, politica: numero }).await.map_err(|e| e.to_string())?;
    marcar_contato(file);
    log::info!("gerenciamento: elo com {} ({})", g.nome, conn.remote_addr());

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let leitor = tokio::spawn(async move {
        loop {
            let m = crate::proto::frame::read_known::<_, super::proto::DoGerenciador>(&mut r).await;
            let fim = m.is_err();
            if tx.send(m.map_err(|e| e.to_string())).is_err() || fim {
                break;
            }
        }
    });
    let mut rodada = tokio::time::interval(RODADA);
    let mut gravou = Instant::now();
    let fim = loop {
        tokio::select! {
            m = rx.recv() => match m {
                Some(Ok(super::proto::DoGerenciador::Politica(p))) => {
                    let n = p.numero;
                    match file.update(|d| d.aplicar_politica(&Actor::Gerenciador, p, agora())) {
                        Ok(()) => log::info!("gerenciamento: política {n} em vigor"),
                        Err(StoreError::StalePolicy) => {}
                        Err(e) => log::warn!("gerenciamento: política {n} não aplicada: {e}"),
                    }
                }
                Some(Ok(super::proto::DoGerenciador::Removida)) => {
                    let r = file.update(|d| {
                        d.sair_do_gerenciamento(&Actor::Gerenciador, None, agora())?;
                        d.log(agora(), "gerenciador", format!("{} tirou a máquina do gerenciamento", g.nome));
                        Ok(())
                    });
                    log::info!("gerenciamento: {} tirou esta máquina", g.nome);
                    break r.map_err(|e| e.to_string());
                }
                Some(Ok(super::proto::DoGerenciador::Ping)) => {
                    if let Err(e) = write_msg(&mut w, &super::proto::ParaGerenciador::Pong).await {
                        break Err(e.to_string());
                    }
                    if gravou.elapsed() >= GRAVAR_CONTATO {
                        marcar_contato(file);
                        gravou = Instant::now();
                    }
                }
                Some(Ok(super::proto::DoGerenciador::Recusado(m))) => break Err(m),
                Some(Ok(_)) => {}
                Some(Err(e)) => break Err(format!("o elo com {} caiu: {e}", g.nome)),
                None => break Err("o elo caiu".into()),
            },
            _ = rodada.tick() => {
                let Ok(d) = file.load() else { continue };
                // Saiu por aqui (ou entrou noutro): fecha; o laço de fora avisa.
                if d.gerencia.as_ref().map(|x| &x.gerenciador) != Some(g) {
                    break Ok(());
                }
                let linhas = log_pendente(&d);
                if let Some(ultima) = linhas.iter().map(|l| l.time).max() {
                    if let Err(e) = write_msg(&mut w, &super::proto::ParaGerenciador::Log(linhas)).await {
                        break Err(e.to_string());
                    }
                    let _ = file.update(|d| {
                        if let Some(x) = d.gerencia.as_mut() {
                            x.log_enviado = x.log_enviado.max(ultima);
                        }
                        Ok(())
                    });
                }
            }
        }
    };
    leitor.abort();
    conn.close("fim do elo");
    fim
}

fn marcar_contato(file: &SignedFile<FileStorage>) {
    let _ = file.update(|d| {
        if let Some(x) = d.gerencia.as_mut() {
            x.ultimo_contato = agora();
        }
        Ok(())
    });
}

/// Um pedido da tela (pelo pipe de configuração). Bloqueia (rede, Argon2):
/// chame fora de um runtime.
pub fn pedido_local(p: PedidoLocal, actor: &Actor) -> RespostaLocal {
    match atender_local(p, actor) {
        Ok(r) => r,
        Err(e) => RespostaLocal::Erro(e),
    }
}

fn atender_local(p: PedidoLocal, actor: &Actor) -> Result<RespostaLocal, String> {
    if !matches!(actor, Actor::LocalAdmin | Actor::LocalUser) {
        return Err("só quem está nesta máquina".into());
    }
    let por = if *actor == Actor::LocalAdmin { "administrador local" } else { "usuário local" };
    match p {
        PedidoLocal::Estado => {
            let d = crate::hoststore::open_store()?.load().map_err(|e| e.to_string())?;
            let aqui = arquivo_da_base()?.carregar().ok().flatten().map(|b| b.nome);
            Ok(RespostaLocal::Estado { gerencia: d.gerencia.as_ref().map(|g| g.info()), gerenciador_aqui: aqui })
        }
        PedidoLocal::Entrar { endereco, senha } => {
            let file = crate::hoststore::open_store()?;
            let d = file.load().map_err(|e| e.to_string())?;
            if d.gerenciada() {
                return Err("esta máquina já é gerenciada".into());
            }
            let cert = crate::agent::machine_cert()?;
            let usuarios = d.users.iter().map(|u| u.to_info()).collect();
            let info = info_maquina(&d);
            let (g, politica) = cliente::bloqueante(cliente::entrar(&endereco, &senha.0, &cert, info, usuarios))?;
            let nome = g.nome.clone();
            file.update(|d| {
                d.entrar_no_gerenciamento(actor, g, politica, agora())?;
                d.log(agora(), por, format!("pôs a máquina no gerenciamento de {nome}"));
                Ok(())
            })
            .map_err(|e| e.to_string())?;
            log::info!("gerenciamento: esta máquina entrou no gerenciamento de {nome}");
            Ok(RespostaLocal::Ok)
        }
        PedidoLocal::CriarGerenciador { nome, senha, gerente } => {
            let arquivo = arquivo_da_base()?;
            if arquivo.carregar()?.is_some() {
                return Err("já há um gerenciador nesta máquina".into());
            }
            let base = Base::nova(&nome, &senha.0, gerente, agora(), Custo::PRODUCAO)?;
            arquivo.gravar(&base)?;
            log::info!("gerenciamento: gerenciador {} criado ({por})", base.nome);
            Ok(RespostaLocal::Ok)
        }
        PedidoLocal::ApagarGerenciador { senha } => {
            let arquivo = arquivo_da_base()?;
            let base = arquivo.carregar()?.ok_or("não há gerenciador nesta máquina")?;
            if !crate::auth::gerencia::senha_confere(&base.senha.saida, &senha.0) {
                return Err("a senha do gerenciador não confere".into());
            }
            let caminho = crate::platform::paths::machine_dir().join("gerenciador.json");
            std::fs::remove_file(&caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
            log::info!("gerenciamento: gerenciador {} apagado ({por})", base.nome);
            Ok(RespostaLocal::Ok)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::gerencia::Gerencia;
    use crate::auth::identity::AccessId;

    #[test]
    fn only_the_log_after_the_last_send_goes() {
        let mut d = StoreData::default();
        assert!(log_pendente(&d).is_empty());
        d.gerencia = Some(Gerencia {
            gerenciador: Gerenciador { nome: "C".into(), endereco: "x:1".into(), chave: AccessId::of_cert(&[1]) },
            desde: 0,
            ultimo_contato: 0,
            politica: 1,
            senha_saida: String::new(),
            tentativas: Default::default(),
            entradas: vec![],
            grupos: vec![],
            log_enviado: 10,
        });
        d.log(5, "a", "velha");
        d.log(11, "a", "nova");
        let p = log_pendente(&d);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].text, "nova");
    }

    #[test]
    fn a_remote_master_cannot_use_the_local_requests() {
        assert!(matches!(pedido_local(PedidoLocal::Estado, &Actor::RemoteMaster(AccessId::of_cert(&[1]))), RespostaLocal::Erro(_)));
    }
}
