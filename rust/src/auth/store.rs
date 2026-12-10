//! Usuários, regras do master e configuração do host (§11.2, §11.3).
//!
//! [`StoreData`] guarda tudo e aplica as regras; [`SignedFile`] persiste com
//! HMAC (edição feita por fora do Reflex é detectada); [`Storage`] abstrai
//! onde os bytes ficam (arquivo de verdade ou memória nos testes).

use hmac::{Hmac, Mac};
use crate::proto::msg::{HostConfig, LogEntry, UserInfo};
use crate::proto::perms::{Level, Perms};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::auth::gerencia::{self, Gerencia, Gerenciador, Politica};
use crate::auth::identity::AccessId;
use crate::auth::invite::InviteState;

/// Quantas linhas de log ficam guardadas.
pub const LOG_LIMIT: usize = 2000;

const GERENCIADA: &str = "esta máquina é gerenciada: só o gerenciador altera a configuração";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum StoreError {
    #[error("não permitido: {0}")]
    NotAllowed(&'static str),
    #[error("usuário não encontrado")]
    NotFound,
    #[error("usuário já cadastrado")]
    AlreadyExists,
    #[error("ID de acesso inválido")]
    BadAccessId,
    #[error("dados do Reflex foram alterados por fora (assinatura não confere)")]
    Tampered,
    #[error("dados ilegíveis: {0}")]
    Corrupt(String),
    #[error("E/S: {0}")]
    Io(String),
    #[error("a senha do gerenciador não confere")]
    WrongPassword,
    #[error("muitas tentativas com a senha errada: tente de novo em {0} s")]
    TooManyAttempts(u64),
    #[error("política mais velha que a que está em vigor")]
    StalePolicy,
}

/// Quem está pedindo a alteração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Actor {
    /// Usuário local sem privilégio de administrador.
    LocalUser,
    /// Administrador local (pela interface, via pipe do serviço).
    LocalAdmin,
    /// Master conectado pela API remota.
    RemoteMaster(AccessId),
    /// O gerenciador de uma máquina gerenciada (docs/gerenciamento.md).
    Gerenciador,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub access_id: AccessId,
    pub name: String,
    pub level: Level,
    pub perms: Perms,
    pub confirm: bool,
    pub last_seen: u64,
}

impl User {
    pub fn new(access_id: AccessId, name: &str, level: Level) -> Self {
        Self { access_id, name: name.to_string(), level, perms: level.default_perms(), confirm: false, last_seen: 0 }
    }

    /// Permissões efetivas: master tem tudo; os outros nunca têm ADMIN.
    pub fn effective_perms(&self) -> Perms {
        if self.level.is_master() {
            Perms::ALL
        } else {
            self.perms.without(Perms::ADMIN)
        }
    }

    pub fn to_info(&self) -> UserInfo {
        UserInfo {
            access_id: self.access_id.to_string(),
            name: self.name.clone(),
            level: self.level,
            perms: self.effective_perms(),
            confirm: self.confirm && !self.level.is_master(),
            last_seen: self.last_seen,
        }
    }

