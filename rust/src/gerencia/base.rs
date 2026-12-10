//! A base do gerenciador: as máquinas, as pessoas, as regras (quem acessa
//! onde, com que nível e quando), os gerentes e o log central. Sem rede e sem
//! disco: o [`super::servidor`] chama, e o [`Arquivo`] grava (JSON assinado
//! com o segredo da máquina, como o store do host).
//!
//! Cada máquina recebe só a parte dela ([`Base::politica_de`]) e decide
//! sozinha, pelo relógio dela; cada viewer vê só as máquinas em que tem regra
//! ([`Base::contatos_de`]).

use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use super::proto::{Contato, EstadoGerente, EstadoMaquina, InfoMaquina, LinhaLog, Maquina, Onde, PedidoGerente, Pessoa, Quem, Regra, RespostaGerente};
use crate::auth::gerencia::{self, Agora, Custo, Entrada, EntradaGrupo, Horario, Politica};
use crate::auth::identity::AccessId;
use crate::auth::store::Storage;
use crate::proto::msg::{HostConfig, LogEntry, UserInfo};
use crate::proto::perms::Level;

/// Linhas guardadas no log central.
pub const LOG_MAXIMO: usize = 5000;
/// Linhas devolvidas por pedido de log.
pub const LOG_POR_PEDIDO: usize = 2000;

/// A senha do gerenciador, sem a senha: o segredo derivado (para o SPAKE2 da
/// entrada) e o hash para a saída (que vai na política de cada máquina).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SenhaGuardada {
    pub verificador: Vec<u8>,
    pub sal: Vec<u8>,
    pub custo: Custo,
    pub saida: String,
}

impl SenhaGuardada {
    pub fn nova(senha: &str, custo: Custo) -> Result<Self, String> {
        let mut sal = vec![0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut sal);
        Ok(Self { verificador: gerencia::derivar(senha, &sal, custo)?.to_vec(), sal, custo, saida: gerencia::hash_com_custo(senha, custo)? })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub nome: String,
    pub senha: SenhaGuardada,
    /// O número da política: cresce a cada mudança que chega às máquinas.
    pub versao: u64,
    pub maquinas: Vec<Maquina>,
    pub pessoas: Vec<Pessoa>,
    pub regras: Vec<Regra>,
    /// Os viewers que administram o gerenciador.
    pub gerentes: Vec<AccessId>,
    pub log: Vec<LinhaLog>,
    pub proximo_id: u64,
}

/// O nível em texto.
pub fn nivel_texto(n: Level) -> &'static str {
    crate::maquina::nivel(n)
}

/// A regra em texto, para a lista do gerente. Pura.
pub fn descrever_regra(e: &EstadoGerente, r: &Regra) -> String {
    let quem = match &r.quem {
        Quem::Pessoa(id) => e.pessoas.iter().find(|p| p.id == *id).map_or_else(|| format!("pessoa {id}"), |p| p.nome.clone()),
        Quem::GrupoAd(g) => format!("grupo {g}"),
    };
    let onde = match &r.onde {
        Onde::Todas => "todas as máquinas".to_string(),
        Onde::Maquina(id) => e.maquinas.iter().find(|m| &m.id == id).map_or_else(|| id.to_string(), |m| m.nome.clone()),
        Onde::Etiqueta(t) => format!("etiqueta {t}"),
    };
    let confirmar = if r.confirmar && r.nivel != Level::Master { ", pede Permitir" } else { "" };
    format!("{quem} → {onde}: {}{confirmar}, {}", nivel_texto(r.nivel), r.quando.descrever(gerencia::data_curta))
}

/// A regra vale nesta máquina. Pura.
pub fn vale_em(onde: &Onde, m: &Maquina) -> bool {
    match onde {
        Onde::Todas => true,
        Onde::Maquina(id) => &m.id == id,
        Onde::Etiqueta(t) => m.etiquetas.iter().any(|e| e.eq_ignore_ascii_case(t)),
    }
}

fn limpar_lista(itens: &[String]) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    for i in itens.iter().map(|i| i.trim()).filter(|i| !i.is_empty()) {
        if !saida.iter().any(|s| s.eq_ignore_ascii_case(i)) {
            saida.push(i.to_string());
        }
    }
    saida
}

