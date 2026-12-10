//! As mensagens com o gerenciador (docs/gerenciamento.md). Mesma pilha do
//! host (QUIC/TCP + TLS mútuo e o enquadramento do `proto::frame`), noutra
//! porta: cada lado se identifica pelo certificado (o `AccessId`).
//!
//! Quem conecta manda um [`Ola`] dizendo o que é; depois as mensagens vão em
//! [`ParaGerenciador`] e voltam em [`DoGerenciador`].

use serde::{Deserialize, Serialize};

use crate::auth::gerencia::{Custo, Horario, Politica};
use crate::auth::identity::AccessId;
use crate::proto::msg::{HostConfig, LogEntry, Senha, UserInfo};
use crate::proto::perms::Level;

/// A porta do gerenciador.
pub const PORTA: u16 = 47900;
/// A versão destas mensagens (as duas pontas têm de ter a mesma).
pub const VERSAO: u16 = 1;

/// O que uma máquina conta de si.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InfoMaquina {
    pub nome: String,
    pub porta: u16,
    pub enderecos: Vec<String>,
}

/// A primeira mensagem de quem conecta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Ola {
    /// Uma máquina pedindo para entrar; prova a senha em seguida (SPAKE2).
    /// `usuarios`: os cadastrados nela, que o gerenciador mantém.
    Entrar { versao: u16, maquina: InfoMaquina, usuarios: Vec<UserInfo> },
    /// Uma máquina gerenciada: o elo que fica aberto. `politica`: o número da
    /// que ela tem.
    Host { versao: u16, maquina: InfoMaquina, politica: u64 },
    /// Uma máquina avisando que saiu (por quem está nela, com a senha).
    Saiu { versao: u16 },
    /// Um viewer pedindo os contatos.
    Viewer { versao: u16 },
    /// Um gerente.
    Gerente { versao: u16 },
}

/// Máquina ou viewer → gerenciador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ParaGerenciador {
    /// SPAKE2 da entrada.
    Spake(Vec<u8>),
    Prova([u8; 32]),
    /// O log da máquina desde a última vez.
    Log(Vec<LogEntry>),
    Contatos,
    Pedido(PedidoGerente),
    Pong,
}

/// Gerenciador → máquina ou viewer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DoGerenciador {
    /// Para a entrada: o nome do gerenciador, o sal e o custo da derivação.
    Desafio { nome: String, sal: Vec<u8>, custo: Custo },
    Spake(Vec<u8>),
    Prova([u8; 32]),
    /// Entrou: o nome do gerenciador e a política inicial.
    BemVindo { nome: String, politica: Politica },
    Politica(Politica),
    /// O gerente tirou a máquina.
    Removida,
    Recusado(String),
    Contatos(Vec<Contato>),
    Resposta(RespostaGerente),
    Ok,
    Ping,
}

/// Uma máquina na lista de contatos de um viewer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contato {
    pub nome: String,
    pub enderecos: Vec<String>,
    pub porta: u16,
    /// O ID da máquina (a impressão digital do certificado dela).
    pub impressao: String,
    pub online: bool,
    pub nivel: Level,
    /// Quando vale, em texto ("sempre", "seg–sex, 08:00–18:00").
    pub quando: String,
    /// Vale agora (pelo relógio do gerenciador; quem decide é a máquina).
    pub agora: bool,
}

/// Uma pessoa: um nome e os viewers dela (cada instalação tem um ID).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pessoa {
    /// 0 = nova.
    pub id: u64,
    pub nome: String,
    pub viewers: Vec<AccessId>,
    pub ativa: bool,
}

/// Quem uma regra libera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quem {
    Pessoa(u64),
    /// Um grupo (ou usuário) do domínio: `EMPRESA\Suporte`.
    GrupoAd(String),
}

/// Onde uma regra vale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Onde {
    Todas,
    Maquina(AccessId),
    /// As máquinas com esta etiqueta ("Financeiro").
    Etiqueta(String),
}

/// Quem acessa onde, com que nível, e quando.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regra {
    /// 0 = nova.
    pub id: u64,
    pub quem: Quem,
    pub onde: Onde,
    pub nivel: Level,
    pub confirmar: bool,
    pub quando: Horario,
}

/// Em que pé está uma máquina.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstadoMaquina {
    Ativa,
    /// Saiu por quem estava nela (com a senha).
    Saiu { quando: u64 },
}

