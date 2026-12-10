//! O host numa máquina gerenciada: a conta do domínio pelos grupos da
//! política (no lugar da GPO) e o vigia de cada sessão aberta, que avisa
//! antes do fim do horário e fecha a sessão quando o acesso acaba.

use std::sync::Arc;
use std::time::Duration;

use crate::auth::dominio::{Autenticado, DominioHost};
use crate::auth::gerencia::{self, Agora};
use crate::auth::identity::AccessId;
use crate::auth::store::StoreData;
use crate::net::Connection;
use crate::proto::perms::Level;

/// De quanto em quanto tempo o vigia confere a sessão.
pub const VIGIA: Duration = Duration::from_secs(15);
/// Quanto antes do fim do horário o viewer é avisado.
pub const AVISO_ANTES: u64 = 5 * 60;

/// O que fazer com uma sessão aberta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredito {
    /// Continua; `fim`: quando o horário acaba (Unix), se acaba.
    Segue { fim: Option<u64> },
    /// O acesso acabou: fecha, com o motivo.
    Corta(String),
}

const NIVEL_MUDOU: &str = "o seu nível de acesso nesta máquina mudou; conecte de novo";

/// A sessão de `peer` (com `nivel`) ainda vale agora? Só numa máquina
/// gerenciada; quem entrou pelo convite segue como hoje. Pura.
pub fn conferir(store: &StoreData, peer: &AccessId, dominio: Option<&Autenticado>, nivel: Level, via_convite: bool, agora: &Agora) -> Veredito {
    let Some(g) = &store.gerencia else { return Veredito::Segue { fim: None } };
    if via_convite {
        return Veredito::Segue { fim: None };
    }
    let precisa = gerencia::nivel_ordem(nivel);
    if let Some(quem) = dominio {
        let validos: Vec<_> = g.grupos.iter().filter(|e| quem.pertence(&e.grupo) && e.quando.vale(agora)).collect();
        if validos.is_empty() {
            let tem = g.grupos.iter().any(|e| quem.pertence(&e.grupo));
            return Veredito::Corta(if tem { "fora do horário liberado para a sua conta nesta máquina".into() } else { "o gerenciador tirou o acesso da sua conta a esta máquina".into() });
        }
        let suficientes: Vec<_> = validos.into_iter().filter(|e| gerencia::nivel_ordem(e.nivel) >= precisa).collect();
        if suficientes.is_empty() {
            return Veredito::Corta(NIVEL_MUDOU.into());
        }
        let fins: Vec<Option<u64>> = suficientes.iter().map(|e| e.quando.termina(agora)).collect();
        let fim = if fins.contains(&None) { None } else { fins.into_iter().flatten().max() };
        return Veredito::Segue { fim };
    }
    match gerencia::melhor_entrada(&g.entradas, peer, agora) {
        Ok(Some((e, fim))) if gerencia::nivel_ordem(e.nivel) >= precisa => Veredito::Segue { fim },
        Ok(Some(_)) => Veredito::Corta(NIVEL_MUDOU.into()),
        Ok(None) => Veredito::Corta("o gerenciador tirou o seu acesso a esta máquina".into()),
        Err(motivo) => Veredito::Corta(motivo),
    }
}

/// O aviso a mandar agora, se for a hora (e ainda não mandou: `avisado`).
/// Pura.
pub fn aviso_do_fim(fim: Option<u64>, agora: u64, avisado: &mut bool, hora: impl Fn(u64) -> String) -> Option<String> {
    let Some(fim) = fim else {
        *avisado = false;
        return None;
    };
    let falta = fim.saturating_sub(agora);
    if falta > AVISO_ANTES {
        // O horário mudou para mais tarde: avisa de novo quando chegar perto.
        *avisado = false;
        return None;
    }
    if *avisado {
        return None;
    }
    *avisado = true;
    let minutos = falta.div_ceil(60).max(1);
    Some(format!("O seu horário nesta máquina termina às {} (daqui a {minutos} min); a sessão fecha sozinha.", hora(fim)))
}

