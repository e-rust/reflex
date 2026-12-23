//! A janela de vídeo de uma conexão (uma por conexão; [`abrir`] cria). A
//! conexão ([`crate::sessao`]) entrega quadros e cursor e pede [`pintar`]; o
//! resto (entrada, tamanho pedido) está em [`crate::video`].

use std::cell::RefCell;
use std::rc::Rc;

use aylis::prelude::{ComponentId, CursorShape, EventArgs, FrameView, ImageView, KeyEvent, PointerEvent, RectF, Ui, WheelEvent};

use crate::generated::{FrmVideo, FrmVideoComponents};
use crate::sessao::{Abertura, Janela};
use crate::video::geometria::{CursorPick, Rect, cursor_rect, image_rect, premultiply, scaled_to_dpi, window_rect_for};
use crate::video::{CursorImagem, Estado, SHOW_ANYWAY};
use crate::viewer::hosts::ViewScale;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    estado: Option<Rc<RefCell<Estado>>>,
}

/// Como a conexão abre, pinta e titula a janela.
pub const JANELA: Janela = Janela { abrir, pintar, titular };

/// O estado da janela `form` (fora dos handlers dela).
fn estado_de(ui: &Ui, form: ComponentId) -> Option<Rc<RefCell<Estado>>> {
    ui.form_instance::<FrmVideo>(form)?.data.estado.clone()
}

/// Cria a janela de uma conexão. Ela aparece com o 1º quadro (já no tamanho
/// da tela remota) ou, sem imagem, depois de [`SHOW_ANYWAY`].
pub fn abrir(ui: &mut Ui, a: Abertura) {
    let saida = a.saida.clone();
    let form = match ui.create_form_instance("frmVideo") {
        Ok(f) => f,
        Err(e) => {
            log::error!("janela de vídeo: {e}");
            saida.fechar();
            return;
        }
    };
    if let Some(c) = FrmVideo::components_of(ui, form) {
        c.form.set_caption(ui, a.titulo.as_str());
        c.tmrVideo.set_enabled(ui, true);
        // Super, Alt+Tab e cia. vão pra lá com a janela em primeiro plano. No
        // Windows quem prende é o gancho do `crate::video::teclado`.
        c.kcTeclado.set_active(ui, !cfg!(windows));
    }
    if let Some(f) = ui.form_instance_mut::<FrmVideo>(form) {
        f.data.estado = Some(Rc::new(RefCell::new(Estado::new(a))));
    }
    saida.ligar(form);
}

/// Pinta o que a conexão entregou: o quadro novo (se houver) e o cursor.
pub fn pintar(ui: &mut Ui, form: ComponentId) {
    let (Some(estado), Some(c)) = (estado_de(ui, form), FrmVideo::components_of(ui, form)) else { return };
    let mostrar = {
        let mut e = estado.borrow_mut();
        e.saida.pintado();
        let quadro = e.saida.quadro.lock().ok().and_then(|mut q| q.take());
        let mut mostrar = false;
        if let Some(f) = quadro {
            e.quadro = Some((f.width, f.height));
            e.ultima = Some(aylis::core::Image::bgra(f.width, f.height, f.data));
            // 1º quadro: a janela aparece (o timer a ajusta à tela remota).
            mostrar = !std::mem::replace(&mut e.mostrada, true);
        }
        mostrar
    };
    // Fora do estado: mostrar pode rodar handlers do form, que mexem nele.
    if mostrar {
        let _ = ui.show(form);
    }
    desenhar(ui, &c, &mut estado.borrow_mut());
}

pub fn titular(ui: &mut Ui, form: ComponentId, titulo: &str) {
    if let Some(c) = FrmVideo::components_of(ui, form) {
        c.form.set_caption(ui, titulo);
    }
}

/// O tamanho do `FrameView`, em pontos.
fn area(ui: &mut Ui, tela: crate::generated::FrameView) -> (f32, f32) {
    ui.bounds(tela.id).map_or((0.0, 0.0), |r| (r.width, r.height))
}

