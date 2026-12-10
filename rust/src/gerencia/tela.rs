//! O gerenciamento na tela, sem a tela: os textos e as listas (puros) e as
//! idas ao serviço e ao gerenciador (que bloqueiam: chame fora da thread da
//! tela). Os forms (`principal`, `gerenciar`, `pessoa`, `regra`,
//! `maquina_ger`) só leem e escrevem os componentes.

use crate::auth::gerencia::{self, Horario, DIA_INTEIRO, TODOS_OS_DIAS};
use crate::auth::identity::AccessId;
use crate::generated::ListViewItem;
use crate::proto::msg::{AdminRequest, AdminResponse, GerenciaInfo, HostConfig, Senha};
use crate::proto::perms::Level;

use super::base::nivel_texto;
use super::proto::{Contato, EstadoGerente, EstadoMaquina, LinhaLog, Onde, PedidoGerente, PedidoLocal, Pessoa, Quem, Regra, RespostaGerente, RespostaLocal};

/// Os níveis, na ordem das listas.
pub const NIVEIS: [Level; 3] = [Level::View, Level::FullControl, Level::Master];

/// `há 3 min`, `há 2 h`, ou a data. Pura (dado `data`).
pub fn quando(unix: u64, agora: u64, data: impl Fn(u64) -> String) -> String {
    if unix == 0 {
        return "nunca".into();
    }
    let passou = agora.saturating_sub(unix);
    match passou {
        0..=59 => "agora há pouco".into(),
        60..=3599 => format!("há {} min", passou / 60),
        3600..=86_399 => format!("há {} h", passou / 3600),
        _ => data(unix),
    }
}

/// Data e hora curtas, no relógio daqui.
pub fn data_hora(unix: u64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(unix as i64, 0).single() {
        Some(t) => t.format("%d/%m/%Y %H:%M").to_string(),
        None => unix.to_string(),
    }
}

// --- A seção "Gerenciamento" da aba "Esta máquina" ---

/// O que a seção mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct Secao {
    pub texto: String,
    pub botao: &'static str,
    pub pode: bool,
    pub gerenciada: bool,
    pub aqui_texto: String,
    pub aqui_botao: &'static str,
    pub tem_aqui: bool,
}

/// O estado do gerenciamento desta máquina, em texto. Pura (dado `agora`).
pub fn secao(estado: &Result<(Option<GerenciaInfo>, Option<String>), String>, agora: u64) -> Secao {
    match estado {
        Err(e) => Secao {
            texto: format!("Gerenciamento indisponível: {e}"),
            botao: "Entrar num gerenciador…",
            pode: false,
            gerenciada: false,
            aqui_texto: String::new(),
            aqui_botao: "Criar um gerenciador aqui…",
            tem_aqui: false,
        },
        Ok((g, aqui)) => {
            let (texto, botao) = match g {
                Some(g) => (
                    format!(
                        "Gerenciada por {} ({}) desde {}. Política nº {}; último contato {}. Só o gerenciador muda a configuração; para sair, use a senha dele.",
                        g.nome,
                        g.endereco,
                        gerencia::data_curta(g.desde),
                        g.politica,
                        quando(g.ultimo_contato, agora, data_hora)
                    ),
                    "Sair do gerenciamento…",
                ),
                None => ("Esta máquina não é gerenciada. Para entregá-la a um gerenciador da rede, use a senha dele.".into(), "Entrar num gerenciador…"),
            };
            let (aqui_texto, aqui_botao) = match aqui {
                Some(n) => (format!("O gerenciador {n} roda nesta máquina (porta {}).", super::proto::PORTA), "Desligar o gerenciador…"),
                None => ("Nenhum gerenciador roda aqui.".into(), "Criar um gerenciador aqui…"),
            };
            Secao { texto, botao, pode: true, gerenciada: g.is_some(), aqui_texto, aqui_botao, tem_aqui: aqui.is_some() }
        }
    }
}