    pub fn from_info(info: &UserInfo) -> Result<Self, StoreError> {
        let access_id = AccessId::parse(&info.access_id).ok_or(StoreError::BadAccessId)?;
        Ok(Self { access_id, name: info.name.clone(), level: info.level, perms: info.perms, confirm: info.confirm, last_seen: info.last_seen })
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StoreData {
    pub users: Vec<User>,
    pub config: HostConfig,
    pub invite: InviteState,
    pub log: Vec<LogEntry>,
    /// O gerenciador, se a máquina for gerenciada.
    #[serde(default)]
    pub gerencia: Option<Gerencia>,
    /// A máquina saiu do gerenciamento por aqui e o gerenciador ainda não
    /// sabe: o elo avisa na próxima vez que falar com ele.
    #[serde(default)]
    pub aviso_de_saida: Option<Gerenciador>,
    /// Só na vista de [`StoreData::vigente`]: quem tem entrada mas não pode
    /// entrar agora, com o motivo (não é gravado).
    #[serde(skip)]
    pub bloqueios: Vec<(AccessId, String)>,
}

impl StoreData {
    pub fn gerenciada(&self) -> bool {
        self.gerencia.is_some()
    }

    /// O que vale agora, para o handshake: numa máquina gerenciada, os
    /// usuários são as entradas da política que valem neste horário (o maior
    /// nível de cada viewer) e quem está fora do horário fica em `bloqueios`;
    /// numa que não é, o próprio store. Pura (dado `agora`).
    pub fn vigente(&self, agora: &gerencia::Agora) -> StoreData {
        let mut vista = self.clone();
        let Some(g) = &self.gerencia else { return vista };
        vista.users.clear();
        let mut viewers: Vec<&AccessId> = g.entradas.iter().map(|e| &e.viewer).collect();
        viewers.sort();
        viewers.dedup();
        for v in viewers {
            match gerencia::melhor_entrada(&g.entradas, v, agora) {
                Ok(Some((e, _))) => {
                    let mut u = User::new(e.viewer.clone(), &e.nome, e.nivel);
                    u.confirm = e.confirmar;
                    vista.users.push(u);
                }
                Ok(None) => {}
                Err(motivo) => vista.bloqueios.push((v.clone(), motivo)),
            }
        }
        vista
    }

    /// Por que `peer` não entra agora (só na vista de [`StoreData::vigente`]).
    pub fn bloqueio(&self, peer: &AccessId) -> Option<&str> {
        self.bloqueios.iter().find(|(id, _)| id == peer).map(|(_, m)| m.as_str())
    }

    /// Os grupos do domínio que valem agora numa máquina gerenciada (no lugar
    /// da GPO); `None` se ela não é gerenciada. Pura (dado `agora`).
    pub fn dominio_gerenciado(&self, agora: &gerencia::Agora) -> Option<crate::auth::dominio::Politica> {
        let g = self.gerencia.as_ref()?;
        let mut pol = crate::auth::dominio::Politica::default();
        for e in g.grupos.iter().filter(|e| e.quando.vale(agora)) {
            let lista = match e.nivel {
                Level::View => &mut pol.ver,
                Level::FullControl => &mut pol.controle_total,
                Level::Master => &mut pol.master,
            };
            lista.push(e.grupo.clone());
            pol.pedir_confirmacao |= e.confirmar;
        }
        Some(pol)
    }

    /// O usuário (ou grupo) mostrado na aba "Esta máquina": numa máquina
    /// gerenciada, as entradas da política com o horário de cada uma.
    pub fn usuarios_para_mostrar(&self) -> Vec<UserInfo> {
        let Some(g) = &self.gerencia else { return self.users.iter().map(User::to_info).collect() };
        let horario = |q: &gerencia::Horario| if q.e_sempre() { String::new() } else { format!(" ({})", q.descrever(gerencia::data_curta)) };
        let pessoas = g.entradas.iter().map(|e| UserInfo {
            access_id: e.viewer.to_string(),
            name: format!("{}{}", e.nome, horario(&e.quando)),
            level: e.nivel,
            perms: e.nivel.default_perms(),
            confirm: e.confirmar,
            last_seen: 0,
        });
        let grupos = g.grupos.iter().map(|e| UserInfo {
            access_id: "grupo do domínio".into(),
            name: format!("{}{}", e.grupo, horario(&e.quando)),
            level: e.nivel,
            perms: e.nivel.default_perms(),
            confirm: e.confirmar,
            last_seen: 0,
        });
        pessoas.chain(grupos).collect()
    }

    /// Numa máquina gerenciada só o gerenciador altera; numa que não é, o
    /// gerenciador não altera nada.
    pub fn conferir_gerencia(&self, actor: &Actor) -> Result<(), StoreError> {
        match (self.gerenciada(), actor) {
            (true, Actor::Gerenciador) | (false, Actor::LocalUser | Actor::LocalAdmin | Actor::RemoteMaster(_)) => Ok(()),
            (true, _) => Err(StoreError::NotAllowed(GERENCIADA)),
            (false, Actor::Gerenciador) => Err(StoreError::NotAllowed("esta máquina não é gerenciada")),
        }
    }

    /// Quem está nesta máquina a entrega ao gerenciador, depois de provar a
    /// senha dele (a senha é a autorização: a tela não precisa de UAC): a
    /// partir daqui vale só a política que ele mandar.
    pub fn entrar_no_gerenciamento(&mut self, actor: &Actor, gerenciador: Gerenciador, politica: Politica, now: u64) -> Result<(), StoreError> {
        if !matches!(actor, Actor::LocalAdmin | Actor::LocalUser) {
            return Err(StoreError::NotAllowed("só quem está nesta máquina põe ela no gerenciamento"));
        }
        if self.gerenciada() {
            return Err(StoreError::NotAllowed("esta máquina já é gerenciada"));
        }
        self.gerencia = Some(Gerencia {
            gerenciador,
            desde: now,
            ultimo_contato: now,
            politica: politica.numero,
            senha_saida: String::new(),
            tentativas: Default::default(),
            entradas: Vec::new(),
            grupos: Vec::new(),
            log_enviado: now,
        });
        self.aviso_de_saida = None;
        self.vigorar(politica);
        Ok(())
    }

    /// Uma política nova do gerenciador; o número tem de crescer (ninguém
    /// reapresenta uma velha).
    pub fn aplicar_politica(&mut self, actor: &Actor, politica: Politica, now: u64) -> Result<(), StoreError> {
        self.conferir_gerencia(actor)?;
        let g = self.gerencia.as_mut().ok_or(StoreError::NotAllowed("esta máquina não é gerenciada"))?;
        if politica.numero <= g.politica {
            return Err(StoreError::StalePolicy);
        }
        g.politica = politica.numero;
        g.ultimo_contato = now;
        self.vigorar(politica);
        Ok(())
    }

    /// Põe a política em vigor: as entradas e os grupos (decididos pelo
    /// horário a cada conexão, em [`StoreData::vigente`]), a configuração e o
    /// hash da senha. Os usuários locais deixam de valer.
    fn vigorar(&mut self, politica: Politica) {
        self.users.clear();
        self.config = politica.config;
        if let Some(g) = self.gerencia.as_mut() {
            g.senha_saida = politica.senha_saida;
            g.entradas = politica.entradas;
            g.grupos = politica.grupos;
        }
    }

    /// Sai do gerenciamento: o gerenciador (sem senha) ou quem está nesta
    /// máquina (com a senha dele). A máquina volta ao modo de sempre **sem
    /// usuários e sem convite**: não herda as regras do gerente. Senha errada
    /// conta como tentativa (grave o store mesmo com o erro). Saindo por aqui,
    /// fica o aviso para o gerenciador ([`StoreData::aviso_de_saida`]).
    pub fn sair_do_gerenciamento(&mut self, actor: &Actor, senha: Option<&str>, now: u64) -> Result<(), StoreError> {
        let g = self.gerencia.as_mut().ok_or(StoreError::NotAllowed("esta máquina não é gerenciada"))?;
        match actor {
            Actor::Gerenciador => {}
            Actor::LocalAdmin | Actor::LocalUser => {
                if let Some(espera) = g.tentativas.espera(now) {
                    return Err(StoreError::TooManyAttempts(espera));
                }
                if !senha.is_some_and(|s| gerencia::senha_confere(&g.senha_saida, s)) {
                    g.tentativas.falhou(now);
                    return Err(StoreError::WrongPassword);
                }
            }
            Actor::RemoteMaster(_) => return Err(StoreError::NotAllowed("só quem está nesta máquina (com a senha) ou o gerenciador tiram ela do gerenciamento")),
        }
        let saiu = self.gerencia.take().map(|g| g.gerenciador);
        if *actor != Actor::Gerenciador {
            self.aviso_de_saida = saiu;
        }
        self.users.clear();
        self.invite.disable();
        Ok(())
    }

    pub fn has_master(&self) -> bool {
        self.users.iter().any(|u| u.level.is_master())
    }

    pub fn find(&self, id: &AccessId) -> Option<&User> {
        self.users.iter().find(|u| &u.access_id == id)
    }

    fn position(&self, id: &AccessId) -> Option<usize> {
        self.users.iter().position(|u| &u.access_id == id)
    }

    pub fn add_user(&mut self, actor: &Actor, user: User) -> Result<(), StoreError> {
        self.conferir_gerencia(actor)?;
        match actor {
            Actor::LocalUser => return Err(StoreError::NotAllowed("só administrador cadastra usuários")),
            Actor::LocalAdmin if user.level.is_master() && self.has_master() => {
                return Err(StoreError::NotAllowed("a máquina já tem master; só um master adiciona outro"))
            }
            _ => {}
        }
        if self.find(&user.access_id).is_some() {
            return Err(StoreError::AlreadyExists);
        }
        self.users.push(user);
        Ok(())
    }

    pub fn update_user(&mut self, actor: &Actor, user: User) -> Result<(), StoreError> {
        self.conferir_gerencia(actor)?;
        let idx = self.position(&user.access_id).ok_or(StoreError::NotFound)?;
        match actor {
            Actor::LocalUser => return Err(StoreError::NotAllowed("só administrador altera usuários")),
            Actor::LocalAdmin => {
                if self.users[idx].level.is_master() {
                    return Err(StoreError::NotAllowed("master só é alterado por um master conectado"));
                }
                if user.level.is_master() && self.has_master() {
                    return Err(StoreError::NotAllowed("a máquina já tem master; só um master promove outro"));
                }
            }
            Actor::RemoteMaster(_) | Actor::Gerenciador => {}
        }
        let last_seen = self.users[idx].last_seen;
        self.users[idx] = User { last_seen, ..user };
        Ok(())
    }

    pub fn remove_user(&mut self, actor: &Actor, id: &AccessId) -> Result<User, StoreError> {
        self.conferir_gerencia(actor)?;
        let idx = self.position(id).ok_or(StoreError::NotFound)?;
        match actor {
            Actor::LocalUser => return Err(StoreError::NotAllowed("só administrador remove usuários")),
            Actor::LocalAdmin if self.users[idx].level.is_master() => {
                return Err(StoreError::NotAllowed("master só é removido por um master conectado"))
            }
            _ => {}
        }
        Ok(self.users.remove(idx))
    }

    pub fn set_config(&mut self, actor: &Actor, config: HostConfig) -> Result<(), StoreError> {
        self.conferir_gerencia(actor)?;
        if *actor == Actor::LocalUser {
            return Err(StoreError::NotAllowed("só administrador altera a configuração"));
        }
        self.config = config;
        Ok(())
    }

    pub fn touch(&mut self, id: &AccessId, now: u64) {
        if let Some(i) = self.position(id) {
            self.users[i].last_seen = now;
        }
    }

    pub fn log(&mut self, now: u64, who: &str, text: impl Into<String>) {
        self.log.push(LogEntry { time: now, access_id: who.to_string(), text: text.into() });
        if self.log.len() > LOG_LIMIT {
            let drop = self.log.len() - LOG_LIMIT;
            self.log.drain(..drop);
        }
    }
}

// ---------------------------------------------------------------------------
// Persistência assinada
// ---------------------------------------------------------------------------

/// Onde os bytes ficam.
pub trait Storage {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError>;
    fn save(&self, bytes: &[u8]) -> Result<(), StoreError>;
}

/// Arquivo com troca atômica (grava `.tmp` e renomeia).
pub struct FileStorage {
    pub path: std::path::PathBuf,
}

impl Storage for FileStorage {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError> {
        match std::fs::read(&self.path) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(StoreError::Io(e.to_string())),
        }
    }

    fn save(&self, bytes: &[u8]) -> Result<(), StoreError> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| StoreError::Io(e.to_string()))?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, bytes).map_err(|e| StoreError::Io(e.to_string()))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| StoreError::Io(e.to_string()))
    }
}

