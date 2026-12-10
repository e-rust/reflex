//! Falar com um gerenciador: entrar (provando a senha), o elo da máquina
//! gerenciada, o aviso de saída, os contatos de um viewer e os pedidos de um
//! gerente. Uma conexão por conversa; o gerenciador é reconhecido pelo
//! certificado (o `AccessId` guardado), menos na entrada, em que quem prova é
//! a senha (o SPAKE2 amarrado ao canal TLS: um impostor não sabe o segredo).

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};

use super::proto::{Contato, DoGerenciador, InfoMaquina, Ola, ParaGerenciador, PedidoGerente, RespostaGerente, VERSAO};
use crate::auth::gerencia::{self, Gerenciador, Politica};
use crate::auth::identity::AccessId;
use crate::auth::pake::{Pake, Role};
use crate::net::{BoxRead, BoxWrite, Connection, LocalCert, ServerCheck, TransportMode};
use crate::proto::frame::{read_known, write_msg};
use crate::proto::msg::UserInfo;

/// Quanto se espera cada resposta do gerenciador.
const ESPERA: Duration = Duration::from_secs(20);

/// Uma conversa aberta com um gerenciador.
pub struct Conversa {
    pub conn: Arc<dyn Connection>,
    pub w: BoxWrite,
    pub r: BoxRead,
    /// A chave (o ID) do gerenciador do outro lado.
    pub chave: AccessId,
}

/// Conecta ao gerenciador em `endereco` (com a porta, ou a padrão). Com
/// `chave`, só aceita o gerenciador com aquele certificado.
pub async fn conectar(endereco: &str, cert: &LocalCert, chave: Option<AccessId>) -> Result<Conversa, String> {
    let endereco = super::proto::normalizar_endereco(endereco).ok_or("informe o endereço do gerenciador")?;
    let alvo = endereco.clone();
    let addr = tokio::task::spawn_blocking(move || crate::addr::resolve(&alvo)).await.map_err(|e| e.to_string())??;
    let esperada = chave.clone();
    let check: ServerCheck = Arc::new(move |der| esperada.as_ref().is_none_or(|k| &AccessId::of_cert(der) == k));
    let conn = tokio::time::timeout(ESPERA, crate::net::connect(addr, cert, check, TransportMode::Auto))
        .await
        .map_err(|_| format!("o gerenciador em {endereco} não respondeu"))?
        .map_err(|e| match chave {
            Some(_) => format!("não deu para falar com o gerenciador em {endereco}: {e} (ou ele não é mais o mesmo)"),
            None => format!("não deu para falar com o gerenciador em {endereco}: {e}"),
        })?;
    let (w, r) = conn.open_bi().await.map_err(|e| e.to_string())?;
    let chave = AccessId::of_cert(&conn.peer_cert());
    Ok(Conversa { conn, w, r, chave })
}

async fn ler<R: AsyncRead + Unpin>(r: &mut R) -> Result<DoGerenciador, String> {
    match tokio::time::timeout(ESPERA, read_known::<_, DoGerenciador>(r)).await {
        Ok(Ok(DoGerenciador::Recusado(m))) => Err(m),
        Ok(Ok(m)) => Ok(m),
        Ok(Err(e)) if e.is_eof() => Err("o gerenciador fechou a conexão".into()),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("o gerenciador não respondeu".into()),
    }
}

async fn mandar<W: AsyncWrite + Unpin, T: serde::Serialize>(w: &mut W, msg: &T) -> Result<(), String> {
    write_msg(w, msg).await.map_err(|e| e.to_string())
}

fn inesperada(m: &DoGerenciador) -> String {
    format!("o gerenciador respondeu fora de ordem ({m:?})")
}