/// Lê o gerenciamento desta máquina pelo serviço. Bloqueia.
pub fn ler_secao() -> Result<(Option<GerenciaInfo>, Option<String>), String> {
    match crate::configclient::gerencia(PedidoLocal::Estado).map_err(|e| e.to_string())? {
        RespostaLocal::Estado { gerencia, gerenciador_aqui } => Ok((gerencia, gerenciador_aqui)),
        RespostaLocal::Erro(e) => Err(e),
        RespostaLocal::Ok => Err("resposta inesperada do serviço".into()),
    }
}

// --- O diálogo da senha do gerenciador ---

/// O que o diálogo `frmGerenciar` faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Modo {
    #[default]
    Entrar,
    Sair,
    Criar,
    Apagar,
    TrocarSenha,
}

impl Modo {
    pub fn titulo(self) -> &'static str {
        match self {
            Modo::Entrar => "Entrar num gerenciador",
            Modo::Sair => "Sair do gerenciamento",
            Modo::Criar => "Criar um gerenciador nesta máquina",
            Modo::Apagar => "Desligar o gerenciador desta máquina",
            Modo::TrocarSenha => "Trocar a senha do gerenciador",
        }
    }

    pub fn instrucao(self) -> &'static str {
        match self {
            Modo::Entrar => "Esta máquina passa a seguir as regras do gerenciador: quem acessa, com que nível e em que horário. A senha é a do gerenciador (quem o criou sabe).",
            Modo::Sair => "A máquina volta ao modo de sempre, sem nenhum usuário cadastrado: cadastre de novo quem vai acessar. A senha é a do gerenciador.",
            Modo::Criar => "Um gerenciador na rede decide quem acessa quais máquinas, e quando. Este viewer vira o primeiro gerente. Guarde a senha: é ela que põe e tira as máquinas.",
            Modo::Apagar => "O gerenciador para e a base dele é apagada. As máquinas que ele gerencia ficam com as últimas regras até alguém tirá-las com a senha.",
            Modo::TrocarSenha => "A senha nova vale para pôr e tirar máquinas; as máquinas gerenciadas recebem a nova pelo elo.",
        }
    }

    pub fn botao(self) -> &'static str {
        match self {
            Modo::Entrar => "Entrar",
            Modo::Sair => "Sair",
            Modo::Criar => "Criar",
            Modo::Apagar => "Desligar",
            Modo::TrocarSenha => "Trocar",
        }
    }

    pub fn pede_endereco(self) -> bool {
        self == Modo::Entrar
    }

    pub fn pede_nome(self) -> bool {
        self == Modo::Criar
    }

    /// Senha nova: pede de novo para confirmar.
    pub fn pede_confirmacao(self) -> bool {
        matches!(self, Modo::Criar | Modo::TrocarSenha)
    }
}

/// O que foi digitado no diálogo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Campos {
    pub endereco: String,
    pub nome: String,
    pub senha: String,
    pub confirmacao: String,
}

/// Confere o que foi digitado. Pura.
pub fn validar(modo: Modo, c: &Campos) -> Result<(), String> {
    if modo.pede_endereco() && super::proto::normalizar_endereco(&c.endereco).is_none() {
        return Err("Informe o endereço do gerenciador.".into());
    }
    if modo.pede_nome() && c.nome.trim().is_empty() {
        return Err("Dê um nome ao gerenciador.".into());
    }
    if c.senha.is_empty() {
        return Err("Digite a senha.".into());
    }
    if modo.pede_confirmacao() {
        gerencia::senha_nova_valida(&c.senha, &c.confirmacao).map_err(|e| crate::senha::frase(&e))?;
    }
    Ok(())
}