/// Só lê: o serviço da tela de login do Linux roda como root e lê os cadastros
/// do usuário sem gravar (um arquivo gravado por root na pasta dele não
/// abriria mais para o agente). Gravar é recusado.
pub struct ReadOnly<S: Storage>(pub S);

impl<S: Storage> Storage for ReadOnly<S> {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError> {
        self.0.load()
    }

    fn save(&self, _bytes: &[u8]) -> Result<(), StoreError> {
        Err(StoreError::Io("na tela de login os cadastros só podem ser lidos (entre na sessão para mudar)".into()))
    }
}

/// Memória (testes).
#[derive(Default)]
pub struct MemStorage(pub std::sync::Mutex<Option<Vec<u8>>>);

impl Storage for MemStorage {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn save(&self, bytes: &[u8]) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = Some(bytes.to_vec());
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    data: String,
    mac: String,
}

/// [`StoreData`] em JSON + HMAC-SHA256 com o segredo da máquina.
pub struct SignedFile<S: Storage> {
    storage: S,
    secret: Vec<u8>,
}

impl<S: Storage> SignedFile<S> {
    pub fn new(storage: S, secret: Vec<u8>) -> Self {
        Self { storage, secret }
    }

    fn mac(&self, data: &str) -> String {
        let mut m = Hmac::<Sha256>::new_from_slice(&self.secret).expect("HMAC aceita qualquer chave");
        m.update(data.as_bytes());
        m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Lê; sem arquivo = estado inicial. Assinatura errada = [`StoreError::Tampered`].
    pub fn load(&self) -> Result<StoreData, StoreError> {
        let Some(bytes) = self.storage.load()? else { return Ok(StoreData::default()) };
        let env: Envelope = serde_json::from_slice(&bytes).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        if self.mac(&env.data) != env.mac {
            return Err(StoreError::Tampered);
        }
        serde_json::from_str(&env.data).map_err(|e| StoreError::Corrupt(e.to_string()))
    }

    pub fn save(&self, data: &StoreData) -> Result<(), StoreError> {
        let json = serde_json::to_string(data).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        let env = Envelope { mac: self.mac(&json), data: json };
        let bytes = serde_json::to_vec_pretty(&env).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        self.storage.save(&bytes)
    }

    /// Lê, altera e grava.
    pub fn update<T>(&self, f: impl FnOnce(&mut StoreData) -> Result<T, StoreError>) -> Result<T, StoreError> {
        let mut data = self.load()?;
        let out = f(&mut data)?;
        self.save(&data)?;
        Ok(out)
    }
}

impl<S: Storage> Storage for &S {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError> {
        (**self).load()
    }
    fn save(&self, bytes: &[u8]) -> Result<(), StoreError> {
        (**self).save(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> AccessId {
        AccessId::of_cert(&[n])
    }

    fn master(n: u8) -> User {
        User::new(id(n), "master", Level::Master)
    }

    fn user(n: u8) -> User {
        User::new(id(n), "user", Level::FullControl)
    }

    #[test]
    fn local_user_cannot_change_anything() {
        let mut s = StoreData::default();
        assert!(matches!(s.add_user(&Actor::LocalUser, user(1)), Err(StoreError::NotAllowed(_))));
        assert!(s.set_config(&Actor::LocalUser, HostConfig::default()).is_err());
    }

    #[test]
    fn local_admin_adds_first_master_only_while_there_is_none() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        assert!(s.has_master());
        assert!(matches!(s.add_user(&Actor::LocalAdmin, master(2)), Err(StoreError::NotAllowed(_))));
        // Usuário comum continua liberado pro admin local.
        s.add_user(&Actor::LocalAdmin, user(3)).unwrap();
    }

    #[test]
    fn local_admin_cannot_remove_or_demote_master() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        assert!(matches!(s.remove_user(&Actor::LocalAdmin, &id(1)), Err(StoreError::NotAllowed(_))));
        let demoted = User { level: Level::View, ..master(1) };
        assert!(matches!(s.update_user(&Actor::LocalAdmin, demoted), Err(StoreError::NotAllowed(_))));
        assert!(s.has_master());
    }

