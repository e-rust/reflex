//! Uma conexão autenticada (§10.2). Liga o motor de captura aos streams:
//! vídeo (host→viewer), input (viewer→host, injetado se houver permissão),
//! cursor (host→viewer) e controle (troca de codec/monitor, keyframe, ping,
//! estatísticas).
//!
//! O motor roda numa thread (D3D11 não é `Send` entre threads async); a ponte
//! é feita por canais `std::sync::mpsc`, drenados por tarefas tokio.

use std::sync::Arc;

use crate::net::Connection;
use crate::platform::input::{virtual_screen, Injector, Rect};
use crate::proto::codec::{Codec, CodecCap, CodecChoice};
use crate::proto::frame::{read_known, write_msg};
use crate::proto::msg::{AdminRequest, AdminResponse, Chroma, Control, Datagram, Input, Monitor, RemoteSize, SessionConfig, Stats, UniKind};
use crate::proto::perms::Perms;

use crate::host::engine::EngineConfig;
use crate::host::hub::{EngineHub, Feed};

/// O que a sessão precisa pra começar.
pub struct SessionParams {
    pub perms: Perms,
    pub monitors: Vec<Monitor>,
    /// Encoders do host (codec → tem hardware?).
    pub encoders: Vec<crate::proto::codec::CodecCap>,
    /// Decoders que o viewer informou.
    pub decoders: Vec<crate::proto::codec::CodecCap>,
    /// Núcleos lógicos do host (limita o fps do encode por CPU).
    pub cpu_cores: usize,
    /// O host faz cor completa (4:4:4)? Só com o x264 na build do FFmpeg.
    pub full_chroma: bool,
    /// Número da sessão (identifica o viewer na ponte com o usuário).
    pub id: u64,
    /// Clipboard e arquivos do usuário logado (sem ninguém logado: `None`).
    pub user: Option<Arc<crate::host::user_bridge::UserBridge>>,
    /// O motor da máquina, compartilhado com as outras conexões.
    pub hub: Arc<EngineHub>,
    /// Avisos a mandar ao viewer (`Control::Aviso`): o vigia do horário de
    /// uma máquina gerenciada.
    pub avisos: Option<tokio::sync::mpsc::UnboundedReceiver<String>>,
}

/// O próximo aviso; sem canal, nunca.
async fn proximo_aviso(avisos: &mut Option<tokio::sync::mpsc::UnboundedReceiver<String>>) -> Option<String> {
    match avisos {
        Some(rx) => rx.recv().await,
        None => std::future::pending().await,
    }
}

/// Teto de quadros/s do encode por CPU em máquina fraca (1–2 núcleos): o
/// mesmo núcleo codifica e desenha a tela; acima disso tudo fica lento.
pub const WEAK_CPU_MAX_FPS: u8 = 30;

/// fps efetivo: o pedido, limitado em CPU fraca sem encoder de hardware. Pura.
pub fn effective_fps(requested: u8, hw_encode: bool, cpu_cores: usize) -> u8 {
    let fps = requested.clamp(1, 240);
    if !hw_encode && cpu_cores <= 2 {
        fps.min(WEAK_CPU_MAX_FPS)
    } else {
        fps
    }
}