/// `18:00`, no relógio desta máquina.
pub fn hora_local(unix: u64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(unix as i64, 0).single() {
        Some(t) => t.format("%H:%M").to_string(),
        None => unix.to_string(),
    }
}

/// A conta do domínio que vale nesta conexão: numa máquina gerenciada, os
/// grupos da política em vigor agora (a GPO deixa de valer); fora disso, a
/// GPO (`gpo`).
pub fn dominio_host(store: &StoreData, agora: &Agora, gpo: Option<DominioHost>) -> Option<DominioHost> {
    let Some(politica) = store.dominio_gerenciado(agora) else { return gpo };
    if politica.vazia() {
        return None;
    }
    let (alvo, aceitador) = match gpo {
        Some(d) => (d.alvo, d.aceitador),
        None => (crate::platform::negociar::nome_dns()?, Arc::new(|b: &[u8; 32]| crate::platform::negociar::aceitador(b)) as crate::auth::dominio::NovoAceitador),
    };
    Some(DominioHost { alvo, politica, aceitador })
}

/// O vigia de uma sessão numa máquina gerenciada: a cada [`VIGIA`] lê o store
/// (`carregar`), avisa o viewer (`avisos`) perto do fim do horário e fecha a
/// conexão quando o acesso acaba. Termina com a sessão (quem chama aborta).
pub async fn vigiar(
    carregar: impl Fn() -> Option<StoreData>,
    peer: AccessId,
    dominio: Option<Autenticado>,
    nivel: Level,
    via_convite: bool,
    avisos: tokio::sync::mpsc::UnboundedSender<String>,
    conn: Arc<dyn Connection>,
) {
    let mut avisado = false;
    loop {
        tokio::time::sleep(VIGIA).await;
        let Some(store) = carregar() else { continue };
        let agora = Agora::local();
        match conferir(&store, &peer, dominio.as_ref(), nivel, via_convite, &agora) {
            Veredito::Segue { fim } => {
                if let Some(texto) = aviso_do_fim(fim, agora.unix, &mut avisado, hora_local) {
                    if avisos.send(texto).is_err() {
                        return;
                    }
                }
            }
            Veredito::Corta(motivo) => {
                log::info!("sessão de {peer} fechada pelo gerenciamento: {motivo}");
                let _ = avisos.send(format!("A sessão vai fechar: {motivo}."));
                // Dá tempo do aviso chegar antes de fechar.
                tokio::time::sleep(Duration::from_secs(2)).await;
                conn.close(&motivo);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::gerencia::{Entrada, EntradaGrupo, Gerencia, Gerenciador, Horario};

    fn id(n: u8) -> AccessId {
        AccessId::of_cert(&[n])
    }

    fn seg(h: u16) -> Agora {
        Agora { unix: 1_000_000 + h as u64 * 3600, dia: 0, minuto: h * 60, segundo: 0 }
    }

    fn comercial() -> Horario {
        Horario { dias: 0b11111, inicio: 8 * 60, fim: 18 * 60, de: 0, ate: 0 }
    }

    fn gerenciada(entradas: Vec<Entrada>, grupos: Vec<EntradaGrupo>) -> StoreData {
        StoreData {
            gerencia: Some(Gerencia {
                gerenciador: Gerenciador { nome: "C".into(), endereco: "x:1".into(), chave: id(200) },
                desde: 0,
                ultimo_contato: 0,
                politica: 1,
                senha_saida: String::new(),
                tentativas: Default::default(),
                entradas,
                grupos,
                log_enviado: 0,
            }),
            ..StoreData::default()
        }
    }

    fn ana(nivel: Level, quando: Horario) -> Entrada {
        Entrada { viewer: id(1), nome: "Ana".into(), nivel, confirmar: false, quando }
    }

    #[test]
    fn unmanaged_and_invited_sessions_are_left_alone() {
        assert_eq!(conferir(&StoreData::default(), &id(1), None, Level::Master, false, &seg(3)), Veredito::Segue { fim: None });
        let s = gerenciada(vec![], vec![]);
        assert_eq!(conferir(&s, &id(9), None, Level::View, true, &seg(3)), Veredito::Segue { fim: None });
    }

    #[test]
    fn a_session_follows_the_schedule() {
        let s = gerenciada(vec![ana(Level::FullControl, comercial())], vec![]);
        assert_eq!(conferir(&s, &id(1), None, Level::FullControl, false, &seg(17)), Veredito::Segue { fim: Some(seg(18).unix) });
        let Veredito::Corta(m) = conferir(&s, &id(1), None, Level::FullControl, false, &seg(18)) else { panic!() };
        assert!(m.contains("fora do horário"));
        // Tirado da política.
        let vazia = gerenciada(vec![], vec![]);
        assert!(matches!(conferir(&vazia, &id(1), None, Level::View, false, &seg(9)), Veredito::Corta(_)));
        // O nível baixou: fecha.
        let menor = gerenciada(vec![ana(Level::View, Horario::sempre())], vec![]);
        assert_eq!(conferir(&menor, &id(1), None, Level::FullControl, false, &seg(9)), Veredito::Corta(NIVEL_MUDOU.into()));
    }

    #[test]
    fn domain_sessions_follow_their_groups() {
        let quem = Autenticado { usuario: "EMPRESA\\joao".into(), grupos: vec!["EMPRESA\\Suporte".into()], kerberos: true };
        let g = EntradaGrupo { grupo: "EMPRESA\\Suporte".into(), nivel: Level::FullControl, confirmar: false, quando: comercial() };
        let s = gerenciada(vec![], vec![g]);
        assert_eq!(conferir(&s, &id(5), Some(&quem), Level::FullControl, false, &seg(9)), Veredito::Segue { fim: Some(seg(18).unix) });
        assert!(matches!(conferir(&s, &id(5), Some(&quem), Level::FullControl, false, &seg(19)), Veredito::Corta(m) if m.contains("horário")));
        assert!(matches!(conferir(&s, &id(5), Some(&quem), Level::Master, false, &seg(9)), Veredito::Corta(_)));
    }

    #[test]
    fn the_end_is_announced_once_five_minutes_before() {
        let mut avisado = false;
        let h = |_| "18:00".to_string();
        assert_eq!(aviso_do_fim(Some(1000), 0, &mut avisado, h), None);
        let texto = aviso_do_fim(Some(1000), 1000 - 299, &mut avisado, h).unwrap();
        assert!(texto.contains("18:00") && texto.contains("5 min"));
        assert_eq!(aviso_do_fim(Some(1000), 900, &mut avisado, h), None, "uma vez só");
        // O horário foi esticado: avisa de novo mais tarde.
        assert_eq!(aviso_do_fim(Some(5000), 900, &mut avisado, h), None);
        assert!(aviso_do_fim(Some(5000), 4900, &mut avisado, h).is_some());
        assert_eq!(aviso_do_fim(None, 4900, &mut avisado, h), None);
    }

    #[test]
    fn managed_groups_replace_the_gpo() {
        let fora = StoreData::default();
        assert!(dominio_host(&fora, &seg(9), None).is_none());
        let s = gerenciada(vec![], vec![]);
        assert!(dominio_host(&s, &seg(9), None).is_none(), "sem grupos, nem oferece");
        let g = EntradaGrupo { grupo: "EMPRESA\\TI".into(), nivel: Level::Master, confirmar: false, quando: Horario::sempre() };
        let s = gerenciada(vec![], vec![g]);
        let gpo = DominioHost { alvo: "pc.empresa.local".into(), politica: Default::default(), aceitador: Arc::new(|_: &[u8; 32]| Err("x".to_string())) };
        let d = dominio_host(&s, &seg(9), Some(gpo)).unwrap();
        assert_eq!((d.alvo.as_str(), d.politica.master.len()), ("pc.empresa.local", 1));
    }
}