/// Põe o quadro onde ele vai (proporção mantida, faixas pretas em volta) e o
/// cursor desenhado por cima.
fn desenhar(ui: &mut Ui, c: &FrmVideoComponents, e: &mut Estado) {
    let k = e.escala;
    let tela = area(ui, c.fvTela);
    e.layout_para = tela;
    if let (Some((w, h)), Some(img)) = (e.quadro, e.ultima.clone()) {
        e.imagem = image_rect(e.opcoes.effective_scale(), w, h, (tela.0 * k).round() as i32, (tela.1 * k).round() as i32);
        if let Some(fv) = ui.get_mut::<FrameView>(c.fvTela.id) {
            fv.set_frame(Some((img, logico(e.imagem, k))));
        }
    }
    desenhar_cursor(ui, c, e);
    ui.invalidate();
}

/// O cursor remoto desenhado sobre a imagem (a `Image` por cima do quadro).
fn desenhar_cursor(ui: &mut Ui, c: &FrmVideoComponents, e: &mut Estado) {
    let alvo = {
        let Ok(cur) = e.saida.cursor.lock() else { return };
        match (cur.shape.as_ref(), e.quadro) {
            (Some(s), Some(quadro)) if e.desenha_cursor() && cur.drawable() => {
                let picture = (e.cursor_img != Some(s.id)).then(|| aylis::core::Image::bgra(s.width, s.height, premultiply(&s.bgra[..(s.width * s.height * 4) as usize])));
                Some((s.id, picture, cursor_rect(e.imagem, quadro, (cur.x, cur.y), (s.width, s.height))))
            }
            _ => None,
        }
    };
    let Some((id, picture, r)) = alvo else {
        c.imgCursor.set_visible(ui, false);
        return;
    };
    if let Some(p) = picture {
        if let Some(img) = ui.get_mut::<ImageView>(c.imgCursor.id) {
            img.set_picture(Some(p));
        }
        e.cursor_img = Some(id);
    }
    let r = logico(r, e.escala);
    c.imgCursor.set_left(ui, r.x as f64);
    c.imgCursor.set_top(ui, r.y as f64);
    c.imgCursor.set_width(ui, r.width as f64);
    c.imgCursor.set_height(ui, r.height as f64);
    c.imgCursor.set_visible(ui, true);
}

/// Pixels reais da janela → pontos do Aylis.
fn logico(r: Rect, k: f32) -> RectF {
    RectF::new(r.x as f32 / k, r.y as f32 / k, r.w as f32 / k, r.h as f32 / k)
}

/// A área útil do monitor da janela, em pixels. Sem saber o monitor dela (o
/// Wayland não diz onde a janela está), a do principal.
fn area_util(ui: &Ui, form: ComponentId) -> Option<(u32, u32)> {
    let ms = ui.monitors();
    let m = ui.form_monitor(form).and_then(|i| ms.get(i)).or_else(|| ms.iter().find(|m| m.primary)).or(ms.first());
    if m.is_none() {
        log::debug!("janela de vídeo: o sistema não disse os monitores");
    }
    m.map(|m| (m.work_width, m.work_height))
}

/// Quanto a barra de título ocupa (pontos): a janela ajustada cabe na área útil com ela.
const TITULO: f32 = 48.0;

/// A área de dentro da janela com `pontos`, no meio do monitor onde ela está
/// (o Wayland não diz qual é nem deixa mudar o lugar: lá fica onde está).
fn dimensionar(ui: &mut Ui, form: crate::generated::Form, pontos: (f32, f32)) {
    form.set_client_width(ui, pontos.0 as f64);
    form.set_client_height(ui, pontos.1 as f64);
    if let Some(i) = ui.form_monitor(form.id)
        && let Err(err) = form.move_to_monitor(ui, i as i64)
    {
        log::debug!("janela de vídeo no meio do monitor: {err}");
    }
}