/// Resolve a configuração do motor a partir do pedido do viewer e do que os
/// dois lados suportam. Pura (testada).
pub fn resolve_engine_config(req: &SessionConfig, params: &SessionParams) -> Result<EngineConfig, String> {
    let mut sel = crate::proto::codec::select_codec(req.codec, &params.encoders, &params.decoders).ok_or("nenhum codec em comum")?;
    // Cor completa: o sem perda (é 4:4:4 por natureza), se os dois lados
    // fazem; senão H.264 pelo x264, decodificado em software no viewer
    // (encoders e decoders de placa de vídeo não fazem 4:4:4). Sem nenhum
    // dos dois, fica o 4:2:0 de sempre (com a placa, se houver).
    let lossless = |caps: &[CodecCap]| caps.iter().any(|c| c.codec == Codec::Lossless);
    if req.chroma == Chroma::Yuv444 && lossless(&params.encoders) && lossless(&params.decoders) {
        (sel.codec, sel.hw_encode) = (Codec::Lossless, false);
    } else if req.chroma == Chroma::Yuv444 && params.full_chroma {
        (sel.codec, sel.hw_encode) = (Codec::H264, false);
    }
    let monitor = if params.monitors.iter().any(|m| m.id == req.monitor) { req.monitor } else { params.monitors.first().map(|m| m.id).unwrap_or(0) };
    Ok(EngineConfig {
        monitor,
        codec: sel.codec,
        hw_encode: sel.hw_encode,
        max_fps: effective_fps(req.max_fps, sel.hw_encode, params.cpu_cores),
        bitrate_kbps: req.bitrate_kbps.max(200),
        max_width: req.max_width,
        max_height: req.max_height,
        refine: req.refine,
        chroma: req.chroma,
        desired: match req.remote_size {
            RemoteSize::MatchWindow => req.desired,
            RemoteSize::Keep => None,
        },
        fallback: hybrid_fallback(req, &sel, params),
    })
}

/// Híbrido: o sem perda que o automático escolheu cai pro H.264 quando a banda
/// não comporta (pedido explícito do sem perda fica nele). Pura.
fn hybrid_fallback(req: &SessionConfig, sel: &crate::proto::codec::Selection, params: &SessionParams) -> Option<Codec> {
    let h264 = |caps: &[CodecCap]| caps.iter().any(|c| c.codec == Codec::H264);
    (sel.codec == Codec::Lossless && req.codec == CodecChoice::Auto && h264(&params.encoders) && h264(&params.decoders)).then_some(Codec::H264)
}

/// Monitor escolhido como `Rect` pra traduzir o input. Sumiu (o monitor
/// virtual trocou de lugar com o do Hyper-V, p.ex.): o 1º; sem nenhum, a área
/// de trabalho virtual inteira.
fn monitor_rect(monitors: &[Monitor], id: u32, virt: Rect) -> Rect {
    monitors
        .iter()
        .find(|m| m.id == id)
        .or(monitors.first())
        .map(|m| Rect { x: m.x, y: m.y, w: m.width as i32, h: m.height as i32 })
        .unwrap_or(virt)
}

/// Atende um pedido de administração (§11.5). Só existe pra sessão de master.
pub type AdminFn = Arc<dyn Fn(AdminRequest) -> AdminResponse + Send + Sync>;

/// Resposta a `Control::Admin`: o pedido atendido, ou recusa se a sessão não
/// é de master. Pura (dado o atendente).
pub fn admin_reply(admin: Option<&AdminFn>, id: u32, req: AdminRequest) -> Control {
    let res = match admin {
        Some(handle) => handle(req),
        None => AdminResponse::Err("só um master administra esta máquina".into()),
    };
    Control::AdminReply { id, res }
}

/// As tentativas de senha de todas as conexões deste processo.
static UNLOCK_GUARD: std::sync::Mutex<UnlockGuard> = std::sync::Mutex::new(UnlockGuard { failures: 0, wait_until: None });

/// Quantas senhas erradas seguidas antes de esperar, e quanto.
const UNLOCK_TRIES: u32 = 3;
const UNLOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// As tentativas de senha nesta máquina: depois de [`UNLOCK_TRIES`] erros
/// seguidos, recusa por [`UNLOCK_WAIT`] (o PAM já espera uns segundos a cada
/// erro). Uma só para o processo ([`UNLOCK_GUARD`]): reconectar não zera.
#[derive(Debug, Default)]
pub struct UnlockGuard {
    failures: u32,
    wait_until: Option<std::time::Instant>,
}