impl Base {
    /// Um gerenciador novo; `gerente` (o viewer de quem cria) é o primeiro
    /// gerente.
    pub fn nova(nome: &str, senha: &str, gerente: AccessId, agora: u64, custo: Custo) -> Result<Self, String> {
        let nome = nome.trim();
        if nome.is_empty() {
            return Err("dê um nome ao gerenciador".into());
        }
        if senha.chars().count() < gerencia::SENHA_MINIMA {
            return Err(format!("a senha precisa ter pelo menos {} caracteres", gerencia::SENHA_MINIMA));
        }
        let mut b = Base {
            nome: nome.to_string(),
            senha: SenhaGuardada::nova(senha, custo)?,
            // Pelo relógio: um gerenciador recriado não volta a números velhos.
            versao: agora.max(1),
            maquinas: vec![],
            pessoas: vec![],
            regras: vec![],
            gerentes: vec![gerente.clone()],
            log: vec![],
            proximo_id: 1,
        };
        b.registrar(agora, "gerenciador", &gerente.to_string(), format!("criou o gerenciador {nome}"));
        Ok(b)
    }

    fn registrar(&mut self, time: u64, origem: &str, quem: &str, texto: impl Into<String>) {
        self.log.push(LinhaLog { time, origem: origem.to_string(), quem: quem.to_string(), texto: texto.into() });
        if self.log.len() > LOG_MAXIMO {
            let sobra = self.log.len() - LOG_MAXIMO;
            self.log.drain(..sobra);
        }
    }

    fn mudou(&mut self, agora: u64) {
        self.versao = (self.versao + 1).max(agora);
    }

    fn novo_id(&mut self) -> u64 {
        let id = self.proximo_id.max(1);
        self.proximo_id = id + 1;
        id
    }

    pub fn maquina(&self, id: &AccessId) -> Option<&Maquina> {
        self.maquinas.iter().find(|m| &m.id == id)
    }

    pub fn e_gerente(&self, id: &AccessId) -> bool {
        self.gerentes.contains(id)
    }

    /// O nome da pessoa dona deste viewer, ou o próprio ID.
    pub fn nome_de(&self, viewer: &str) -> String {
        let Some(id) = AccessId::parse(viewer) else { return viewer.to_string() };
        self.pessoas.iter().find(|p| p.viewers.contains(&id)).map_or_else(|| id.to_string(), |p| p.nome.clone())
    }