/// Uma máquina do gerenciador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Maquina {
    pub id: AccessId,
    pub nome: String,
    pub enderecos: Vec<String>,
    pub porta: u16,
    pub etiquetas: Vec<String>,
    pub config: HostConfig,
    pub desde: u64,
    pub ultimo_contato: u64,
    pub estado: EstadoMaquina,
}

/// Uma linha do log central.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinhaLog {
    pub time: u64,
    /// A máquina (pelo nome) ou "gerenciador".
    pub origem: String,
    pub quem: String,
    pub texto: String,
}

/// O que o gerente vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstadoGerente {
    pub nome: String,
    pub maquinas: Vec<Maquina>,
    /// Os IDs das máquinas conectadas agora.
    pub online: Vec<AccessId>,
    pub pessoas: Vec<Pessoa>,
    pub regras: Vec<Regra>,
    pub gerentes: Vec<AccessId>,
}

/// O que um gerente pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PedidoGerente {
    Estado,
    SalvarPessoa(Pessoa),
    RemoverPessoa(u64),
    SalvarRegra(Regra),
    RemoverRegra(u64),
    SalvarMaquina { id: AccessId, etiquetas: Vec<String>, config: HostConfig },
    RemoverMaquina(AccessId),
    TrocarSenha(Senha),
    AdicionarGerente(AccessId),
    RemoverGerente(AccessId),
    Log { desde: u64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RespostaGerente {
    Ok,
    Estado(EstadoGerente),
    Log(Vec<LinhaLog>),
    Erro(String),
}

/// O que a tela pede ao serviço desta máquina (pelo pipe de configuração).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PedidoLocal {
    /// Põe esta máquina no gerenciador de `endereco`, provando a senha dele.
    Entrar { endereco: String, senha: Senha },
    /// Cria o gerenciador nesta máquina; `gerente`: o viewer de quem cria.
    CriarGerenciador { nome: String, senha: Senha, gerente: AccessId },
    /// O que há de gerenciamento aqui.
    Estado,
    /// Desliga o gerenciador que roda aqui (com a senha dele). As máquinas
    /// gerenciadas por ele continuam com a última política até alguém tirá-las
    /// pela senha.
    ApagarGerenciador { senha: Senha },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RespostaLocal {
    Ok,
    Estado {
        /// O gerenciador desta máquina, se ela é gerenciada.
        gerencia: Option<crate::proto::msg::GerenciaInfo>,
        /// O nome do gerenciador que roda aqui, se roda.
        gerenciador_aqui: Option<String>,
    },
    Erro(String),
}

/// O endereço de um gerenciador como digitado: põe a porta [`PORTA`] quando
/// falta. `None` se vazio. Pura.
pub fn normalizar_endereco(texto: &str) -> Option<String> {
    let t = texto.trim();
    if t.is_empty() {
        return None;
    }
    let com_porta = if let Some(resto) = t.strip_prefix('[') {
        resto.split_once(']').is_some_and(|(_, cauda)| cauda.starts_with(':'))
    } else {
        t.rsplit_once(':').is_some_and(|(h, p)| !h.is_empty() && !h.contains(':') && p.parse::<u16>().is_ok())
    };
    Some(if com_porta { t.to_string() } else if t.contains(':') && !t.starts_with('[') { format!("[{t}]:{PORTA}") } else { format!("{t}:{PORTA}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manager_address_gets_its_own_port() {
        assert_eq!(normalizar_endereco(" 10.0.0.1 "), Some("10.0.0.1:47900".into()));
        assert_eq!(normalizar_endereco("central:5000"), Some("central:5000".into()));
        assert_eq!(normalizar_endereco("[::1]"), Some("[::1]:47900".into()));
        assert_eq!(normalizar_endereco("[::1]:9"), Some("[::1]:9".into()));
        assert_eq!(normalizar_endereco("fe80::1"), Some("[fe80::1]:47900".into()));
        assert_eq!(normalizar_endereco(""), None);
    }

    #[test]
    fn messages_roundtrip() {
        let ola = Ola::Host { versao: VERSAO, maquina: InfoMaquina { nome: "pc".into(), porta: 47800, enderecos: vec!["10.0.0.2:47800".into()] }, politica: 7 };
        let bytes = crate::proto::frame::encode_body(&ola).unwrap();
        assert_eq!(crate::proto::frame::decode::<Ola>(&bytes).unwrap(), ola);
    }
}