impl UnlockGuard {
    /// Pode tentar agora? `Err` com o motivo. Pura (dado `now`).
    pub fn allow(&self, perms: Perms, now: std::time::Instant) -> Result<(), String> {
        if !perms.contains(Perms::SECURE_DESKTOP) {
            return Err("seu acesso a esta máquina não inclui a tela bloqueada".into());
        }
        match self.wait_until {
            Some(t) if now < t => Err(format!("senha errada {UNLOCK_TRIES} vezes: espere {} s", (t - now).as_secs().max(1))),
            _ => Ok(()),
        }
    }

    /// Anota o resultado de uma tentativa.
    pub fn record(&mut self, ok: bool, now: std::time::Instant) {
        if ok {
            *self = Self::default();
            return;
        }
        self.failures += 1;
        if self.failures >= UNLOCK_TRIES {
            self.failures = 0;
            self.wait_until = Some(now + UNLOCK_WAIT);
        }
    }
}

/// Vigia a tela (a cada segundo) e manda cada mudança. Só no Linux: no Windows
/// a tela bloqueada chega no vídeo.
async fn watch_lock(tx: tokio::sync::mpsc::UnboundedSender<crate::platform::lock_state::LockState>) {
    if cfg!(not(target_os = "linux")) {
        return;
    }
    let mut last = None;
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));
    loop {
        tick.tick().await;
        let now = tokio::task::spawn_blocking(crate::platform::lock::state).await.ok().flatten();
        if now.is_some() && now != last {
            if tx.send(now.clone().expect("conferido acima")).is_err() {
                return;
            }
            last = now;
        }
    }
}

