//! A máquina gerenciada (docs/gerenciamento.md): o gerenciador que manda
//! nela, a política que ele mandou, os horários e a senha para sair.
//!
//! Numa máquina gerenciada só o gerenciador altera o store; o admin local só
//! pode **sair**, com a senha do gerenciador. O host guarda só o hash da senha
//! (Argon2id), que vem na política, e confere localmente: a saída funciona com
//! o gerenciador fora do ar. As tentativas erradas esperam cada vez mais.
//!
//! A política traz as entradas (quem, com que nível, em que horário) e o host
//! decide sozinho, pelo relógio dele: [`Horario::vale`] e [`Horario::termina`]
//! são puras, com a hora local em [`Agora`].

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};

use crate::auth::identity::AccessId;
use crate::proto::msg::{GerenciaInfo, HostConfig};
use crate::proto::perms::Level;

/// Os dias, de segunda (bit 0) a domingo (bit 6).
pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
pub const TODOS_OS_DIAS: u8 = 0x7f;
/// Minutos num dia.
pub const DIA_INTEIRO: u16 = 24 * 60;

/// A hora local: o instante (Unix) e o que ele é no relógio desta máquina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agora {
    pub unix: u64,
    /// 0 = segunda … 6 = domingo.
    pub dia: u8,
    /// Minutos desde a meia-noite.
    pub minuto: u16,
    /// Segundos dentro do minuto.
    pub segundo: u8,
}

impl Agora {
    /// O relógio desta máquina.
    pub fn local() -> Self {
        use chrono::{Datelike, Timelike};
        let t = chrono::Local::now();
        Agora {
            unix: t.timestamp().max(0) as u64,
            dia: t.weekday().num_days_from_monday() as u8,
            minuto: (t.hour() * 60 + t.minute()) as u16,
            segundo: t.second().min(59) as u8,
        }
    }

    /// `minutos` depois, no começo do minuto (o dia vira junto). Pura.
    pub fn depois(&self, minutos: u64) -> Self {
        let total = self.minuto as u64 + minutos;
        Agora {
            unix: self.unix - self.segundo as u64 + minutos * 60,
            dia: ((self.dia as u64 + total / DIA_INTEIRO as u64) % 7) as u8,
            minuto: (total % DIA_INTEIRO as u64) as u16,
            segundo: 0,
        }
    }
}

/// Quando uma regra vale: dias da semana, uma faixa de horas (que pode passar
/// da meia-noite: 22:00–06:00) e, se quiser, de/até uma data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Horario {
    /// Bit 0 = segunda … bit 6 = domingo.
    pub dias: u8,
    /// Minutos desde a meia-noite; `fim` 1440 = até o fim do dia.
    pub inicio: u16,
    pub fim: u16,
    /// Unix (s); 0 = sem limite.
    pub de: u64,
    pub ate: u64,
}

impl Default for Horario {
    fn default() -> Self {
        Self::sempre()
    }
}

impl Horario {
    pub const fn sempre() -> Self {
        Horario { dias: TODOS_OS_DIAS, inicio: 0, fim: DIA_INTEIRO, de: 0, ate: 0 }
    }

    pub fn e_sempre(&self) -> bool {
        self.dias & TODOS_OS_DIAS == TODOS_OS_DIAS && self.inicio == 0 && self.fim >= DIA_INTEIRO && self.de == 0 && self.ate == 0
    }

    fn dia(&self, d: u8) -> bool {
        self.dias & (1 << (d % 7)) != 0
    }

    /// Na faixa de horas deste dia da semana (sem as datas).
    fn na_faixa(&self, a: &Agora) -> bool {
        if self.inicio < self.fim {
            self.dia(a.dia) && a.minuto >= self.inicio && a.minuto < self.fim
        } else {
            // Passa da meia-noite: o começo é do dia, o resto é do dia anterior.
            (self.dia(a.dia) && a.minuto >= self.inicio) || (self.dia((a.dia + 6) % 7) && a.minuto < self.fim)
        }
    }