/// Faz o que o diálogo pede; `Ok` com a mensagem de sucesso. Bloqueia.
pub fn executar(modo: Modo, c: Campos) -> Result<String, String> {
    let local = |p: PedidoLocal| match crate::configclient::gerencia(p).map_err(|e| e.to_string())? {
        RespostaLocal::Erro(e) => Err(e),
        _ => Ok(()),
    };
    let senha = Senha(c.senha);
    match modo {
        Modo::Entrar => {
            local(PedidoLocal::Entrar { endereco: c.endereco.trim().to_string(), senha })?;
            Ok("Esta máquina agora é gerenciada.".into())
        }
        Modo::Sair => match crate::configclient::admin(AdminRequest::SairDoGerenciamento { senha }).map_err(|e| e.to_string())? {
            AdminResponse::Err(e) => Err(e),
            _ => Ok("Esta máquina saiu do gerenciamento. Cadastre de novo quem vai acessá-la.".into()),
        },
        Modo::Criar => {
            let gerente = AccessId::of_cert(&crate::identity::viewer_cert()?.cert_der);
            local(PedidoLocal::CriarGerenciador { nome: c.nome.trim().to_string(), senha, gerente })?;
            // O console daqui fala com o gerenciador daqui, se ainda não fala com outro.
            if super::confianca::carregar().endereco.is_empty() {
                super::confianca::gravar(&super::confianca::Conhecido { endereco: "127.0.0.1".into(), chave: None });
            }
            Ok(format!("O gerenciador {} foi criado e sobe em alguns segundos na porta {}. Nas outras máquinas, use \"Entrar num gerenciador\" com o endereço desta.", c.nome.trim(), super::proto::PORTA))
        }
        Modo::Apagar => {
            local(PedidoLocal::ApagarGerenciador { senha })?;
            Ok("O gerenciador foi desligado.".into())
        }
        Modo::TrocarSenha => {
            pedir_um(PedidoGerente::TrocarSenha(senha))?;
            Ok("A senha do gerenciador foi trocada.".into())
        }
    }
}

// --- Falar com o gerenciador (contatos e console) ---

/// Os pedidos de gerente ao gerenciador conhecido. Bloqueia.
pub fn pedir(pedidos: Vec<PedidoGerente>) -> Result<Vec<RespostaGerente>, String> {
    let conhecido = super::confianca::carregar();
    if conhecido.endereco.trim().is_empty() {
        return Err("informe o endereço do gerenciador na aba Contatos".into());
    }
    let cert = crate::identity::viewer_cert()?;
    let chave = conhecido.chave_para(&conhecido.endereco);
    let (vista, respostas) = super::cliente::bloqueante(super::cliente::pedir(&conhecido.endereco, &cert, chave, pedidos))?;
    super::confianca::gravar(&conhecido.depois_de_falar(&conhecido.endereco, vista));
    Ok(respostas)
}

/// Um pedido; a recusa do gerenciador vira `Err`. Bloqueia.
pub fn pedir_um(p: PedidoGerente) -> Result<RespostaGerente, String> {
    match pedir(vec![p])?.into_iter().next() {
        Some(RespostaGerente::Erro(e)) => Err(e),
        Some(r) => Ok(r),
        None => Err("o gerenciador não respondeu".into()),
    }
}

/// O estado e o log (desde `desde`) para o console. Bloqueia.
pub fn ler_console(desde: u64) -> Result<(EstadoGerente, Vec<LinhaLog>), String> {
    let mut r = pedir(vec![PedidoGerente::Estado, PedidoGerente::Log { desde }])?.into_iter();
    match (r.next(), r.next()) {
        (Some(RespostaGerente::Estado(e)), Some(RespostaGerente::Log(l))) => Ok((e, l)),
        (Some(RespostaGerente::Erro(e)), _) | (_, Some(RespostaGerente::Erro(e))) => Err(e),
        _ => Err("resposta inesperada do gerenciador".into()),
    }
}