/// Roda a sessão até o viewer desconectar ou o controle fechar.
pub async fn serve(conn: Arc<dyn Connection>, mut params: SessionParams, initial: SessionConfig, control: ControlStreams, admin: Option<AdminFn>) -> Result<(), crate::host::HostError> {
    let mut avisos = params.avisos.take();
    let cfg = resolve_engine_config(&initial, &params).map_err(crate::host::HostError::Denied)?;
    // O motor é um só pra todas as conexões: entra na lista de quem assiste.
    let hub = params.hub.clone();
    let (feed, _) = hub.join(params.id, cfg);

    // Vídeo + cursor: o que o motor manda → streams.
    let (report_tx, mut reports) = tokio::sync::mpsc::unbounded_channel::<String>();
    let video_task = tokio::spawn(forward_feed(conn.clone(), feed, report_tx));
    // Input: stream → injeção (se permitido).
    let input_task = tokio::spawn(forward_input(conn.clone(), params.monitors.clone(), hub.clone(), params.perms));

    // Controle: a leitura numa tarefa (uma leitura interrompida no meio
    // perderia bytes do enquadramento); aqui chegam as mensagens do viewer e
    // as que o host quer mandar (cópias no clipboard daqui).
    let ControlStreams { mut write, mut read } = control;
    let (in_tx, mut in_rx) = tokio::sync::mpsc::unbounded_channel::<Control>();
    let reader = tokio::spawn(async move {
        while let Ok(msg) = read_known::<_, Control>(&mut read).await {
            if in_tx.send(msg).is_err() {
                break;
            }
        }
    });
    // Clipboard (§10.7): as cópias daqui chegam por `copies`; os streams que
    // o viewer abre buscam arquivos copiados aqui.
    let clipboard = params.user.clone().filter(|_| params.perms.contains(Perms::CLIPBOARD));
    let (_no_copies, mut copies) = tokio::sync::mpsc::unbounded_channel();
    if let Some(b) = &clipboard {
        copies = b.join(params.id, conn.clone(), params.perms.contains(Perms::FILES));
    }
    let files_task = clipboard.clone().map(|b| tokio::spawn(files_from_user(conn.clone(), b, params.id)));
    // A tela pede senha (Linux): o viewer não a vê, então o host avisa e recebe a senha.
    let (lock_tx, mut lock_rx) = tokio::sync::mpsc::unbounded_channel();
    let lock_task = tokio::spawn(watch_lock(lock_tx));
    loop {
        let msg = tokio::select! {
            Some(st) = lock_rx.recv() => {
                log::info!("sessão {}: tela {}", params.id, if st.locked { "bloqueada" } else { "liberada" });
                let state = Control::LockState { locked: st.locked, user: st.user, login_screen: st.login_screen };
                if write_msg(&mut write, &state).await.is_err() {
                    break;
                }
                continue;
            }
            m = in_rx.recv() => match m {
                Some(m) => m,
                None => break,
            },
            Some(offer) = copies.recv() => {
                if write_msg(&mut write, &Control::ClipboardOffer(offer)).await.is_err() {
                    break;
                }
                continue;
            }
            Some(line) = reports.recv() => {
                if write_msg(&mut write, &Control::HostReport(line)).await.is_err() {
                    break;
                }
                continue;
            }
            Some(texto) = proximo_aviso(&mut avisos) => {
                if write_msg(&mut write, &Control::Aviso { texto }).await.is_err() {
                    break;
                }
                continue;
            }
        };
        match msg {
            Control::Ping { t_ns } => {
                let _ = write_msg(&mut write, &Control::Pong { t_ns, host_ns: crate::media::clock::now_ns() }).await;
            }
            // Cópia no viewer: vai pro clipboard daqui (sem voltar como eco).
            Control::ClipboardOffer(offer) => {
                if let Some(b) = &clipboard {
                    b.remote_copy(params.id, offer);
                }
            }
            Control::RequestKeyframe => hub.request_keyframe(),
            Control::MeasureLossless(on) => hub.measure_lossless(on),
            Control::Stats(_s) => { /* registrado pela camada de cima quando quiser */ }
            Control::SessionConfig(req) => {
                match resolve_engine_config(&req, &params) {
                    Ok(new) => {
                        let eff = hub.request(params.id, new);
                        let _ = write_msg(&mut write, &Control::ConfigApplied { codec: eff.codec, width: eff.max_width, height: eff.max_height }).await;
                    }
                    Err(e) => {
                        let _ = write_msg(&mut write, &Control::ConfigRejected { reason: e }).await;
                    }
                }
            }
            Control::Admin { id, req } => {
                let _ = write_msg(&mut write, &admin_reply(admin.as_ref(), id, req)).await;
            }
            // A senha da tela bloqueada: conferida pelo PAM, fora do laço (espera
            // uns segundos a cada erro). Não vai pro log.
            Control::Unlock { password } => {
                let allowed = UNLOCK_GUARD.lock().map_err(|_| "tentativas envenenadas".to_string()).and_then(|g| g.allow(params.perms, std::time::Instant::now()));
                let reply = match allowed {
                    Err(reason) => Control::UnlockResult { ok: false, reason },
                    Ok(()) => {
                        let result = tokio::task::spawn_blocking(move || crate::platform::lock::unlock(&password)).await.unwrap_or_else(|e| Err(e.to_string()));
                        if let Ok(mut g) = UNLOCK_GUARD.lock() {
                            g.record(result.is_ok(), std::time::Instant::now());
                        }
                        match &result {
                            Ok(()) => log::info!("sessão {}: desbloqueio aceito", params.id),
                            Err(e) => log::warn!("sessão {}: desbloqueio recusado: {e}", params.id),
                        }
                        Control::UnlockResult { ok: result.is_ok(), reason: result.err().unwrap_or_default() }
                    }
                };
                if write_msg(&mut write, &reply).await.is_err() {
                    break;
                }
            }
            Control::Bye { .. } => break,
            _ => {}
        }
    }

    lock_task.abort();
    if let Some(b) = &clipboard {
        b.leave(params.id);
    }
    if let Some(t) = files_task {
        t.abort();
    }
    reader.abort();
    video_task.abort();
    input_task.abort();
    // A última conexão para o motor (espera ele soltar a captura).
    tokio::task::block_in_place(|| hub.leave(params.id));
    Ok(())
}