    /// Vale agora? Pura.
    pub fn vale(&self, a: &Agora) -> bool {
        if (self.de > 0 && a.unix < self.de) || (self.ate > 0 && a.unix >= self.ate) {
            return false;
        }
        self.na_faixa(a)
    }

    /// Quando deixa de valer (Unix), contando de agora, que vale; `None` se
    /// não termina. Anda de minuto em minuto por até 8 dias. Pura.
    pub fn termina(&self, a: &Agora) -> Option<u64> {
        let faixa = (1..=8 * DIA_INTEIRO as u64).map(|m| a.depois(m)).find(|d| !self.na_faixa(d)).map(|d| d.unix);
        let ate = (self.ate > 0).then_some(self.ate);
        match (faixa, ate) {
            (Some(f), Some(t)) => Some(f.min(t)),
            (f, t) => f.or(t),
        }
    }

    /// Os dias em texto: "todos os dias", "seg–sex", "seg, qua, sex". Pura.
    pub fn texto_dias(&self) -> String {
        let d = self.dias & TODOS_OS_DIAS;
        if d == TODOS_OS_DIAS {
            return "todos os dias".into();
        }
        let ligados: Vec<usize> = (0..7).filter(|i| d & (1 << i) != 0).collect();
        let seguidos = ligados.windows(2).all(|w| w[1] == w[0] + 1);
        match ligados.as_slice() {
            [] => "nenhum dia".into(),
            [um] => DIAS[*um].into(),
            [a, .., b] if seguidos && ligados.len() > 2 => format!("{}–{}", DIAS[*a], DIAS[*b]),
            _ => ligados.iter().map(|i| DIAS[*i]).collect::<Vec<_>>().join(", "),
        }
    }

    /// O horário em texto ("seg–sex, 08:00–18:00, até 10/12/2026"); as datas
    /// por `data`. Pura (dado `data`).
    pub fn descrever(&self, data: impl Fn(u64) -> String) -> String {
        if self.e_sempre() {
            return "sempre".into();
        }
        let mut partes = vec![self.texto_dias()];
        if !(self.inicio == 0 && self.fim >= DIA_INTEIRO) {
            partes.push(format!("{}–{}", hora(self.inicio), hora(self.fim)));
        }
        if self.de > 0 {
            partes.push(format!("de {}", data(self.de)));
        }
        if self.ate > 0 {
            partes.push(format!("até {}", data(self.ate)));
        }
        partes.join(", ")
    }

    /// Confere o que o gerente digitou. Pura.
    pub fn validar(&self) -> Result<(), String> {
        if self.dias & TODOS_OS_DIAS == 0 {
            return Err("escolha pelo menos um dia".into());
        }
        if self.inicio >= DIA_INTEIRO || self.fim > DIA_INTEIRO || self.inicio == self.fim {
            return Err("a faixa de horas está vazia ou fora do dia".into());
        }
        if self.de > 0 && self.ate > 0 && self.ate <= self.de {
            return Err("a data final é antes da inicial".into());
        }
        Ok(())
    }
}

/// `08:00`. Pura.
pub fn hora(minutos: u16) -> String {
    format!("{:02}:{:02}", minutos / 60, minutos % 60)
}

/// Lê `8`, `8:30`, `08:30` ou `24:00` como minutos do dia. Pura.
pub fn ler_hora(texto: &str) -> Option<u16> {
    let t = texto.trim();
    let (h, m) = t.split_once(':').unwrap_or((t, "0"));
    let (h, m): (u16, u16) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    let total = h.checked_mul(60)?.checked_add(m)?;
    (m < 60 && total <= DIA_INTEIRO).then_some(total)
}

/// Uma pessoa (pelo viewer) que pode entrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrada {
    pub viewer: AccessId,
    pub nome: String,
    pub nivel: Level,
    pub confirmar: bool,
    pub quando: Horario,
}

/// Um grupo do domínio (AD) que pode entrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaGrupo {
    pub grupo: String,
    pub nivel: Level,
    pub confirmar: bool,
    pub quando: Horario,
}