/// Entra no gerenciador provando a senha: devolve quem ele é e a política
/// inicial. A senha nunca vai pela rede: os dois lados derivam o segredo
/// (Argon2id, com o sal dele) e provam por SPAKE2.
pub async fn entrar(endereco: &str, senha: &str, cert: &LocalCert, maquina: InfoMaquina, usuarios: Vec<UserInfo>) -> Result<(Gerenciador, Politica), String> {
    let Conversa { conn, mut w, mut r, chave } = conectar(endereco, cert, None).await?;
    mandar(&mut w, &Ola::Entrar { versao: VERSAO, maquina, usuarios }).await?;
    let (nome, sal, custo) = match ler(&mut r).await? {
        DoGerenciador::Desafio { nome, sal, custo } => (nome, sal, custo),
        m => return Err(inesperada(&m)),
    };
    if !custo.aceitavel() {
        return Err("o gerenciador pediu uma derivação de senha fora do normal".into());
    }
    let senha = senha.to_string();
    let segredo = tokio::task::spawn_blocking(move || gerencia::derivar(&senha, &sal, custo)).await.map_err(|e| e.to_string())??;
    let (pake, minha) = Pake::start_secret(&segredo, Role::Viewer);
    mandar(&mut w, &ParaGerenciador::Spake(minha)).await?;
    let dele = match ler(&mut r).await? {
        DoGerenciador::Spake(m) => m,
        m => return Err(inesperada(&m)),
    };
    let confirmado = pake.finish(&dele, &conn.channel_binding()).map_err(|e| e.to_string())?;
    mandar(&mut w, &ParaGerenciador::Prova(confirmado.my_proof())).await?;
    match ler(&mut r).await? {
        DoGerenciador::Prova(p) if confirmado.verify_peer(&p) => {}
        DoGerenciador::Prova(_) => return Err("o gerenciador não provou a senha".into()),
        m => return Err(inesperada(&m)),
    }
    let (nome, politica) = match ler(&mut r).await? {
        DoGerenciador::BemVindo { nome: n, politica } => (if n.is_empty() { nome } else { n }, politica),
        m => return Err(inesperada(&m)),
    };
    let endereco = super::proto::normalizar_endereco(endereco).unwrap_or_default();
    Ok((Gerenciador { nome, endereco, chave }, politica))
}

/// Avisa o gerenciador que esta máquina saiu (pela senha, aqui).
pub async fn avisar_saida(g: &Gerenciador, cert: &LocalCert) -> Result<(), String> {
    let Conversa { mut w, mut r, .. } = conectar(&g.endereco, cert, Some(g.chave.clone())).await?;
    mandar(&mut w, &Ola::Saiu { versao: VERSAO }).await?;
    match ler(&mut r).await? {
        DoGerenciador::Ok => Ok(()),
        m => Err(inesperada(&m)),
    }
}

/// As máquinas que este viewer acessa, pelo gerenciador; devolve também a
/// chave dele (para guardar na primeira vez).
pub async fn contatos(endereco: &str, cert: &LocalCert, chave: Option<AccessId>) -> Result<(AccessId, Vec<Contato>), String> {
    let Conversa { mut w, mut r, chave, .. } = conectar(endereco, cert, chave).await?;
    mandar(&mut w, &Ola::Viewer { versao: VERSAO }).await?;
    mandar(&mut w, &ParaGerenciador::Contatos).await?;
    match ler(&mut r).await? {
        DoGerenciador::Contatos(c) => Ok((chave, c)),
        m => Err(inesperada(&m)),
    }
}

/// Os pedidos de um gerente, em ordem, numa conversa só; para no primeiro erro
/// de rede (um `RespostaGerente::Erro` volta como resposta).
pub async fn pedir(endereco: &str, cert: &LocalCert, chave: Option<AccessId>, pedidos: Vec<PedidoGerente>) -> Result<(AccessId, Vec<RespostaGerente>), String> {
    let Conversa { mut w, mut r, chave, .. } = conectar(endereco, cert, chave).await?;
    mandar(&mut w, &Ola::Gerente { versao: VERSAO }).await?;
    match ler(&mut r).await? {
        DoGerenciador::Ok => {}
        m => return Err(inesperada(&m)),
    }
    let mut respostas = Vec::new();
    for p in pedidos {
        mandar(&mut w, &ParaGerenciador::Pedido(p)).await?;
        loop {
            match ler(&mut r).await? {
                DoGerenciador::Resposta(res) => {
                    respostas.push(res);
                    break;
                }
                DoGerenciador::Ping => {}
                m => return Err(inesperada(&m)),
            }
        }
    }
    Ok((chave, respostas))
}

/// Roda `fut` num runtime só dele (para a tela, numa thread de fundo).
pub fn bloqueante<T>(fut: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?.block_on(fut)
}