/// Streams que o viewer abre: pedidos dos arquivos copiados aqui.
async fn files_from_user(conn: Arc<dyn Connection>, bridge: Arc<crate::host::user_bridge::UserBridge>, id: u64) {
    while let Ok((write, read)) = conn.accept_bi().await {
        let bridge = bridge.clone();
        tokio::spawn(async move {
            if let Err(e) = bridge.files_from_user(id, write, read).await {
                log::info!("arquivos pedidos pelo viewer: {e}");
            }
        });
    }
}

/// Streams de controle (bidirecional) já abertos.
pub struct ControlStreams {
    pub write: crate::net::BoxWrite,
    pub read: crate::net::BoxRead,
}

/// Manda o que o motor produz pros streams de vídeo e cursor desta conexão.
async fn forward_feed(conn: Arc<dyn Connection>, mut feed: tokio::sync::mpsc::UnboundedReceiver<Feed>, reports: tokio::sync::mpsc::UnboundedSender<String>) {
    let mut video = match conn.open_uni().await {
        Ok(w) => w,
        Err(_) => return,
    };
    let kind = crate::proto::frame::encode(&UniKind::Video).unwrap_or_default();
    use tokio::io::AsyncWriteExt;
    if video.write_all(&kind).await.is_err() {
        return;
    }
    let mut cursor = conn.open_uni().await.ok();
    if let Some(c) = cursor.as_mut() {
        let k = crate::proto::frame::encode(&UniKind::Cursor).unwrap_or_default();
        let _ = c.write_all(&k).await;
    }

    while let Some(ev) = feed.recv().await {
        match ev {
            // O quadro é de todos; quando esta conexão o solta, conta como enviado por ela.
            Feed::Frame(d) => {
                if write_msg(&mut video, &d.frame).await.is_err() {
                    break;
                }
            }
            Feed::CursorShape(cs) => {
                if let Some(c) = cursor.as_mut() {
                    let _ = write_msg(c, &*cs).await;
                }
            }
            Feed::CursorPos { x, y, visible, shape_id } => {
                let _ = conn.send_datagram(Datagram::cursor(x, y, visible, shape_id).to_bytes());
            }
            Feed::Report(line) => {
                let _ = reports.send(line.to_string());
            }
        }
    }
}

/// Recebe o stream de input e injeta (se `INPUT` estiver nas permissões).
async fn forward_input(conn: Arc<dyn Connection>, monitors: Vec<Monitor>, hub: Arc<EngineHub>, perms: Perms) {
    let mut stream = match conn.accept_uni().await {
        Ok(r) => r,
        Err(_) => return,
    };
    let _kind: Result<UniKind, _> = read_known(&mut stream).await;
    let may_inject = perms.contains(Perms::INPUT);
    // Solta o que ficou pressionado quando a sessão acaba (drop).
    let mut injector = Injector::spawn();
    // Os monitores mudam no meio da sessão (monitor virtual liga/desliga,
    // resolução): relê quando a área de trabalho virtual muda de tamanho.
    let mut monitors = monitors;
    let mut virt = virtual_screen();
    loop {
        let input: Input = match read_known(&mut stream).await {
            Ok(i) => i,
            Err(_) => break,
        };
        if !may_inject {
            continue;
        }
        // O monitor que o motor mostra (outra conexão pode ter trocado).
        let monitor = hub.monitor().unwrap_or(0);
        let now = virtual_screen();
        if now != virt {
            virt = now;
            let fresh = crate::host::screen::monitors();
            if !fresh.is_empty() {
                monitors = fresh;
            }
        }
        let rect = monitor_rect(&monitors, monitor, virt);
        injector.apply(input, rect, virt);
    }
}