/// Uma entrada valendo agora: o maior nível entre as de `viewer`, com o fim
/// mais distante entre as desse nível. `Err` com o motivo se há entradas mas
/// nenhuma vale agora; `Ok(None)` se não há nenhuma. Pura.
pub fn melhor_entrada<'a>(entradas: &'a [Entrada], viewer: &AccessId, a: &Agora) -> Result<Option<(&'a Entrada, Option<u64>)>, String> {
    let todas: Vec<&Entrada> = entradas.iter().filter(|e| &e.viewer == viewer).collect();
    if todas.is_empty() {
        return Ok(None);
    }
    let valendo: Vec<&Entrada> = todas.iter().copied().filter(|e| e.quando.vale(a)).collect();
    let Some(nivel) = valendo.iter().map(|e| e.nivel).max_by_key(|n| nivel_ordem(*n)) else {
        let quando: Vec<String> = todas.iter().map(|e| e.quando.descrever(data_curta)).collect();
        return Err(format!("fora do horário liberado para você nesta máquina ({})", quando.join("; ")));
    };
    let do_nivel = valendo.into_iter().filter(|e| e.nivel == nivel);
    // O fim mais distante: `None` (não termina) ganha de qualquer data.
    let melhor = do_nivel.map(|e| (e, e.quando.termina(a))).max_by_key(|(_, fim)| fim.unwrap_or(u64::MAX));
    Ok(melhor)
}

/// A ordem dos níveis (o maior ganha). Pura.
pub fn nivel_ordem(n: Level) -> u8 {
    match n {
        Level::View => 1,
        Level::FullControl => 2,
        Level::Master => 3,
    }
}

/// Uma data Unix como `10/12/2026`, no fuso desta máquina.
pub fn data_curta(unix: u64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(unix as i64, 0).single() {
        Some(t) => t.format("%d/%m/%Y").to_string(),
        None => unix.to_string(),
    }
}

/// Lê `10/12/2026` como o começo daquele dia (Unix), no fuso desta máquina.
pub fn ler_data(texto: &str) -> Option<u64> {
    use chrono::TimeZone;
    let d = chrono::NaiveDate::parse_from_str(texto.trim(), "%d/%m/%Y").ok()?;
    let t = chrono::Local.from_local_datetime(&d.and_hms_opt(0, 0, 0)?).earliest()?;
    u64::try_from(t.timestamp()).ok()
}

/// Erros seguidos que não esperam nada.
pub const TENTATIVAS_LIVRES: u32 = 5;
/// A espera depois da última tentativa livre; dobra a cada erro.
pub const ESPERA_INICIAL: u64 = 30;
/// A espera nunca passa disto.
pub const ESPERA_MAXIMA: u64 = 3600;

/// Quem manda na máquina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gerenciador {
    pub nome: String,
    /// `ip:porta` ou `nome:porta`.
    pub endereco: String,
    /// A impressão digital do certificado dele: a prova de quem é.
    pub chave: AccessId,
}

/// O que o gerenciador manda para uma máquina: tudo o que ela precisa para
/// decidir sozinha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Politica {
    /// Cresce a cada política nova; o host recusa um número que não seja maior.
    pub numero: u64,
    pub entradas: Vec<Entrada>,
    /// Os grupos do domínio (no lugar da GPO, numa máquina gerenciada).
    pub grupos: Vec<EntradaGrupo>,
    pub config: HostConfig,
    /// O hash (PHC, Argon2id) da senha do gerenciador.
    pub senha_saida: String,
}

/// As tentativas erradas de sair.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tentativas {
    pub falhas: u32,
    /// Unix (s): até quando a próxima tentativa é recusada.
    pub bloqueado_ate: u64,
}

impl Tentativas {
    /// Quantos segundos faltam para poder tentar de novo.
    pub fn espera(&self, now: u64) -> Option<u64> {
        (self.bloqueado_ate > now).then(|| self.bloqueado_ate - now)
    }