/// A área da imagem do tamanho da tela remota, sem passar da área útil do
/// monitor; maximizada, fica como está.
fn ajustar_a_remota(ui: &mut Ui, form: crate::generated::Form, remota: (u32, u32), e: &mut Estado) {
    let Some((aw, ah)) = area_util(ui, form.id).filter(|_| !ui.is_maximized(form.id)) else { return };
    let k = e.escala;
    let conteudo = match e.opcoes.effective_scale() {
        ViewScale::Windows => scaled_to_dpi(remota, (k * 96.0).round() as u32),
        ViewScale::Native => remota,
    };
    let titulo = (TITULO * k).round() as i32;
    let r = window_rect_for(conteudo, Rect { x: 0, y: 0, w: aw as i32, h: ah as i32 }, (0, titulo));
    let pontos = (r.w as f32 / k, (r.h - titulo) as f32 / k);
    e.ajuste = Some(pontos);
    dimensionar(ui, form, pontos);
    log::info!("janela ajustada à tela remota {}x{}: área de dentro {}x{} pixels (escala {k})", remota.0, remota.1, r.w, r.h - titulo);
}

/// Resolução "igual à janela": abre grande (4/5 da área útil), e a tela remota
/// acompanha. Devolve o tamanho (pontos) a pedir.
fn abrir_grande(ui: &mut Ui, form: crate::generated::Form, k: f32) -> Option<(f32, f32)> {
    let (aw, ah) = area_util(ui, form.id)?;
    let pontos = (aw as f32 * 0.8 / k, ah as f32 * 0.8 / k - TITULO);
    dimensionar(ui, form, pontos);
    Some(pontos)
}