    /// As regras que valem na máquina `m`.
    fn regras_em<'a>(&'a self, m: &'a Maquina) -> impl Iterator<Item = &'a Regra> + 'a {
        self.regras.iter().filter(move |r| vale_em(&r.onde, m))
    }

    /// O que a máquina `id` recebe: as entradas (cada viewer de cada pessoa
    /// ativa com regra nela), os grupos do domínio, a configuração e o hash da
    /// senha. `None` se ela não está na base ou saiu.
    pub fn politica_de(&self, id: &AccessId) -> Option<Politica> {
        let m = self.maquina(id).filter(|m| m.estado == EstadoMaquina::Ativa)?;
        let mut entradas = Vec::new();
        let mut grupos = Vec::new();
        for r in self.regras_em(m) {
            match &r.quem {
                Quem::Pessoa(pid) => {
                    let Some(p) = self.pessoas.iter().find(|p| p.id == *pid && p.ativa) else { continue };
                    entradas.extend(p.viewers.iter().map(|v| Entrada { viewer: v.clone(), nome: p.nome.clone(), nivel: r.nivel, confirmar: r.confirmar, quando: r.quando }));
                }
                Quem::GrupoAd(g) => grupos.push(EntradaGrupo { grupo: g.clone(), nivel: r.nivel, confirmar: r.confirmar, quando: r.quando }),
            }
        }
        Some(Politica { numero: self.versao, entradas, grupos, config: m.config.clone(), senha_saida: self.senha.saida.clone() })
    }

    /// As máquinas que `viewer` acessa (por alguma regra de uma pessoa ativa
    /// dele), com o maior nível; as que não acessa nem aparecem. `online`: as
    /// conectadas ao gerenciador agora. Pura.
    pub fn contatos_de(&self, viewer: &AccessId, online: &[AccessId], agora: &Agora) -> Vec<Contato> {
        let minhas: Vec<u64> = self.pessoas.iter().filter(|p| p.ativa && p.viewers.contains(viewer)).map(|p| p.id).collect();
        let mut contatos: Vec<Contato> = self
            .maquinas
            .iter()
            .filter(|m| m.estado == EstadoMaquina::Ativa)
            .filter_map(|m| {
                let regras: Vec<&Regra> = self.regras_em(m).filter(|r| matches!(r.quem, Quem::Pessoa(id) if minhas.contains(&id))).collect();
                let nivel = regras.iter().map(|r| r.nivel).max_by_key(|n| gerencia::nivel_ordem(*n))?;
                let mut quando: Vec<String> = regras.iter().map(|r| r.quando.descrever(gerencia::data_curta)).collect();
                quando.dedup();
                Some(Contato {
                    nome: m.nome.clone(),
                    enderecos: m.enderecos.clone(),
                    porta: m.porta,
                    impressao: m.id.to_string(),
                    online: online.contains(&m.id),
                    nivel,
                    quando: if quando.iter().any(|q| q == "sempre") { "sempre".into() } else { quando.join("; ") },
                    agora: regras.iter().any(|r| r.quando.vale(agora)),
                })
            })
            .collect();
        contatos.sort_by_key(|c| c.nome.to_lowercase());
        contatos
    }

    pub fn estado(&self, online: &[AccessId]) -> EstadoGerente {
        EstadoGerente {
            nome: self.nome.clone(),
            maquinas: self.maquinas.clone(),
            online: online.iter().filter(|id| self.maquina(id).is_some()).cloned().collect(),
            pessoas: self.pessoas.clone(),
            regras: self.regras.clone(),
            gerentes: self.gerentes.clone(),
        }
    }

    /// A máquina `id` entrou (provou a senha). Se já esteve aqui, volta com as
    /// etiquetas e a configuração de antes. Os usuários que ela tinha viram
    /// pessoas com regra nela: entrar não corta o acesso de ninguém.
    pub fn entrou(&mut self, id: AccessId, info: InfoMaquina, usuarios: &[UserInfo], agora: u64) {
        let nome = if info.nome.trim().is_empty() { id.to_string() } else { info.nome.trim().to_string() };
        match self.maquinas.iter_mut().find(|m| m.id == id) {
            Some(m) => {
                m.nome = nome.clone();
                m.enderecos = info.enderecos;
                m.porta = info.porta;
                m.ultimo_contato = agora;
                m.estado = EstadoMaquina::Ativa;
            }
            None => self.maquinas.push(Maquina {
                id: id.clone(),
                nome: nome.clone(),
                enderecos: info.enderecos,
                porta: info.porta,
                etiquetas: vec![],
                // Convite desligado: numa rede gerenciada, quem entra é pelas regras.
                config: HostConfig { allow_invites: false, ..HostConfig::default() },
                desde: agora,
                ultimo_contato: agora,
                estado: EstadoMaquina::Ativa,
            }),
        }
        for u in usuarios {
            let Some(viewer) = AccessId::parse(&u.access_id) else { continue };
            let pid = match self.pessoas.iter().find(|p| p.viewers.contains(&viewer)) {
                Some(p) => p.id,
                None => {
                    let pid = self.novo_id();
                    let nome = if u.name.trim().is_empty() { viewer.to_string() } else { u.name.trim().to_string() };
                    self.pessoas.push(Pessoa { id: pid, nome, viewers: vec![viewer], ativa: true });
                    pid
                }
            };
            let ja_tem = self.regras.iter().any(|r| r.quem == Quem::Pessoa(pid) && r.onde == Onde::Maquina(id.clone()));
            if !ja_tem {
                let rid = self.novo_id();
                self.regras.push(Regra { id: rid, quem: Quem::Pessoa(pid), onde: Onde::Maquina(id.clone()), nivel: u.level, confirmar: u.confirm, quando: Horario::sempre() });
            }
        }
        self.mudou(agora);
        let trouxe = if usuarios.is_empty() { String::new() } else { format!(" (com {} usuário(s) dela)", usuarios.len()) };
        self.registrar(agora, &nome, "", format!("entrou no gerenciamento{trouxe}"));
    }

    /// A máquina falou (o elo abriu): atualiza nome e endereços. `false` se
    /// ela não está na base, ou saiu (o elo responde `Removida`).
    pub fn contato(&mut self, id: &AccessId, info: InfoMaquina, agora: u64) -> bool {
        let Some(m) = self.maquinas.iter_mut().find(|m| &m.id == id && m.estado == EstadoMaquina::Ativa) else { return false };
        if !info.nome.trim().is_empty() {
            m.nome = info.nome.trim().to_string();
        }
        if !info.enderecos.is_empty() {
            m.enderecos = info.enderecos;
        }
        if info.porta != 0 {
            m.porta = info.porta;
        }
        m.ultimo_contato = agora;
        true
    }

    /// A máquina saiu por quem estava nela (com a senha). Fica na lista, para
    /// o gerente ver.
    pub fn saiu(&mut self, id: &AccessId, agora: u64) {
        let Some(m) = self.maquinas.iter_mut().find(|m| &m.id == id) else { return };
        if m.estado == EstadoMaquina::Ativa {
            m.estado = EstadoMaquina::Saiu { quando: agora };
            let nome = m.nome.clone();
            self.registrar(agora, &nome, "", "saiu do gerenciamento (pela senha, na própria máquina)");
        }
    }

    /// O log que uma máquina mandou.
    pub fn log_da_maquina(&mut self, id: &AccessId, linhas: Vec<LogEntry>) {
        let Some(origem) = self.maquina(id).map(|m| m.nome.clone()) else { return };
        for l in linhas {
            let quem = if l.access_id.is_empty() { String::new() } else { self.nome_de(&l.access_id) };
            self.registrar(l.time, &origem, &quem, l.text);
        }
    }

    /// Um pedido de um gerente. `online`: as máquinas conectadas agora;
    /// `custo`: o da senha nova, se trocar.
    pub fn pedido(&mut self, gerente: &AccessId, pedido: PedidoGerente, online: &[AccessId], agora: u64, custo: Custo) -> RespostaGerente {
        if !self.e_gerente(gerente) {
            return RespostaGerente::Erro("você não é gerente deste gerenciador".into());
        }
        let quem = self.nome_de(gerente.as_str());
        match self.aplicar(&quem, pedido, online, agora, custo) {
            Ok(r) => r,
            Err(e) => RespostaGerente::Erro(e),
        }
    }

    fn aplicar(&mut self, quem: &str, pedido: PedidoGerente, online: &[AccessId], agora: u64, custo: Custo) -> Result<RespostaGerente, String> {
        let log = |b: &mut Base, texto: String| b.registrar(agora, "gerenciador", quem, texto);
        match pedido {
            PedidoGerente::Estado => return Ok(RespostaGerente::Estado(self.estado(online))),
            PedidoGerente::Log { desde } => {
                let linhas: Vec<LinhaLog> = self.log.iter().filter(|l| l.time >= desde).cloned().collect();
                let sobra = linhas.len().saturating_sub(LOG_POR_PEDIDO);
                return Ok(RespostaGerente::Log(linhas[sobra..].to_vec()));
            }
            PedidoGerente::SalvarPessoa(mut p) => {
                p.nome = p.nome.trim().to_string();
                if p.nome.is_empty() {
                    return Err("dê um nome à pessoa".into());
                }
                p.viewers.sort();
                p.viewers.dedup();
                for v in &p.viewers {
                    if let Some(outra) = self.pessoas.iter().find(|o| o.id != p.id && o.viewers.contains(v)) {
                        return Err(format!("o ID {v} já é de {}", outra.nome));
                    }
                }
                if p.id == 0 {
                    p.id = self.novo_id();
                    log(self, format!("cadastrou a pessoa {}", p.nome));
                    self.pessoas.push(p);
                } else {
                    let i = self.pessoas.iter().position(|o| o.id == p.id).ok_or("essa pessoa não existe mais")?;
                    log(self, format!("alterou a pessoa {}", p.nome));
                    self.pessoas[i] = p;
                }
            }
            PedidoGerente::RemoverPessoa(id) => {
                let i = self.pessoas.iter().position(|o| o.id == id).ok_or("essa pessoa não existe mais")?;
                let p = self.pessoas.remove(i);
                self.regras.retain(|r| r.quem != Quem::Pessoa(id));
                log(self, format!("removeu a pessoa {} e as regras dela", p.nome));
            }
            PedidoGerente::SalvarRegra(mut r) => {
                r.quando.validar()?;
                match &mut r.quem {
                    Quem::Pessoa(id) if !self.pessoas.iter().any(|p| p.id == *id) => return Err("escolha uma pessoa".into()),
                    Quem::GrupoAd(g) => {
                        *g = g.trim().to_string();
                        if g.is_empty() {
                            return Err("escreva o grupo do domínio (EMPRESA\\Grupo)".into());
                        }
                    }
                    _ => {}
                }
                match &mut r.onde {
                    Onde::Maquina(id) if self.maquina(id).is_none() => return Err("escolha uma máquina".into()),
                    Onde::Etiqueta(t) => {
                        *t = t.trim().to_string();
                        if t.is_empty() {
                            return Err("escreva a etiqueta".into());
                        }
                    }
                    _ => {}
                }
                if r.id == 0 {
                    r.id = self.novo_id();
                    self.regras.push(r.clone());
                    let texto = descrever_regra(&self.estado(&[]), &r);
                    log(self, format!("criou a regra {texto}"));
                } else {
                    let i = self.regras.iter().position(|o| o.id == r.id).ok_or("essa regra não existe mais")?;
                    self.regras[i] = r.clone();
                    let texto = descrever_regra(&self.estado(&[]), &r);
                    log(self, format!("alterou a regra {texto}"));
                }
            }
            PedidoGerente::RemoverRegra(id) => {
                let i = self.regras.iter().position(|o| o.id == id).ok_or("essa regra não existe mais")?;
                let texto = descrever_regra(&self.estado(&[]), &self.regras[i]);
                self.regras.remove(i);
                log(self, format!("removeu a regra {texto}"));
            }
            PedidoGerente::SalvarMaquina { id, etiquetas, config } => {
                let m = self.maquinas.iter_mut().find(|m| m.id == id).ok_or("essa máquina não existe mais")?;
                m.etiquetas = limpar_lista(&etiquetas);
                m.config = config;
                let nome = m.nome.clone();
                log(self, format!("alterou a máquina {nome}"));
            }
            PedidoGerente::RemoverMaquina(id) => {
                let i = self.maquinas.iter().position(|m| m.id == id).ok_or("essa máquina não existe mais")?;
                let m = self.maquinas.remove(i);
                self.regras.retain(|r| r.onde != Onde::Maquina(id.clone()));
                log(self, format!("tirou a máquina {} do gerenciamento", m.nome));
            }
            PedidoGerente::TrocarSenha(s) => {
                if s.0.chars().count() < gerencia::SENHA_MINIMA {
                    return Err(format!("a senha precisa ter pelo menos {} caracteres", gerencia::SENHA_MINIMA));
                }
                self.senha = SenhaGuardada::nova(&s.0, custo)?;
                log(self, "trocou a senha do gerenciador".into());
            }
            PedidoGerente::AdicionarGerente(id) => {
                if !self.gerentes.contains(&id) {
                    self.gerentes.push(id.clone());
                    let nome = self.nome_de(id.as_str());
                    log(self, format!("pôs {nome} como gerente"));
                }
                return Ok(RespostaGerente::Ok);
            }
            PedidoGerente::RemoverGerente(id) => {
                if !self.gerentes.contains(&id) {
                    return Ok(RespostaGerente::Ok);
                }
                if self.gerentes.len() == 1 {
                    return Err("o gerenciador precisa de pelo menos um gerente".into());
                }
                self.gerentes.retain(|g| g != &id);
                let nome = self.nome_de(id.as_str());
                log(self, format!("tirou {nome} dos gerentes"));
                return Ok(RespostaGerente::Ok);
            }
        }
        self.mudou(agora);
        Ok(RespostaGerente::Ok)
    }
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    data: String,
    mac: String,
}