    /// Mais uma errada: da [`TENTATIVAS_LIVRES`]ª em diante, espera
    /// [`ESPERA_INICIAL`], o dobro a cada uma, até [`ESPERA_MAXIMA`].
    pub fn falhou(&mut self, now: u64) {
        self.falhas = self.falhas.saturating_add(1);
        if self.falhas >= TENTATIVAS_LIVRES {
            let dobras = (self.falhas - TENTATIVAS_LIVRES).min(16);
            self.bloqueado_ate = now + (ESPERA_INICIAL << dobras).min(ESPERA_MAXIMA);
        }
    }
}

/// O estado de uma máquina gerenciada, no store assinado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gerencia {
    pub gerenciador: Gerenciador,
    /// Unix (s): quando entrou no gerenciamento.
    pub desde: u64,
    /// Unix (s): a última vez que o gerenciador mandou alguma coisa.
    pub ultimo_contato: u64,
    /// O número da política em vigor.
    pub politica: u64,
    pub senha_saida: String,
    #[serde(default)]
    pub tentativas: Tentativas,
    /// As entradas e os grupos da política em vigor.
    #[serde(default)]
    pub entradas: Vec<Entrada>,
    #[serde(default)]
    pub grupos: Vec<EntradaGrupo>,
    /// Unix (s): até onde o log desta máquina já foi para o gerenciador.
    #[serde(default)]
    pub log_enviado: u64,
}

impl Gerencia {
    pub fn info(&self) -> GerenciaInfo {
        GerenciaInfo {
            nome: self.gerenciador.nome.clone(),
            endereco: self.gerenciador.endereco.clone(),
            desde: self.desde,
            ultimo_contato: self.ultimo_contato,
            politica: self.politica,
        }
    }
}

/// O hash de uma senha nova, com o custo de produção (64 MiB, 3 passadas): é
/// o gerenciador que chama, ao definir a senha.
pub fn hash_da_senha(senha: &str) -> Result<String, String> {
    hash_com_custo(senha, Custo::PRODUCAO)
}

/// O hash (PHC) com um custo dado ([`Custo::LEVE`] nos testes).
pub fn hash_com_custo(senha: &str, custo: Custo) -> Result<String, String> {
    let params = Params::new(custo.memoria_kib, custo.passadas, 1, None).map_err(|e| e.to_string())?;
    hash_com(senha, params)
}

fn hash_com(senha: &str, params: Params) -> Result<String, String> {
    let mut sal = [0u8; 16];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut sal);
    let sal = SaltString::encode_b64(&sal).map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    argon.hash_password(senha.as_bytes(), &sal).map(|h| h.to_string()).map_err(|e| e.to_string())
}

/// A senha confere com o hash (o custo vem do próprio hash). Hash ilegível:
/// não confere.
pub fn senha_confere(hash: &str, senha: &str) -> bool {
    let Ok(hash) = PasswordHash::new(hash) else { return false };
    Argon2::default().verify_password(senha.as_bytes(), &hash).is_ok()
}

/// Um hash barato, para os testes não levarem segundos.
#[cfg(test)]
pub(crate) fn hash_leve(senha: &str) -> String {
    hash_com(senha, Params::new(8, 1, 1, None).unwrap()).unwrap()
}

/// O custo da derivação da senha para o SPAKE2 da entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Custo {
    pub memoria_kib: u32,
    pub passadas: u32,
}

impl Custo {
    pub const PRODUCAO: Custo = Custo { memoria_kib: 64 * 1024, passadas: 3 };
    /// Para os testes.
    pub const LEVE: Custo = Custo { memoria_kib: 8, passadas: 1 };

    /// Um gerenciador não faz esta máquina gastar memória à toa: até 256 MiB
    /// e 10 passadas. Pura.
    pub fn aceitavel(&self) -> bool {
        self.memoria_kib >= 8 && self.memoria_kib <= 256 * 1024 && (1..=10).contains(&self.passadas)
    }
}