/// Os contatos deste viewer no gerenciador em `endereco` (guarda o endereço e
/// a chave). Bloqueia.
pub fn ler_contatos(endereco: &str) -> Result<Vec<Contato>, String> {
    let endereco = endereco.trim();
    if super::proto::normalizar_endereco(endereco).is_none() {
        return Err("informe o endereço do gerenciador".into());
    }
    let conhecido = super::confianca::carregar();
    let cert = crate::identity::viewer_cert()?;
    let (vista, contatos) = super::cliente::bloqueante(super::cliente::contatos(endereco, &cert, conhecido.chave_para(endereco)))?;
    super::confianca::gravar(&conhecido.depois_de_falar(endereco, vista));
    Ok(contatos)
}

/// O endereço para conectar a um contato: o primeiro que a máquina informou,
/// senão o nome. Pura.
pub fn endereco_do_contato(c: &Contato) -> String {
    c.enderecos.first().cloned().unwrap_or_else(|| format!("{}:{}", c.nome, c.porta))
}

/// Os contatos como itens da lista. Pura.
pub fn itens_contatos(contatos: &[Contato]) -> Vec<ListViewItem> {
    contatos
        .iter()
        .map(|c| {
            let estado = if c.online { "" } else { " — desligada" };
            let fora = if c.agora { "" } else { " (fora do horário agora)" };
            ListViewItem { title: format!("{}{estado}", c.nome), detail: format!("{} · {}{fora} · {}", nivel_texto(c.nivel), c.quando, endereco_do_contato(c)) }
        })
        .collect()
}

// --- O console do gerente ---

pub fn itens_maquinas(e: &EstadoGerente, agora: u64) -> Vec<ListViewItem> {
    e.maquinas
        .iter()
        .map(|m| {
            let estado = match m.estado {
                EstadoMaquina::Saiu { quando: q } => format!(" — saiu ({})", data_hora(q)),
                EstadoMaquina::Ativa if e.online.contains(&m.id) => " — conectada".into(),
                EstadoMaquina::Ativa => " — desconectada".into(),
            };
            let etiquetas = if m.etiquetas.is_empty() { "sem etiqueta".into() } else { m.etiquetas.join(", ") };
            ListViewItem { title: format!("{}{estado}", m.nome), detail: format!("{etiquetas} · contato {} · {}", quando(m.ultimo_contato, agora, data_hora), m.id) }
        })
        .collect()
}

pub fn itens_pessoas(e: &EstadoGerente) -> Vec<ListViewItem> {
    e.pessoas
        .iter()
        .map(|p| {
            let ativa = if p.ativa { "" } else { " (desativada)" };
            let regras = e.regras.iter().filter(|r| r.quem == Quem::Pessoa(p.id)).count();
            let ids: Vec<String> = p.viewers.iter().map(|v| v.to_string()).collect();
            ListViewItem { title: format!("{}{ativa}", p.nome), detail: format!("{regras} regra(s) · {}", if ids.is_empty() { "sem ID".into() } else { ids.join(", ") }) }
        })
        .collect()
}

fn quem_texto(e: &EstadoGerente, q: &Quem) -> String {
    match q {
        Quem::Pessoa(id) => e.pessoas.iter().find(|p| p.id == *id).map_or_else(|| format!("pessoa {id}"), |p| p.nome.clone()),
        Quem::GrupoAd(g) => format!("grupo {g}"),
    }
}

fn onde_texto(e: &EstadoGerente, o: &Onde) -> String {
    match o {
        Onde::Todas => "todas as máquinas".into(),
        Onde::Maquina(id) => e.maquinas.iter().find(|m| &m.id == id).map_or_else(|| id.to_string(), |m| m.nome.clone()),
        Onde::Etiqueta(t) => format!("etiqueta {t}"),
    }
}