/// A base em JSON + HMAC-SHA256 com o segredo da máquina (quem mexer no
/// arquivo à mão invalida a base).
pub struct Arquivo<S: Storage> {
    storage: S,
    segredo: Vec<u8>,
}

impl<S: Storage> Arquivo<S> {
    pub fn new(storage: S, segredo: Vec<u8>) -> Self {
        Self { storage, segredo }
    }

    fn mac(&self, data: &str) -> String {
        let mut m = Hmac::<Sha256>::new_from_slice(&self.segredo).expect("HMAC aceita qualquer chave");
        m.update(b"reflex-gerenciador\0");
        m.update(data.as_bytes());
        m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// `None`: não há gerenciador aqui.
    pub fn carregar(&self) -> Result<Option<Base>, String> {
        let Some(bytes) = self.storage.load().map_err(|e| e.to_string())? else { return Ok(None) };
        let env: Envelope = serde_json::from_slice(&bytes).map_err(|e| format!("a base do gerenciador está ilegível: {e}"))?;
        if self.mac(&env.data) != env.mac {
            return Err("a base do gerenciador foi alterada fora do Reflex".into());
        }
        serde_json::from_str(&env.data).map(Some).map_err(|e| format!("a base do gerenciador está ilegível: {e}"))
    }

    pub fn gravar(&self, base: &Base) -> Result<(), String> {
        let json = serde_json::to_string(base).map_err(|e| e.to_string())?;
        let env = Envelope { mac: self.mac(&json), data: json };
        let bytes = serde_json::to_vec_pretty(&env).map_err(|e| e.to_string())?;
        self.storage.save(&bytes).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::store::MemStorage;
    use crate::proto::msg::Senha;

    const SENHA: &str = "uma senha comprida";

    fn id(n: u8) -> AccessId {
        AccessId::of_cert(&[n])
    }

    fn base() -> Base {
        Base::nova("Central", SENHA, id(100), 1000, Custo::LEVE).unwrap()
    }

    fn info(nome: &str) -> InfoMaquina {
        InfoMaquina { nome: nome.into(), porta: 47800, enderecos: vec![format!("{nome}.lan:47800")] }
    }

    fn seg(h: u16) -> Agora {
        Agora { unix: 1_000_000 + h as u64 * 3600, dia: 0, minuto: h * 60, segundo: 0 }
    }

    fn ok(b: &mut Base, p: PedidoGerente) {
        let r = b.pedido(&id(100), p, &[], 2000, Custo::LEVE);
        assert_eq!(r, RespostaGerente::Ok);
    }

    fn pessoa(b: &mut Base, nome: &str, viewer: u8) -> u64 {
        ok(b, PedidoGerente::SalvarPessoa(Pessoa { id: 0, nome: nome.into(), viewers: vec![id(viewer)], ativa: true }));
        b.pessoas.iter().find(|p| p.nome == nome).unwrap().id
    }

    fn regra(b: &mut Base, quem: Quem, onde: Onde, nivel: Level, quando: Horario) {
        ok(b, PedidoGerente::SalvarRegra(Regra { id: 0, quem, onde, nivel, confirmar: false, quando }));
    }

    fn comercial() -> Horario {
        Horario { dias: 0b11111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 }
    }

    #[test]
    fn a_new_manager_needs_a_name_and_a_long_password() {
        assert!(Base::nova(" ", SENHA, id(1), 0, Custo::LEVE).is_err());
        assert!(Base::nova("C", "curta", id(1), 0, Custo::LEVE).is_err());
        let b = base();
        assert_eq!(b.gerentes, vec![id(100)]);
        assert!(gerencia::senha_confere(&b.senha.saida, SENHA));
        assert_eq!(b.senha.verificador, gerencia::derivar(SENHA, &b.senha.sal, Custo::LEVE).unwrap().to_vec());
        assert_eq!(b.versao, 1000);
    }

    #[test]
    fn each_machine_gets_only_its_rules() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        b.entrou(id(2), info("servidor"), &[], 1000);
        ok(&mut b, PedidoGerente::SalvarMaquina { id: id(1), etiquetas: vec![" Loja ".into(), "loja".into()], config: HostConfig::default() });
        assert_eq!(b.maquina(&id(1)).unwrap().etiquetas, vec!["Loja"]);
        let ana = pessoa(&mut b, "Ana", 10);
        regra(&mut b, Quem::Pessoa(ana), Onde::Etiqueta("loja".into()), Level::FullControl, comercial());
        regra(&mut b, Quem::GrupoAd("EMPRESA\\TI".into()), Onde::Todas, Level::Master, Horario::sempre());
        let p1 = b.politica_de(&id(1)).unwrap();
        assert_eq!(p1.entradas.len(), 1);
        assert_eq!((p1.entradas[0].viewer.clone(), p1.entradas[0].nivel), (id(10), Level::FullControl));
        assert_eq!(p1.grupos.len(), 1);
        assert_eq!(p1.numero, b.versao);
        let p2 = b.politica_de(&id(2)).unwrap();
        assert!(p2.entradas.is_empty() && p2.grupos.len() == 1);
        assert!(b.politica_de(&id(3)).is_none());
    }

    #[test]
    fn every_change_raises_the_policy_number() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        let antes = b.versao;
        pessoa(&mut b, "Ana", 10);
        assert!(b.versao > antes);
        let antes = b.versao;
        b.contato(&id(1), info("caixa2"), 3000);
        assert_eq!(b.versao, antes, "o elo não muda a política");
        assert_eq!(b.maquina(&id(1)).unwrap().nome, "caixa2");
    }