/// O segredo da senha para o SPAKE2 (Argon2id com o sal do gerenciador): o
/// gerenciador guarda só este resultado, e a máquina que entra o refaz com a
/// senha digitada.
pub fn derivar(senha: &str, sal: &[u8], custo: Custo) -> Result<[u8; 32], String> {
    let params = Params::new(custo.memoria_kib, custo.passadas, 1, Some(32)).map_err(|e| e.to_string())?;
    let mut out = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(senha.as_bytes(), sal, &mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Tamanho mínimo da senha do gerenciador.
pub const SENHA_MINIMA: usize = 12;

/// Confere uma senha nova do gerenciador. Pura.
pub fn senha_nova_valida(senha: &str, confirmacao: &str) -> Result<(), String> {
    if senha.chars().count() < SENHA_MINIMA {
        return Err(format!("a senha precisa ter pelo menos {SENHA_MINIMA} caracteres"));
    }
    if senha != confirmacao {
        return Err("as duas senhas não são iguais".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_matches_only_itself() {
        let hash = hash_leve("senha do gerente");
        assert!(hash.starts_with("$argon2id$"));
        assert!(senha_confere(&hash, "senha do gerente"));
        assert!(!senha_confere(&hash, "senha do Gerente"));
        assert!(!senha_confere(&hash, ""));
        assert!(!senha_confere("não é um hash", "senha do gerente"));
    }

    #[test]
    fn the_same_password_gets_a_different_salt() {
        assert_ne!(hash_leve("x"), hash_leve("x"));
    }

    #[test]
    fn the_first_mistakes_do_not_wait() {
        let mut t = Tentativas::default();
        for _ in 1..TENTATIVAS_LIVRES {
            t.falhou(100);
            assert_eq!(t.espera(100), None);
        }
        t.falhou(100);
        assert_eq!(t.espera(100), Some(ESPERA_INICIAL));
        assert_eq!(t.espera(100 + ESPERA_INICIAL), None);
    }

    /// Segunda-feira, `hh:mm`, num instante qualquer.
    fn seg(h: u16, m: u16) -> Agora {
        Agora { unix: 1_000_000 + (h as u64 * 60 + m as u64) * 60, dia: 0, minuto: h * 60 + m, segundo: 0 }
    }

    fn comercial() -> Horario {
        Horario { dias: 0b0011111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 }
    }

    #[test]
    fn always_is_always() {
        let s = Horario::sempre();
        assert!(s.e_sempre() && s.vale(&seg(3, 0)) && s.termina(&seg(3, 0)).is_none());
        assert_eq!(s.descrever(|_| String::new()), "sempre");
    }

    #[test]
    fn office_hours_hold_inside_and_end_at_six() {
        let h = comercial();
        assert!(!h.vale(&seg(7, 59)));
        assert!(h.vale(&seg(8, 0)) && h.vale(&seg(17, 59)));
        assert!(!h.vale(&seg(18, 0)));
        let a = seg(17, 0);
        assert_eq!(h.termina(&a), Some(a.unix + 3600));
        // Sábado não.
        assert!(!h.vale(&Agora { dia: 5, ..seg(10, 0) }));
        assert_eq!(h.descrever(|_| String::new()), "seg–sex, 08:00–18:00");
    }

    #[test]
    fn a_night_range_crosses_midnight_from_the_day_it_starts() {
        // Só segunda, 22:00–06:00: vale segunda à noite e terça de madrugada.
        let h = Horario { dias: 0b1, inicio: 22 * 60, fim: 6 * 60, de: 0, ate: 0 };
        assert!(h.vale(&seg(23, 0)));
        assert!(h.vale(&Agora { dia: 1, ..seg(5, 0) }));
        assert!(!h.vale(&Agora { dia: 1, ..seg(23, 0) }));
        assert!(!h.vale(&seg(5, 0)), "segunda de madrugada é a noite de domingo");
        let a = seg(23, 0);
        assert_eq!(h.termina(&a), Some(a.unix + 7 * 3600));
    }

    #[test]
    fn dates_limit_the_rule_and_the_end() {
        let a = seg(10, 0);
        let h = Horario { de: a.unix + 10, ..Horario::sempre() };
        assert!(!h.vale(&a));
        let h = Horario { ate: a.unix + 600, ..Horario::sempre() };
        assert!(h.vale(&a) && h.termina(&a) == Some(a.unix + 600));
        assert!(!h.vale(&Agora { unix: a.unix + 600, ..a }));
        assert_eq!(h.descrever(|_| "10/12".into()), "todos os dias, até 10/12");
    }

    #[test]
    fn days_read_as_ranges_or_lists() {
        let d = |dias| Horario { dias, ..Horario::sempre() }.texto_dias();
        assert_eq!(d(TODOS_OS_DIAS), "todos os dias");
        assert_eq!(d(0b0011111), "seg–sex");
        assert_eq!(d(0b0010101), "seg, qua, sex");
        assert_eq!(d(0b1100000), "sáb, dom");
        assert_eq!(d(0b0000100), "qua");
    }

    #[test]
    fn invalid_schedules_are_refused() {
        assert!(comercial().validar().is_ok());
        assert!(Horario { dias: 0, ..comercial() }.validar().is_err());
        assert!(Horario { inicio: 600, fim: 600, ..comercial() }.validar().is_err());
        assert!(Horario { de: 10, ate: 5, ..comercial() }.validar().is_err());
    }

    #[test]
    fn hours_are_read_leniently() {
        assert_eq!(ler_hora("8"), Some(480));
        assert_eq!(ler_hora(" 08:30 "), Some(510));
        assert_eq!(ler_hora("24:00"), Some(DIA_INTEIRO));
        assert_eq!(ler_hora("24:01"), None);
        assert_eq!(ler_hora("7:60"), None);
        assert_eq!(ler_hora("x"), None);
        assert_eq!(hora(510), "08:30");
    }

    #[test]
    fn dates_go_and_come_back() {
        let t = ler_data("10/12/2026").unwrap();
        assert_eq!(data_curta(t), "10/12/2026");
        assert!(ler_data("2026-12-10").is_none());
    }

    #[test]
    fn the_highest_level_valid_now_wins() {
        let v = AccessId::of_cert(&[1]);
        let e = |nivel, quando| Entrada { viewer: v.clone(), nome: "Ana".into(), nivel, confirmar: false, quando };
        let entradas = vec![e(Level::View, Horario::sempre()), e(Level::FullControl, comercial())];
        let (dentro, fim) = melhor_entrada(&entradas, &v, &seg(9, 0)).unwrap().unwrap();
        assert_eq!(dentro.nivel, Level::FullControl);
        assert_eq!(fim, Some(seg(18, 0).unix));
        let (fora, fim) = melhor_entrada(&entradas, &v, &seg(20, 0)).unwrap().unwrap();
        assert_eq!((fora.nivel, fim), (Level::View, None));
        let so_comercial = vec![e(Level::FullControl, comercial())];
        assert!(melhor_entrada(&so_comercial, &v, &seg(20, 0)).unwrap_err().contains("fora do horário"));
        assert!(melhor_entrada(&so_comercial, &AccessId::of_cert(&[9]), &seg(9, 0)).unwrap().is_none());
    }

    #[test]
    fn moving_forward_turns_the_day() {
        let a = Agora { unix: 100, dia: 6, minuto: DIA_INTEIRO - 1, segundo: 30 };
        let b = a.depois(1);
        assert_eq!((b.dia, b.minuto, b.unix), (0, 0, 130));
    }

    #[test]
    fn the_wait_doubles_up_to_the_maximum() {
        let mut t = Tentativas { falhas: TENTATIVAS_LIVRES, bloqueado_ate: 0 };
        t.falhou(0);
        assert_eq!(t.espera(0), Some(2 * ESPERA_INICIAL));
        t.falhou(0);
        assert_eq!(t.espera(0), Some(4 * ESPERA_INICIAL));
        for _ in 0..100 {
            t.falhou(0);
        }
        assert_eq!(t.espera(0), Some(ESPERA_MAXIMA));
    }
}