pub fn itens_regras(e: &EstadoGerente) -> Vec<ListViewItem> {
    e.regras
        .iter()
        .map(|r| {
            let confirmar = if r.confirmar && r.nivel != Level::Master { " · pede Permitir" } else { "" };
            ListViewItem {
                title: format!("{} → {}", quem_texto(e, &r.quem), onde_texto(e, &r.onde)),
                detail: format!("{} · {}{confirmar}", nivel_texto(r.nivel), r.quando.descrever(gerencia::data_curta)),
            }
        })
        .collect()
}

pub fn itens_gerentes(e: &EstadoGerente) -> Vec<ListViewItem> {
    e.gerentes
        .iter()
        .map(|g| {
            let nome = e.pessoas.iter().find(|p| p.viewers.contains(g)).map_or_else(|| "sem nome".to_string(), |p| p.nome.clone());
            ListViewItem { title: nome, detail: g.to_string() }
        })
        .collect()
}

/// O log, o mais novo em cima. Pura (dado `data`).
pub fn texto_log(linhas: &[LinhaLog], data: impl Fn(u64) -> String) -> String {
    linhas
        .iter()
        .rev()
        .map(|l| {
            let quem = if l.quem.is_empty() { String::new() } else { format!("{}: ", l.quem) };
            format!("{}  [{}]  {quem}{}", data(l.time), l.origem, l.texto)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// --- Os diálogos de pessoa, regra e máquina ---

/// Os IDs digitados, um por linha (ou separados por vírgula). Pura.
pub fn ler_viewers(texto: &str) -> Result<Vec<AccessId>, String> {
    let mut ids = Vec::new();
    for parte in texto.split(['\n', ',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        let id = AccessId::parse(parte).ok_or_else(|| format!("\"{parte}\" não é um ID do Reflex (XXXX-XXXX-XXXX-XXXX)"))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

pub fn montar_pessoa(id: u64, nome: &str, viewers: &str, ativa: bool) -> Result<Pessoa, String> {
    if nome.trim().is_empty() {
        return Err("Dê um nome à pessoa.".into());
    }
    Ok(Pessoa { id, nome: nome.trim().to_string(), viewers: ler_viewers(viewers)?, ativa })
}

/// As etiquetas digitadas, separadas por vírgula. Pura.
pub fn ler_etiquetas(texto: &str) -> Vec<String> {
    texto.split([',', ';']).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

/// A configuração da máquina com as opções do diálogo. Pura.
pub fn config_da_maquina(antes: &HostConfig, clipboard: bool, arquivos: bool, convite: bool) -> HostConfig {
    HostConfig { allow_clipboard: clipboard, allow_files: arquivos, allow_invites: convite, ..antes.clone() }
}

/// As opções de "quem" no diálogo da regra: as pessoas e, por último, o grupo.
pub fn opcoes_quem(e: &EstadoGerente) -> Vec<String> {
    e.pessoas.iter().map(|p| p.nome.clone()).chain(std::iter::once("Um grupo do domínio (escreva abaixo)".to_string())).collect()
}

/// As opções de "onde": todas, cada máquina e, por último, a etiqueta.
pub fn opcoes_onde(e: &EstadoGerente) -> Vec<String> {
    std::iter::once("Todas as máquinas".to_string())
        .chain(e.maquinas.iter().map(|m| m.nome.clone()))
        .chain(std::iter::once("As máquinas com a etiqueta (escreva abaixo)".to_string()))
        .collect()
}

/// O que o diálogo da regra mostra para uma regra (índices das listas, textos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CamposRegra {
    pub quem: i64,
    pub grupo: String,
    pub onde: i64,
    pub etiqueta: String,
    pub nivel: i64,
    pub confirmar: bool,
    pub dias: [bool; 7],
    pub inicio: String,
    pub fim: String,
    pub de: String,
    pub ate: String,
}

/// Os campos de uma regra existente (ou de uma nova, com `None`). Pura.
pub fn campos_da_regra(e: &EstadoGerente, r: Option<&Regra>) -> CamposRegra {
    let r = r.cloned().unwrap_or(Regra { id: 0, quem: Quem::GrupoAd(String::new()), onde: Onde::Todas, nivel: Level::FullControl, confirmar: false, quando: Horario::sempre() });
    let (quem, grupo) = match &r.quem {
        Quem::Pessoa(id) => (e.pessoas.iter().position(|p| p.id == *id).unwrap_or(0) as i64, String::new()),
        Quem::GrupoAd(g) if g.is_empty() && !e.pessoas.is_empty() => (0, String::new()),
        Quem::GrupoAd(g) => (e.pessoas.len() as i64, g.clone()),
    };
    let (onde, etiqueta) = match &r.onde {
        Onde::Todas => (0, String::new()),
        Onde::Maquina(id) => (e.maquinas.iter().position(|m| &m.id == id).map_or(0, |i| i as i64 + 1), String::new()),
        Onde::Etiqueta(t) => (e.maquinas.len() as i64 + 1, t.clone()),
    };
    let q = r.quando;
    let dias = std::array::from_fn(|i| q.dias & (1 << i) != 0);
    let data = |u: u64| if u == 0 { String::new() } else { gerencia::data_curta(u) };
    CamposRegra {
        quem,
        grupo,
        onde,
        etiqueta,
        nivel: NIVEIS.iter().position(|n| *n == r.nivel).unwrap_or(1) as i64,
        confirmar: r.confirmar,
        dias,
        inicio: gerencia::hora(q.inicio),
        fim: gerencia::hora(q.fim),
        de: data(q.de),
        ate: data(q.ate),
    }
}

/// A regra com os campos do diálogo (`id`: 0 = nova). `ler_data` lê
/// `dd/mm/aaaa`; o "até" vale o dia inteiro. Pura (dado `ler_data`).
pub fn montar_regra(e: &EstadoGerente, id: u64, c: &CamposRegra, ler_data: impl Fn(&str) -> Option<u64>) -> Result<Regra, String> {
    let quem = match e.pessoas.get(usize::try_from(c.quem).map_err(|_| "Escolha quem.")?) {
        Some(p) => Quem::Pessoa(p.id),
        None if c.grupo.trim().is_empty() => return Err("Escreva o grupo do domínio (ex.: EMPRESA\\Suporte).".into()),
        None => Quem::GrupoAd(c.grupo.trim().to_string()),
    };
    let i = usize::try_from(c.onde).map_err(|_| "Escolha onde.")?;
    let onde = if i == 0 {
        Onde::Todas
    } else if let Some(m) = e.maquinas.get(i - 1) {
        Onde::Maquina(m.id.clone())
    } else if c.etiqueta.trim().is_empty() {
        return Err("Escreva a etiqueta das máquinas.".into());
    } else {
        Onde::Etiqueta(c.etiqueta.trim().to_string())
    };
    let nivel = *NIVEIS.get(usize::try_from(c.nivel).unwrap_or(1)).unwrap_or(&Level::FullControl);
    let inicio = gerencia::ler_hora(&c.inicio).ok_or("A hora de início deve ser como 08:00.")?;
    let fim = if c.fim.trim().is_empty() { DIA_INTEIRO } else { gerencia::ler_hora(&c.fim).ok_or("A hora do fim deve ser como 18:00 (24:00 = fim do dia).")? };
    let fim = if fim == 0 { DIA_INTEIRO } else { fim };
    let data = |t: &str, nome: &str| -> Result<u64, String> {
        if t.trim().is_empty() {
            return Ok(0);
        }
        ler_data(t).ok_or_else(|| format!("A data {nome} deve ser como 31/12/2026."))
    };
    let de = data(&c.de, "inicial")?;
    let ate = data(&c.ate, "final")?;
    // "Até 31/12" inclui o dia 31.
    let ate = if ate > 0 { ate + 24 * 3600 } else { 0 };
    let dias = c.dias.iter().enumerate().fold(0u8, |acc, (i, d)| if *d { acc | (1 << i) } else { acc }) & TODOS_OS_DIAS;
    let quando = Horario { dias, inicio, fim, de, ate };
    quando.validar().map_err(|e| crate::senha::frase(&e))?;
    Ok(Regra { id, quem, onde, nivel, confirmar: c.confirmar, quando })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gerencia::proto::Maquina;

    fn id(n: u8) -> AccessId {
        AccessId::of_cert(&[n])
    }

    fn estado() -> EstadoGerente {
        let maquina = |n: u8, nome: &str| Maquina {
            id: id(n),
            nome: nome.into(),
            enderecos: vec![],
            porta: 47800,
            etiquetas: vec!["Loja".into()],
            config: HostConfig::default(),
            desde: 0,
            ultimo_contato: 900,
            estado: EstadoMaquina::Ativa,
        };
        EstadoGerente {
            nome: "Central".into(),
            maquinas: vec![maquina(1, "caixa"), maquina(2, "servidor")],
            online: vec![id(1)],
            pessoas: vec![Pessoa { id: 7, nome: "Ana".into(), viewers: vec![id(10)], ativa: true }],
            regras: vec![],
            gerentes: vec![id(10)],
        }
    }

    #[test]
    fn times_read_naturally() {
        let d = |_| "data".to_string();
        assert_eq!(quando(0, 100, d), "nunca");
        assert_eq!(quando(100, 130, d), "agora há pouco");
        assert_eq!(quando(100, 100 + 600, d), "há 10 min");
        assert_eq!(quando(100, 100 + 7200, d), "há 2 h");
        assert_eq!(quando(100, 100 + 200_000, d), "data");
    }

    #[test]
    fn the_section_says_who_manages_and_what_to_do() {
        let s = secao(&Ok((None, None)), 0);
        assert!(!s.gerenciada && s.botao.starts_with("Entrar") && s.aqui_botao.starts_with("Criar"));
        let g = GerenciaInfo { nome: "Central".into(), endereco: "10.0.0.1:47900".into(), desde: 0, ultimo_contato: 0, politica: 4 };
        let s = secao(&Ok((Some(g), Some("Central".into()))), 0);
        assert!(s.gerenciada && s.texto.contains("Central") && s.texto.contains("nº 4") && s.botao.starts_with("Sair"));
        assert!(s.tem_aqui && s.aqui_botao.starts_with("Desligar"));
        assert!(!secao(&Err("x".into()), 0).pode);
    }

    #[test]
    fn the_dialog_checks_each_mode() {
        let c = |e: &str, n: &str, s: &str, k: &str| Campos { endereco: e.into(), nome: n.into(), senha: s.into(), confirmacao: k.into() };
        assert!(validar(Modo::Entrar, &c("", "", "x", "")).is_err());
        assert!(validar(Modo::Entrar, &c("central", "", "x", "")).is_ok());
        assert!(validar(Modo::Sair, &c("", "", "", "")).is_err());
        assert!(validar(Modo::Criar, &c("", "Central", "curta", "curta")).unwrap_err().contains("12"));
        assert!(validar(Modo::Criar, &c("", "Central", "uma senha longa", "outra senha longa")).is_err());
        assert!(validar(Modo::Criar, &c("", "Central", "uma senha longa", "uma senha longa")).is_ok());
        assert!(validar(Modo::Criar, &c("", " ", "uma senha longa", "uma senha longa")).is_err());
    }

    #[test]
    fn ids_are_read_one_per_line_or_by_comma() {
        let a = id(1).to_string();
        let b = id(2).to_string();
        assert_eq!(ler_viewers(&format!("{a}\n\n {b} , {a}")).unwrap(), vec![id(1), id(2)]);
        assert!(ler_viewers("isso não").unwrap_err().contains("não é um ID"));
        assert!(montar_pessoa(0, " ", "", true).is_err());
        assert_eq!(ler_etiquetas(" Loja, ,Financeiro;"), vec!["Loja", "Financeiro"]);
    }

    #[test]
    fn a_rule_goes_to_the_dialog_and_back() {
        let e = estado();
        let r = Regra {
            id: 3,
            quem: Quem::Pessoa(7),
            onde: Onde::Maquina(id(2)),
            nivel: Level::View,
            confirmar: true,
            quando: Horario { dias: 0b11111, inicio: 480, fim: 1080, de: 0, ate: 0 },
        };
        let c = campos_da_regra(&e, Some(&r));
        assert_eq!((c.quem, c.onde, c.nivel, c.inicio.as_str(), c.fim.as_str()), (0, 2, 0, "08:00", "18:00"));
        assert_eq!(montar_regra(&e, 3, &c, |_| None).unwrap(), r);
        // Um grupo, numa etiqueta, com data final (o dia inteiro).
        let c = CamposRegra { quem: 1, grupo: "EMPRESA\\TI".into(), onde: 3, etiqueta: "Loja".into(), de: String::new(), ate: "31/12/2026".into(), ..c };
        let r = montar_regra(&e, 0, &c, |_| Some(1000)).unwrap();
        assert_eq!((r.quem, r.onde, r.quando.ate), (Quem::GrupoAd("EMPRESA\\TI".into()), Onde::Etiqueta("Loja".into()), 1000 + 86_400));
        assert!(montar_regra(&e, 0, &CamposRegra { grupo: " ".into(), ..c.clone() }, |_| None).is_err());
        assert!(montar_regra(&e, 0, &CamposRegra { inicio: "25:00".into(), ..c.clone() }, |_| Some(1)).is_err());
        assert!(montar_regra(&e, 0, &CamposRegra { dias: [false; 7], ..c }, |_| Some(1)).is_err());
    }

    #[test]
    fn a_new_rule_starts_always_with_full_control() {
        let c = campos_da_regra(&estado(), None);
        assert_eq!((c.quem, c.onde, c.nivel, c.dias, c.inicio.as_str(), c.fim.as_str()), (0, 0, 1, [true; 7], "00:00", "24:00"));
    }

    #[test]
    fn lists_show_state_and_details() {
        let mut e = estado();
        e.regras.push(Regra { id: 1, quem: Quem::Pessoa(7), onde: Onde::Etiqueta("Loja".into()), nivel: Level::FullControl, confirmar: true, quando: Horario::sempre() });
        let m = itens_maquinas(&e, 1000);
        assert!(m[0].title.ends_with("conectada") && m[1].title.ends_with("desconectada"));
        assert!(itens_pessoas(&e)[0].detail.starts_with("1 regra"));
        let r = itens_regras(&e);
        assert_eq!(r[0].title, "Ana → etiqueta Loja");
        assert_eq!(r[0].detail, "Controle total · sempre · pede Permitir");
        assert_eq!(itens_gerentes(&e)[0].title, "Ana");
        let log = vec![LinhaLog { time: 1, origem: "caixa".into(), quem: "Ana".into(), texto: "conectou".into() }, LinhaLog { time: 2, origem: "gerenciador".into(), quem: String::new(), texto: "x".into() }];
        assert_eq!(texto_log(&log, |t| t.to_string()), "2  [gerenciador]  x\n1  [caixa]  Ana: conectou");
    }

    #[test]
    fn contacts_show_level_hours_and_address() {
        let c = Contato { nome: "caixa".into(), enderecos: vec!["10.0.0.5:47800".into()], porta: 47800, impressao: String::new(), online: false, nivel: Level::View, quando: "sempre".into(), agora: false };
        let i = &itens_contatos(std::slice::from_ref(&c))[0];
        assert_eq!(i.title, "caixa — desligada");
        assert_eq!(i.detail, "Visualização · sempre (fora do horário agora) · 10.0.0.5:47800");
        assert_eq!(endereco_do_contato(&Contato { enderecos: vec![], ..c }), "caixa:47800");
    }
}