/// "Só o remoto": o cursor daqui em cima da imagem é o de lá (a forma dele),
/// some quando lá some e é o normal enquanto a forma não chegou. O sistema o
/// move junto com o mouse, sem esperar a posição voltar de lá, como o RDP.
fn por_cursor(ui: &mut Ui, tela: crate::generated::FrameView, pick: CursorPick, imagem: Option<CursorImagem>) {
    ui.clear_cursor_image(tela.id);
    tela.set_cursor(ui, if pick == CursorPick::Hidden { CursorShape::None } else { CursorShape::Default });
    if let Some((img, x, y)) = imagem
        && let Err(err) = ui.set_cursor_image(tela.id, &img, x, y)
    {
        log::debug!("cursor remoto como cursor daqui: {err}");
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmVideo {
    /// A janela passou a existir: a escala dela, o teclado, as travas iguais às
    /// daqui, o tamanho pedido (resolução "igual à janela") e para a frente.
    pub fn frmVideo_window_created(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        let Some(estado) = self.data.estado.clone() else { return };
        let grande = {
            let mut e = estado.borrow_mut();
            e.escala = ui.form_scale(sender.id);
            #[cfg(windows)]
            if let Some(hwnd) = aylis::platform::win::hwnd(sender.id) {
                e.prender_teclado(hwnd);
            }
            e.travas(ui.lock_keys());
            log::info!("janela de vídeo pronta (escala {})", e.escala);
            e.pedir_tamanho.is_some().then_some(e.escala)
        };
        if let Some(k) = grande {
            // Pede já: o 1º quadro ainda vem na resolução antiga e ajusta a janela a ela.
            let pontos = abrir_grande(ui, sender, k).unwrap_or_else(|| area(ui, self.fvTela));
            estado.borrow_mut().pedir_tamanho(pontos);
        }
        if let Err(err) = sender.bring_to_front(ui) {
            log::debug!("janela de vídeo para a frente: {err}");
        }
    }

    pub fn frmVideo_close(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(e) = self.data.estado.take() {
            e.borrow_mut().fechar();
        }
        crate::generated::principal::video_fechou(ui);
    }

    /// A cada 50 ms: a janela aparece e se ajusta à tela remota, acompanha o
    /// tamanho dela e a forma do cursor.
    pub fn tmrVideo_timer(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(estado) = self.data.estado.clone() else { return };
        let form = self.form.id;
        let mostrar = {
            let mut e = estado.borrow_mut();
            !e.mostrada && e.criada.elapsed() >= SHOW_ANYWAY && !std::mem::replace(&mut e.mostrada, true)
        };
        if mostrar {
            let _ = ui.show(form);
        }
        let mut e = estado.borrow_mut();
        // 1º quadro, ou a resolução remota mudou: ajusta a janela.
        if e.mostrada
            && let Some(q) = e.quadro.filter(|q| e.ajustada_para != Some(*q))
        {
            e.ajustada_para = Some(q);
            ajustar_a_remota(ui, self.form, q, &mut e);
        }
        if e.opcoes.cursor.hides_local()
            && let Some((pick, imagem)) = e.cursor_trocado()
        {
            por_cursor(ui, self.fvTela, pick, imagem);
        }
        // A janela mudou de tamanho, ou o cursor desenhado pode ter de sumir/aparecer.
        let mudou = area(ui, self.fvTela) != e.layout_para;
        if (mudou || e.opcoes.cursor.draws_remote())
            && let Some(c) = FrmVideo::components_of(ui, form)
        {
            if mudou {
                desenhar(ui, &c, &mut e);
            } else {
                desenhar_cursor(ui, &c, &mut e);
            }
        }
    }

    /// Roda `f` no estado da janela (se ela ainda tem conexão).
    fn com_estado(&self, f: impl FnOnce(&mut Estado)) {
        if let Some(e) = self.data.estado.as_ref() {
            f(&mut e.borrow_mut());
        }
    }

    /// Entrou na janela: as travas de lá ficam iguais às daqui (no Wayland sem
    /// XWayland o Aylis não as sabe e diz todas desligadas).
    pub fn frmVideo_activate(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let travas = ui.lock_keys();
        self.com_estado(|e| e.travas(travas));
    }

    pub fn frmVideo_deactivate(&mut self, _ui: &mut Ui, _sender: crate::generated::Form) {
        self.com_estado(|e| e.perdeu_foco());
    }

    /// A janela foi para um monitor de outra escala: a imagem e o mouse passam
    /// a contar com ela, e a tela remota acompanha.
    pub fn frmVideo_scale_change(&mut self, ui: &mut Ui, _sender: crate::generated::Form, value: f64) {
        let tela = area(ui, self.fvTela);
        self.com_estado(|e| {
            e.escala = value as f32;
            // O timer refaz a conta da imagem.
            e.layout_para = (0.0, 0.0);
            e.pedir_tamanho(tela);
        });
    }

    /// O usuário terminou de mudar o tamanho (ou maximizou): a tela remota
    /// acompanha.
    pub fn frmVideo_resize_end(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let tela = area(ui, self.fvTela);
        self.com_estado(|e| e.mudou_de_tamanho(tela));
    }

    /// `on_key_down` (com o `key_preview` do form: todas as teclas da janela).
    pub fn frmVideo_key_down(&mut self, _ui: &mut Ui, _sender: crate::generated::Form, value: KeyEvent) -> Result<(), String> {
        self.com_estado(|e| e.tecla(value.scancode, true, value.modifiers));
        Ok(())
    }

    pub fn frmVideo_key_up(&mut self, _ui: &mut Ui, _sender: crate::generated::Form, value: KeyEvent) {
        self.com_estado(|e| e.tecla(value.scancode, false, value.modifiers));
    }

    pub fn fvTela_pointer_down(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView, value: PointerEvent) {
        self.com_estado(|e| e.ponteiro((value.position.x, value.position.y), Some((value.button, true))));
    }

    pub fn fvTela_pointer_up(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView, value: PointerEvent) {
        self.com_estado(|e| e.ponteiro((value.position.x, value.position.y), Some((value.button, false))));
    }

    pub fn fvTela_pointer_move(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView, value: PointerEvent) {
        self.com_estado(|e| e.ponteiro((value.position.x, value.position.y), None));
    }

    pub fn fvTela_wheel(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView, value: WheelEvent) {
        self.com_estado(|e| e.roda((value.delta.x, value.delta.y)));
    }

    pub fn fvTela_pointer_enter(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView) {
        self.com_estado(|e| e.dentro = true);
    }

    pub fn fvTela_pointer_leave(&mut self, _ui: &mut Ui, _sender: crate::generated::FrameView) {
        self.com_estado(|e| e.dentro = false);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use aylis::prelude::{Modifiers, PointF, PointerButton, WHEEL_LINE};
    use tokio::sync::mpsc::UnboundedReceiver;

    use super::*;
    use crate::keymap;
    use crate::media::decode::BgraFrame;
    use crate::proto::msg::{Chroma, Input, MouseButtons, Refine, RemoteSize};
    use crate::sessao::{Saida, ViewOptions};
    use crate::viewer::hosts::{ClipboardMode, CursorMode};

    /// A janela de uma conexão de mentira, sem tela, com um quadro do tamanho
    /// do `FrameView` já pintado: o app, os componentes e o que vai pra lá.
    fn janela() -> (aylis::prelude::Application, FrmVideoComponents, UnboundedReceiver<Input>) {
        let mut app = crate::app().unwrap();
        let ui = &mut app.ui;
        let saida = Arc::new(Saida::new(ui.poster(), JANELA));
        let (input, chegou) = tokio::sync::mpsc::unbounded_channel();
        let opcoes = ViewOptions {
            refine: Refine::Off,
            scale: ViewScale::Native,
            chroma: Chroma::Yuv420,
            remote_size: RemoteSize::Keep,
            cursor: CursorMode::Local,
            clipboard: ClipboardMode::Off,
        };
        let (w, h) = (1280, 760);
        *saida.quadro.lock().unwrap() = Some(BgraFrame { width: w, height: h, data: vec![255; (w * h * 4) as usize] });
        abrir(ui, Abertura { titulo: "teste".into(), saida, input, opcoes, pedir_tamanho: None });
        // A pintura pedida pela conexão mostra a janela.
        ui.process_posted();
        let form = *ui.open_forms().last().expect("a janela aberta");
        let c = FrmVideo::components_of(ui, form).expect("a janela de vídeo");
        (app, c, chegou)
    }

    fn recebidos(r: &mut UnboundedReceiver<Input>) -> Vec<Input> {
        std::iter::from_fn(|| r.try_recv().ok()).collect()
    }

    fn tecla(scancode: u32, modifiers: Modifiers) -> EventArgs {
        EventArgs::Key(KeyEvent { scancode, modifiers, ..Default::default() })
    }

    #[test]
    fn mouse_and_wheel_reach_the_remote() {
        let (mut app, c, mut r) = janela();
        let (w, h) = area(&mut app.ui, c.fvTela);
        recebidos(&mut r);
        let ponto = |button| EventArgs::Pointer(PointerEvent { position: PointF::new(w / 2.0, h / 2.0), button, ..Default::default() });
        app.ui.fire(c.fvTela.id, "on_pointer_down", &ponto(PointerButton::Back));
        app.ui.fire(c.fvTela.id, "on_pointer_up", &ponto(PointerButton::Back));
        app.ui.fire(c.fvTela.id, "on_wheel", &EventArgs::Wheel(WheelEvent { delta: PointF::new(0.0, WHEEL_LINE), ..Default::default() }));
        let v = recebidos(&mut r);
        let [Input::Mouse { x, y, buttons: baixo }, Input::Mouse { buttons: solto, .. }, Input::Wheel { dx: 0, dy: 120 }] = v[..] else { panic!("{v:?}") };
        assert!((32000..33600).contains(&x) && (32000..33600).contains(&y), "meio da tela: {x} {y}");
        assert_eq!((baixo, solto), (MouseButtons(MouseButtons::X1), MouseButtons(0)));
    }

    #[test]
    fn keys_go_by_scancode_and_locks_by_state() {
        let (mut app, c, mut r) = janela();
        recebidos(&mut r);
        // A seta para cima neste sistema (0xE048 no Windows, 103 no evdev).
        let seta = if cfg!(windows) { 0xE048 } else { 103 };
        app.ui.fire(c.form.id, "on_key_down", &tecla(seta, Modifiers::default()));
        app.ui.fire(c.form.id, "on_key_up", &tecla(seta, Modifiers::default()));
        let caps = Modifiers { caps_lock: true, ..Default::default() };
        app.ui.fire(c.form.id, "on_key_down", &tecla(keymap::LOCKS[0], caps));
        app.ui.fire(c.form.id, "on_key_up", &tecla(keymap::LOCKS[0], caps));
        assert_eq!(
            recebidos(&mut r),
            [
                Input::Key { scancode: 0x48, extended: true, down: true },
                Input::Key { scancode: 0x48, extended: true, down: false },
                Input::Locks { caps: true, num: false, scroll: false },
            ]
        );
    }

    #[test]
    fn only_the_user_resizing_asks_for_another_remote_size() {
        let (mut app, c, _r) = janela();
        let (pedidos, chegou) = std::sync::mpsc::channel();
        let e = estado_de(&app.ui, c.form.id).unwrap();
        e.borrow_mut().pedir_tamanho = Some(Box::new(move |d| pedidos.send((d.width, d.height)).unwrap()));
        let tela = area(&mut app.ui, c.fvTela);
        // O ajuste da própria janela à tela remota: ela já tem esse tamanho.
        e.borrow_mut().ajuste = Some(tela);
        app.ui.fire(c.form.id, "on_resize_end", &EventArgs::None);
        assert!(chegou.try_recv().is_err());
        // O usuário mudou o tamanho.
        app.ui.fire(c.form.id, "on_resize_end", &EventArgs::None);
        let (w, h) = chegou.try_recv().unwrap();
        assert!((w as f32 - tela.0).abs() < 8.0 && (h as f32 - tela.1).abs() < 8.0, "{w}x{h} para {tela:?}");
    }

    #[test]
    fn the_remote_shape_becomes_the_local_cursor_and_hides_with_it() {
        let (mut app, c, _r) = janela();
        let e = estado_de(&app.ui, c.form.id).unwrap();
        e.borrow_mut().opcoes.cursor = CursorMode::Remote;
        let saida = e.borrow().saida.clone();
        let forma = crate::proto::msg::CursorShape { id: 1, width: 2, height: 2, hot_x: 1, hot_y: 0, bgra: vec![255; 16] };
        {
            let mut cursor = saida.cursor.lock().unwrap();
            (cursor.shape, cursor.visible, cursor.known) = (Some(forma), true, true);
        }
        app.ui.fire(c.tmrVideo.id, "on_timer", &EventArgs::None);
        assert!(app.ui.cursor_image_of(c.fvTela.id).is_some());
        saida.cursor.lock().unwrap().visible = false;
        app.ui.fire(c.tmrVideo.id, "on_timer", &EventArgs::None);
        assert!(app.ui.cursor_image_of(c.fvTela.id).is_none());
        assert_eq!(c.fvTela.cursor(&app.ui), CursorShape::None);
    }

    #[test]
    fn losing_focus_releases_everything() {
        let (mut app, c, mut r) = janela();
        recebidos(&mut r);
        app.ui.fire(c.form.id, "on_deactivate", &EventArgs::None);
        assert_eq!(recebidos(&mut r), [Input::ReleaseAll]);
    }
}