    #[test]
    fn contacts_show_only_machines_the_viewer_reaches() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        b.entrou(id(2), info("servidor"), &[], 1000);
        let ana = pessoa(&mut b, "Ana", 10);
        pessoa(&mut b, "Bia", 11);
        regra(&mut b, Quem::Pessoa(ana), Onde::Maquina(id(1)), Level::View, Horario::sempre());
        regra(&mut b, Quem::Pessoa(ana), Onde::Maquina(id(1)), Level::FullControl, comercial());
        let c = b.contatos_de(&id(10), &[id(1)], &seg(20));
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].nome.as_str(), c[0].nivel, c[0].online, c[0].agora), ("caixa", Level::FullControl, true, true));
        assert_eq!(c[0].quando, "sempre");
        assert!(b.contatos_de(&id(11), &[], &seg(9)).is_empty(), "sem regra, nada aparece");
        assert!(b.contatos_de(&id(99), &[], &seg(9)).is_empty());
        // A pessoa desativada não vê nem entra.
        let mut p = b.pessoas.iter().find(|p| p.id == ana).unwrap().clone();
        p.ativa = false;
        ok(&mut b, PedidoGerente::SalvarPessoa(p));
        assert!(b.contatos_de(&id(10), &[], &seg(9)).is_empty());
        assert!(b.politica_de(&id(1)).unwrap().entradas.is_empty());
    }

    #[test]
    fn entering_keeps_the_users_the_machine_had() {
        let mut b = base();
        let u = UserInfo { access_id: id(10).to_string(), name: "Ana".into(), level: Level::Master, perms: Level::Master.default_perms(), confirm: false, last_seen: 0 };
        b.entrou(id(1), info("caixa"), std::slice::from_ref(&u), 1000);
        b.entrou(id(2), info("outra"), &[u], 1000);
        assert_eq!(b.pessoas.len(), 1, "a mesma pessoa nas duas");
        let p = b.politica_de(&id(2)).unwrap();
        assert_eq!((p.entradas[0].viewer.clone(), p.entradas[0].nivel), (id(10), Level::Master));
        assert!(!b.maquina(&id(1)).unwrap().config.allow_invites, "convite desligado");
    }

    #[test]
    fn a_machine_that_left_gets_no_policy_and_comes_back_as_it_was() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        ok(&mut b, PedidoGerente::SalvarMaquina { id: id(1), etiquetas: vec!["Loja".into()], config: HostConfig::default() });
        b.saiu(&id(1), 3000);
        assert!(b.politica_de(&id(1)).is_none());
        assert!(!b.contato(&id(1), info("caixa"), 3001));
        assert!(matches!(b.maquina(&id(1)).unwrap().estado, EstadoMaquina::Saiu { quando: 3000 }));
        b.entrou(id(1), info("caixa"), &[], 4000);
        assert_eq!(b.maquina(&id(1)).unwrap().etiquetas, vec!["Loja"]);
        assert!(b.politica_de(&id(1)).is_some());
    }

    #[test]
    fn only_managers_change_and_rules_are_checked() {
        let mut b = base();
        let r = b.pedido(&id(7), PedidoGerente::Estado, &[], 0, Custo::LEVE);
        assert!(matches!(r, RespostaGerente::Erro(_)));
        let ruim = |b: &mut Base, p| matches!(b.pedido(&id(100), p, &[], 0, Custo::LEVE), RespostaGerente::Erro(_));
        assert!(ruim(&mut b, PedidoGerente::SalvarRegra(Regra { id: 0, quem: Quem::Pessoa(42), onde: Onde::Todas, nivel: Level::View, confirmar: false, quando: Horario::sempre() })));
        assert!(ruim(&mut b, PedidoGerente::SalvarRegra(Regra { id: 0, quem: Quem::GrupoAd(" ".into()), onde: Onde::Todas, nivel: Level::View, confirmar: false, quando: Horario::sempre() })));
        assert!(ruim(&mut b, PedidoGerente::SalvarPessoa(Pessoa { id: 0, nome: " ".into(), viewers: vec![], ativa: true })));
        pessoa(&mut b, "Ana", 10);
        assert!(ruim(&mut b, PedidoGerente::SalvarPessoa(Pessoa { id: 0, nome: "Outra".into(), viewers: vec![id(10)], ativa: true })), "um ID, uma pessoa");
        assert!(ruim(&mut b, PedidoGerente::RemoverGerente(id(100))), "fica pelo menos um");
        assert!(ruim(&mut b, PedidoGerente::TrocarSenha(Senha("curta".into()))));
    }

    #[test]
    fn removing_a_person_or_machine_takes_its_rules() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        let ana = pessoa(&mut b, "Ana", 10);
        regra(&mut b, Quem::Pessoa(ana), Onde::Maquina(id(1)), Level::View, Horario::sempre());
        regra(&mut b, Quem::GrupoAd("G".into()), Onde::Maquina(id(1)), Level::View, Horario::sempre());
        ok(&mut b, PedidoGerente::RemoverPessoa(ana));
        assert_eq!(b.regras.len(), 1);
        ok(&mut b, PedidoGerente::RemoverMaquina(id(1)));
        assert!(b.regras.is_empty() && b.maquinas.is_empty());
    }

    #[test]
    fn changing_the_password_changes_the_exit_hash() {
        let mut b = base();
        let antes = b.senha.saida.clone();
        ok(&mut b, PedidoGerente::TrocarSenha(Senha("outra senha comprida".into())));
        assert_ne!(b.senha.saida, antes);
        assert!(gerencia::senha_confere(&b.senha.saida, "outra senha comprida"));
        assert!(b.log.iter().all(|l| !l.texto.contains("outra senha")));
    }

    #[test]
    fn the_machine_log_lands_in_the_central_log_with_names() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        pessoa(&mut b, "Ana", 10);
        b.log_da_maquina(&id(1), vec![LogEntry { time: 5000, access_id: id(10).to_string(), text: "conectou".into() }]);
        let l = b.log.last().unwrap();
        assert_eq!((l.origem.as_str(), l.quem.as_str(), l.texto.as_str()), ("caixa", "Ana", "conectou"));
        let RespostaGerente::Log(linhas) = b.pedido(&id(100), PedidoGerente::Log { desde: 5000 }, &[], 0, Custo::LEVE) else { panic!() };
        assert_eq!(linhas.len(), 1);
    }

    #[test]
    fn rules_read_well() {
        let mut b = base();
        b.entrou(id(1), info("caixa"), &[], 1000);
        let ana = pessoa(&mut b, "Ana", 10);
        regra(&mut b, Quem::Pessoa(ana), Onde::Maquina(id(1)), Level::FullControl, comercial());
        let e = b.estado(&[]);
        assert_eq!(descrever_regra(&e, &e.regras[0]), "Ana → caixa: Controle total, seg–sex, 08:00–18:00");
    }

    #[test]
    fn the_file_is_signed() {
        let a = Arquivo::new(MemStorage::default(), b"segredo".to_vec());
        assert_eq!(a.carregar().unwrap(), None);
        let b = base();
        a.gravar(&b).unwrap();
        assert_eq!(a.carregar().unwrap(), Some(b));
        let mut bytes = a.storage.0.lock().unwrap().clone().unwrap();
        let texto = String::from_utf8(bytes.clone()).unwrap().replace("Central", "Outro!!");
        bytes = texto.into_bytes();
        *a.storage.0.lock().unwrap() = Some(bytes);
        assert!(a.carregar().is_err());
    }
}