    #[test]
    fn local_admin_cannot_promote_when_master_exists() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        s.add_user(&Actor::LocalAdmin, user(2)).unwrap();
        let promoted = User { level: Level::Master, ..user(2) };
        assert!(s.update_user(&Actor::LocalAdmin, promoted).is_err());
    }

    #[test]
    fn remote_master_manages_everything_including_other_masters() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        let m = Actor::RemoteMaster(id(1));
        s.add_user(&m, master(2)).unwrap();
        s.add_user(&m, user(3)).unwrap();
        s.remove_user(&m, &id(2)).unwrap();
        s.update_user(&m, User { level: Level::View, ..user(3) }).unwrap();
        assert_eq!(s.find(&id(3)).unwrap().level, Level::View);
    }

    #[test]
    fn last_master_removing_himself_returns_to_no_master() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        s.remove_user(&Actor::RemoteMaster(id(1)), &id(1)).unwrap();
        assert!(!s.has_master());
        // Admin local pode cadastrar outro.
        s.add_user(&Actor::LocalAdmin, master(9)).unwrap();
    }

    #[test]
    fn duplicates_and_missing_users() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, user(1)).unwrap();
        assert_eq!(s.add_user(&Actor::LocalAdmin, user(1)), Err(StoreError::AlreadyExists));
        assert_eq!(s.remove_user(&Actor::LocalAdmin, &id(7)).unwrap_err(), StoreError::NotFound);
    }

    #[test]
    fn effective_perms_never_give_admin_to_non_master() {
        let u = User { perms: Perms::ALL, ..user(1) };
        assert!(!u.effective_perms().contains(Perms::ADMIN));
        let m = User { perms: Perms::VIEW, ..master(2) };
        assert_eq!(m.effective_perms(), Perms::ALL);
    }

    #[test]
    fn update_keeps_last_seen() {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, user(1)).unwrap();
        s.touch(&id(1), 1234);
        s.update_user(&Actor::LocalAdmin, User { name: "novo".into(), ..user(1) }).unwrap();
        assert_eq!(s.find(&id(1)).unwrap().last_seen, 1234);
    }

    #[test]
    fn log_is_capped() {
        let mut s = StoreData::default();
        for i in 0..(LOG_LIMIT + 10) {
            s.log(i as u64, "x", "linha");
        }
        assert_eq!(s.log.len(), LOG_LIMIT);
        assert_eq!(s.log[0].time, 10);
    }

    // --- Máquina gerenciada ---

    const SENHA: &str = "senha do gerente";

    fn entrada(n: u8, nivel: Level, quando: gerencia::Horario) -> gerencia::Entrada {
        gerencia::Entrada { viewer: id(n), nome: format!("p{n}"), nivel, confirmar: false, quando }
    }

    fn politica(numero: u64, entradas: Vec<gerencia::Entrada>) -> Politica {
        Politica { numero, entradas, grupos: vec![], config: HostConfig::default(), senha_saida: gerencia::hash_leve(SENHA) }
    }

    fn gerenciada() -> StoreData {
        let mut s = StoreData::default();
        s.add_user(&Actor::LocalAdmin, master(1)).unwrap();
        let g = Gerenciador { nome: "Central".into(), endereco: "10.0.0.1:47900".into(), chave: id(200) };
        s.entrar_no_gerenciamento(&Actor::LocalAdmin, g, politica(1, vec![entrada(2, Level::FullControl, gerencia::Horario::sempre())]), 100).unwrap();
        s
    }

    /// Segunda, `h` horas.
    fn seg(h: u16) -> gerencia::Agora {
        gerencia::Agora { unix: 1_000_000 + h as u64 * 3600, dia: 0, minuto: h * 60, segundo: 0 }
    }

    #[test]
    fn entering_management_replaces_the_local_users_with_the_policy() {
        let s = gerenciada();
        assert!(s.gerenciada());
        assert!(s.users.is_empty(), "os usuários locais deixam de valer");
        let v = s.vigente(&seg(10));
        assert!(v.find(&id(1)).is_none());
        assert_eq!(v.find(&id(2)).unwrap().level, Level::FullControl);
        let g = s.gerencia.as_ref().unwrap();
        assert_eq!((g.desde, g.ultimo_contato, g.politica), (100, 100, 1));
    }

    #[test]
    fn only_someone_on_this_machine_enters_and_only_once() {
        let g = || Gerenciador { nome: "C".into(), endereco: "x:1".into(), chave: id(200) };
        for actor in [Actor::RemoteMaster(id(1)), Actor::Gerenciador] {
            let mut s = StoreData::default();
            assert!(matches!(s.entrar_no_gerenciamento(&actor, g(), politica(1, vec![]), 0), Err(StoreError::NotAllowed(_))));
        }
        StoreData::default().entrar_no_gerenciamento(&Actor::LocalUser, g(), politica(1, vec![]), 0).unwrap();
        let mut s = gerenciada();
        assert!(matches!(s.entrar_no_gerenciamento(&Actor::LocalAdmin, g(), politica(9, vec![]), 0), Err(StoreError::NotAllowed(_))));
    }

    #[test]
    fn outside_the_schedule_the_viewer_is_blocked_with_the_reason() {
        let mut s = gerenciada();
        let comercial = gerencia::Horario { dias: 0b11111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 };
        s.aplicar_politica(&Actor::Gerenciador, politica(2, vec![entrada(3, Level::View, comercial)]), 0).unwrap();
        assert!(s.vigente(&seg(9)).find(&id(3)).is_some());
        let noite = s.vigente(&seg(20));
        assert!(noite.find(&id(3)).is_none());
        assert!(noite.bloqueio(&id(3)).unwrap().contains("fora do horário"));
        assert!(noite.bloqueio(&id(9)).is_none());
        // Numa máquina que não é gerenciada, a vista é o próprio store.
        let mut livre = StoreData::default();
        livre.add_user(&Actor::LocalAdmin, user(4)).unwrap();
        assert_eq!(livre.vigente(&seg(20)), livre);
    }

    #[test]
    fn domain_groups_come_from_the_policy_in_their_hours() {
        let mut s = gerenciada();
        let comercial = gerencia::Horario { dias: 0b11111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 };
        let mut p = politica(2, vec![]);
        p.grupos = vec![
            gerencia::EntradaGrupo { grupo: "EMPRESA\\Suporte".into(), nivel: Level::FullControl, confirmar: true, quando: comercial },
            gerencia::EntradaGrupo { grupo: "EMPRESA\\TI".into(), nivel: Level::Master, confirmar: false, quando: gerencia::Horario::sempre() },
        ];
        s.aplicar_politica(&Actor::Gerenciador, p, 0).unwrap();
        let dia = s.dominio_gerenciado(&seg(9)).unwrap();
        assert_eq!((dia.controle_total.len(), dia.master.len(), dia.pedir_confirmacao), (1, 1, true));
        let noite = s.dominio_gerenciado(&seg(20)).unwrap();
        assert_eq!((noite.controle_total.len(), noite.master.len(), noite.pedir_confirmacao), (0, 1, false));
        assert!(StoreData::default().dominio_gerenciado(&seg(9)).is_none());
        let mostrados = s.usuarios_para_mostrar();
        assert!(mostrados.iter().any(|u| u.name.starts_with("EMPRESA\\Suporte (seg–sex")));
    }

    #[test]
    fn a_managed_machine_is_changed_only_by_the_manager() {
        let mut s = gerenciada();
        for actor in [Actor::LocalUser, Actor::LocalAdmin, Actor::RemoteMaster(id(2))] {
            assert_eq!(s.add_user(&actor, user(3)), Err(StoreError::NotAllowed(GERENCIADA)));
            assert_eq!(s.update_user(&actor, User { level: Level::View, ..user(2) }), Err(StoreError::NotAllowed(GERENCIADA)));
            assert_eq!(s.remove_user(&actor, &id(2)).unwrap_err(), StoreError::NotAllowed(GERENCIADA));
            assert_eq!(s.set_config(&actor, HostConfig::default()), Err(StoreError::NotAllowed(GERENCIADA)));
        }
        s.add_user(&Actor::Gerenciador, master(3)).unwrap();
        s.remove_user(&Actor::Gerenciador, &id(3)).unwrap();
        s.set_config(&Actor::Gerenciador, HostConfig { allow_files: false, ..HostConfig::default() }).unwrap();
    }

    #[test]
    fn the_manager_changes_nothing_on_an_unmanaged_machine() {
        let mut s = StoreData::default();
        assert!(matches!(s.add_user(&Actor::Gerenciador, user(1)), Err(StoreError::NotAllowed(_))));
        assert!(matches!(s.aplicar_politica(&Actor::Gerenciador, politica(1, vec![]), 0), Err(StoreError::NotAllowed(_))));
        assert!(matches!(s.sair_do_gerenciamento(&Actor::Gerenciador, None, 0), Err(StoreError::NotAllowed(_))));
    }

    #[test]
    fn a_new_policy_must_have_a_bigger_number() {
        let mut s = gerenciada();
        assert_eq!(s.aplicar_politica(&Actor::Gerenciador, politica(1, vec![]), 200), Err(StoreError::StalePolicy));
        assert!(matches!(s.aplicar_politica(&Actor::LocalAdmin, politica(2, vec![]), 200), Err(StoreError::NotAllowed(_))));
        s.aplicar_politica(&Actor::Gerenciador, politica(2, vec![entrada(4, Level::View, gerencia::Horario::sempre())]), 200).unwrap();
        let v = s.vigente(&seg(10));
        assert!(v.find(&id(2)).is_none() && v.find(&id(4)).is_some());
        let g = s.gerencia.as_ref().unwrap();
        assert_eq!((g.politica, g.ultimo_contato), (2, 200));
    }

    #[test]
    fn the_local_admin_leaves_with_the_password_and_nothing_is_inherited() {
        let mut s = gerenciada();
        s.invite.enable(Level::View, false, 100);
        s.sair_do_gerenciamento(&Actor::LocalAdmin, Some(SENHA), 300).unwrap();
        assert!(!s.gerenciada());
        assert!(s.users.is_empty());
        assert!(!s.invite.enabled);
        assert_eq!(s.aviso_de_saida.as_ref().unwrap().nome, "Central", "o gerenciador fica sabendo depois");
        // De volta ao modo de sempre: o admin local configura de novo.
        s.add_user(&Actor::LocalAdmin, master(5)).unwrap();
    }

    #[test]
    fn a_wrong_password_counts_and_then_waits() {
        let mut s = gerenciada();
        assert_eq!(s.sair_do_gerenciamento(&Actor::LocalAdmin, None, 300), Err(StoreError::WrongPassword));
        for _ in 1..gerencia::TENTATIVAS_LIVRES {
            assert_eq!(s.sair_do_gerenciamento(&Actor::LocalAdmin, Some("errada"), 300), Err(StoreError::WrongPassword));
        }
        // Nem a senha certa passa durante a espera.
        assert_eq!(s.sair_do_gerenciamento(&Actor::LocalAdmin, Some(SENHA), 300), Err(StoreError::TooManyAttempts(gerencia::ESPERA_INICIAL)));
        assert!(s.gerenciada());
        s.sair_do_gerenciamento(&Actor::LocalAdmin, Some(SENHA), 300 + gerencia::ESPERA_INICIAL).unwrap();
    }

    #[test]
    fn the_manager_removes_without_password_but_a_remote_master_cannot() {
        let mut s = gerenciada();
        assert!(matches!(s.sair_do_gerenciamento(&Actor::RemoteMaster(id(2)), Some(SENHA), 0), Err(StoreError::NotAllowed(_))));
        s.sair_do_gerenciamento(&Actor::Gerenciador, None, 0).unwrap();
        assert!(!s.gerenciada() && s.users.is_empty());
        assert!(s.aviso_de_saida.is_none(), "foi o próprio gerenciador");
        // O usuário local também sai, com a senha.
        let mut s = gerenciada();
        assert_eq!(s.sair_do_gerenciamento(&Actor::LocalUser, Some("errada"), 0), Err(StoreError::WrongPassword));
        s.sair_do_gerenciamento(&Actor::LocalUser, Some(SENHA), 0).unwrap();
    }

    #[test]
    fn an_old_store_without_management_still_loads() {
        let json = serde_json::to_string(&StoreData::default()).unwrap().replace(",\"gerencia\":null", "");
        assert!(!json.contains("gerencia"));
        let s: StoreData = serde_json::from_str(&json).unwrap();
        assert!(!s.gerenciada());
    }

    #[test]
    fn signed_file_roundtrip_and_tamper_detection() {
        let f = SignedFile::new(MemStorage::default(), b"segredo".to_vec());
        assert_eq!(f.load().unwrap(), StoreData::default());
        f.update(|d| d.add_user(&Actor::LocalAdmin, master(1))).unwrap();
        assert!(f.load().unwrap().has_master());

        // Alguém troca o nível no arquivo à mão.
        let raw = String::from_utf8(f.storage.load().unwrap().unwrap()).unwrap();
        let edited = raw.replace("Master", "View");
        f.storage.save(edited.as_bytes()).unwrap();
        assert_eq!(f.load().unwrap_err(), StoreError::Tampered);
    }

    #[test]
    fn signed_file_with_other_secret_is_rejected() {
        let storage = MemStorage::default();
        SignedFile::new(&storage, b"a".to_vec()).save(&StoreData::default()).unwrap();
        assert_eq!(SignedFile::new(&storage, b"b".to_vec()).load().unwrap_err(), StoreError::Tampered);
    }

    #[test]
    fn file_storage_roundtrip() {
        let dir = std::env::temp_dir().join(format!("reflex-store-{}", std::process::id()));
        let f = SignedFile::new(FileStorage { path: dir.join("store.json") }, b"k".to_vec());
        f.update(|d| d.add_user(&Actor::LocalAdmin, user(5))).unwrap();
        assert!(f.load().unwrap().find(&id(5)).is_some());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn read_only_storage_reads_the_same_file_and_refuses_to_write() {
        let dir = std::env::temp_dir().join(format!("reflex-store-ro-{}", std::process::id()));
        let path = dir.join("store.json");
        SignedFile::new(FileStorage { path: path.clone() }, b"k".to_vec()).update(|d| d.add_user(&Actor::LocalAdmin, user(6))).unwrap();
        let ro = SignedFile::new(ReadOnly(FileStorage { path: path.clone() }), b"k".to_vec());
        assert!(ro.load().unwrap().find(&id(6)).is_some());
        assert!(ro.update(|d| d.add_user(&Actor::LocalAdmin, user(7))).is_err());
        assert!(ro.load().unwrap().find(&id(7)).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