/// `Stats` do viewer → medida simples (pra UI do host, se quiser).
pub fn summarize_stats(s: &Stats) -> String {
    format!("{} kbps, rtt {} ms, {} perdidos", s.kbps, s.rtt_us / 1000, s.frames_dropped)
}

/// Codec legível (log/UI).
pub fn codec_label(c: Codec) -> &'static str {
    c.label()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::codec::{Codec, CodecCap};

    fn params() -> SessionParams {
        SessionParams {
            perms: Perms::ALL,
            monitors: vec![
                Monitor { id: 0, name: "p".into(), x: 0, y: 0, width: 1920, height: 1080, primary: true, virtual_display: false },
                Monitor { id: 1, name: "s".into(), x: 1920, y: 0, width: 1280, height: 1024, primary: false, virtual_display: false },
            ],
            encoders: vec![CodecCap { codec: Codec::H264, hw: true }, CodecCap { codec: Codec::Av1, hw: true }],
            decoders: vec![CodecCap { codec: Codec::H264, hw: true }, CodecCap { codec: Codec::Av1, hw: true }],
            cpu_cores: 8,
            full_chroma: true,
            id: 1,
            user: None,
            hub: Arc::default(),
            avisos: None,
        }
    }

    #[test]
    fn only_master_sessions_get_admin_answers() {
        let admin: AdminFn = Arc::new(|_| AdminResponse::Ok);
        assert_eq!(admin_reply(Some(&admin), 7, AdminRequest::ListUsers), Control::AdminReply { id: 7, res: AdminResponse::Ok });
        assert!(matches!(admin_reply(None, 8, AdminRequest::ListUsers), Control::AdminReply { id: 8, res: AdminResponse::Err(_) }));
    }

    #[test]
    fn three_wrong_passwords_wait_and_a_right_one_resets() {
        let t0 = std::time::Instant::now();
        let full = crate::proto::perms::Level::FullControl.default_perms();
        let mut g = UnlockGuard::default();
        for _ in 0..UNLOCK_TRIES - 1 {
            g.record(false, t0);
            assert!(g.allow(full, t0).is_ok());
        }
        g.record(false, t0);
        let err = g.allow(full, t0).unwrap_err();
        assert!(err.contains("espere 30 s"), "{err}");
        assert!(g.allow(full, t0 + UNLOCK_WAIT).is_ok());
        g.record(true, t0 + UNLOCK_WAIT);
        assert_eq!((g.failures, g.wait_until), (0, None));
    }

    #[test]
    fn view_only_cannot_unlock() {
        let view = crate::proto::perms::Level::View.default_perms();
        assert!(UnlockGuard::default().allow(view, std::time::Instant::now()).unwrap_err().contains("tela bloqueada"));
    }

    #[test]
    fn weak_cpu_without_hardware_encoder_is_capped() {
        assert_eq!(effective_fps(60, false, 1), 30);
        assert_eq!(effective_fps(20, false, 2), 20);
        assert_eq!(effective_fps(60, true, 1), 60);
        assert_eq!(effective_fps(60, false, 4), 60);
        assert_eq!(effective_fps(0, false, 1), 1);
    }

    #[test]
    fn auto_picks_best_shared_codec() {
        let req = SessionConfig { codec: CodecChoice::Auto, ..Default::default() };
        let cfg = resolve_engine_config(&req, &params()).unwrap();
        assert_eq!(cfg.codec, Codec::Av1);
        assert!(cfg.hw_encode);
    }

    #[test]
    fn full_chroma_forces_software_h264() {
        let req = SessionConfig { codec: CodecChoice::Auto, chroma: Chroma::Yuv444, ..Default::default() };
        let cfg = resolve_engine_config(&req, &params()).unwrap();
        assert_eq!((cfg.codec, cfg.hw_encode, cfg.chroma), (Codec::H264, false, Chroma::Yuv444));
    }

    #[test]
    fn full_chroma_prefers_lossless_when_both_sides_have_it() {
        let mut p = params();
        p.encoders.push(CodecCap { codec: Codec::Lossless, hw: false });
        p.decoders.push(CodecCap { codec: Codec::Lossless, hw: false });
        let req = SessionConfig { codec: CodecChoice::Auto, chroma: Chroma::Yuv444, ..Default::default() };
        assert_eq!(resolve_engine_config(&req, &p).unwrap().codec, Codec::Lossless);
        // 4:2:0: a placa, como sempre.
        let plain = SessionConfig { codec: CodecChoice::Auto, ..Default::default() };
        assert_eq!(resolve_engine_config(&plain, &p).unwrap().codec, Codec::Av1);
    }

    #[test]
    fn automatic_lossless_can_fall_back_to_h264_but_an_explicit_one_cannot() {
        let mut p = params();
        // Host sem placa (VM): sem perda no automático.
        p.encoders = vec![CodecCap { codec: Codec::H264, hw: false }, CodecCap { codec: Codec::Lossless, hw: false }];
        p.decoders.push(CodecCap { codec: Codec::Lossless, hw: false });
        let auto = resolve_engine_config(&SessionConfig { codec: CodecChoice::Auto, ..Default::default() }, &p).unwrap();
        assert_eq!((auto.codec, auto.fallback), (Codec::Lossless, Some(Codec::H264)));
        let fixed = resolve_engine_config(&SessionConfig { codec: CodecChoice::Fixed(Codec::Lossless), ..Default::default() }, &p).unwrap();
        assert_eq!((fixed.codec, fixed.fallback), (Codec::Lossless, None));
        let video = resolve_engine_config(&SessionConfig { codec: CodecChoice::Fixed(Codec::H264), ..Default::default() }, &p).unwrap();
        assert_eq!(video.fallback, None);
    }

    #[test]
    fn desired_size_only_when_matching_the_window() {
        let want = crate::proto::msg::DesiredDisplay { width: 1500, height: 900, scale_pct: 150 };
        let keep = SessionConfig { desired: Some(want), ..Default::default() };
        assert_eq!(resolve_engine_config(&keep, &params()).unwrap().desired, None);
        let mat = SessionConfig { desired: Some(want), remote_size: RemoteSize::MatchWindow, ..Default::default() };
        assert_eq!(resolve_engine_config(&mat, &params()).unwrap().desired, Some(want));
    }

    #[test]
    fn invalid_monitor_falls_back_to_first() {
        let req = SessionConfig { monitor: 99, ..Default::default() };
        assert_eq!(resolve_engine_config(&req, &params()).unwrap().monitor, 0);
    }

    #[test]
    fn fps_and_bitrate_are_clamped() {
        let req = SessionConfig { max_fps: 0, bitrate_kbps: 1, ..Default::default() };
        let cfg = resolve_engine_config(&req, &params()).unwrap();
        assert_eq!(cfg.max_fps, 1);
        assert_eq!(cfg.bitrate_kbps, 200);
    }

    #[test]
    fn no_shared_codec_is_error() {
        let mut p = params();
        p.decoders = vec![CodecCap { codec: Codec::Hevc, hw: true }];
        let req = SessionConfig::default();
        assert!(resolve_engine_config(&req, &p).is_err());
    }

    #[test]
    fn monitor_rect_uses_offsets() {
        let virt = Rect { x: 0, y: 0, w: 3200, h: 1080 };
        assert_eq!(monitor_rect(&params().monitors, 1, virt), Rect { x: 1920, y: 0, w: 1280, h: 1024 });
        // Monitor que sumiu: o 1º da lista; lista vazia: a área virtual.
        assert_eq!(monitor_rect(&params().monitors, 7, virt), Rect { x: 0, y: 0, w: 1920, h: 1080 });
        assert_eq!(monitor_rect(&[], 0, virt), virt);
    }
}
