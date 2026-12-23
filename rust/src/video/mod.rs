//! A janela de vídeo (§5.1). O form `frmVideo` mostra o quadro (`FrameView`)
//! e o cursor remoto (uma `Image` por cima). A entrada vem pelos eventos do
//! Aylis: mouse e roda no `FrameView`, as teclas no form (pela tecla física,
//! que o [`crate::keymap`] traduz pro scancode do PC); o cursor remoto vira o
//! cursor daqui pelo `set_cursor_image`.
//!
//! - [`geometria`]: a conta (onde a imagem fica, o mouse, o tamanho), pura;
//! - `teclado` (Windows): o gancho que manda o teclado inteiro pra lá, com
//!   Win, Alt+Tab e cia. No Linux quem os traz é o `KeyboardCapture` do form.
//!   O dele no Windows roda na thread da tela, a que desenha o vídeo: o
//!   Windows tira um gancho que demora (ver [`teclado`]).

pub mod geometria;
#[cfg(windows)]
pub mod teclado;

use std::sync::Arc;
use std::time::{Duration, Instant};

use aylis::prelude::{Modifiers, PointerButton, WHEEL_LINE};
use tokio::sync::mpsc::UnboundedSender;

use crate::proto::msg::{DesiredDisplay, Input, MouseButtons};
use crate::sessao::{Abertura, OnResize, Saida, ViewOptions};
use geometria::{CursorPick, Rect, cursor_pick, desired_for, norm};

/// A forma do cursor remoto como cursor daqui: a imagem e o ponto de clique.
pub type CursorImagem = (aylis::core::Image, u32, u32);

/// Sem imagem até aqui, a janela aparece mesmo assim (preta).
pub const SHOW_ANYWAY: Duration = Duration::from_secs(15);

/// O estado de uma janela de vídeo (uma por conexão), na thread da tela.
pub struct Estado {
    pub saida: Arc<Saida>,
    input: UnboundedSender<Input>,
    pub opcoes: ViewOptions,
    /// Resolução "igual à janela": pra onde mandar o tamanho, e o último mandado.
    pub pedir_tamanho: Option<OnResize>,
    ultimo_pedido: Option<DesiredDisplay>,
    /// Onde a imagem está desenhada, em pixels reais da janela: o mouse é
    /// mapeado pra este retângulo.
    pub imagem: Rect,
    /// O tamanho do último quadro (a resolução remota).
    pub quadro: Option<(u32, u32)>,
    /// A imagem mostrada (pra redesenhar quando a janela muda de tamanho).
    pub ultima: Option<aylis::core::Image>,
    /// Resolução remota pra qual a janela já foi ajustada.
    pub ajustada_para: Option<(u32, u32)>,
    /// O tamanho (pontos) desse ajuste, até o Aylis avisar que a janela mudou.
    pub ajuste: Option<(f32, f32)>,
    /// O tamanho do `FrameView` (pontos) na última conta da imagem.
    pub layout_para: (f32, f32),
    botoes: u8,
    /// Pedaço de dente da roda ainda não mandado (touchpad), por eixo.
    roda: (f32, f32),
    /// Escala da janela (1 = 96 DPI): pontos do Aylis × isto = pixels. O Aylis
    /// diz ao criar e a cada mudança.
    pub escala: f32,
    /// O mouse está em cima da imagem.
    pub dentro: bool,
    pub criada: Instant,
    /// Já pediu pro Aylis mostrar a janela (ela nasce escondida e aparece com
    /// o 1º quadro, ou depois de [`SHOW_ANYWAY`]).
    pub mostrada: bool,
    /// O cursor daqui que está posto por último.
    cursor_mostrado: Option<CursorPick>,
    /// A forma que está na `Image` do cursor desenhado.
    pub cursor_img: Option<u32>,
    #[cfg(windows)]
    teclado: Option<teclado::KeyboardHook>,
}

impl Estado {
    pub fn new(a: Abertura) -> Self {
        Self {
            saida: a.saida,
            input: a.input,
            opcoes: a.opcoes,
            pedir_tamanho: a.pedir_tamanho,
            ultimo_pedido: None,
            imagem: Rect::default(),
            quadro: None,
            ultima: None,
            ajustada_para: None,
            ajuste: None,
            layout_para: (0.0, 0.0),
            botoes: 0,
            roda: (0.0, 0.0),
            escala: 1.0,
            dentro: false,
            criada: Instant::now(),
            mostrada: false,
            cursor_mostrado: None,
            cursor_img: None,
            #[cfg(windows)]
            teclado: None,
        }
    }

    /// Windows: a janela `hwnd` existe: o teclado inteiro vai pra lá.
    #[cfg(windows)]
    pub fn prender_teclado(&mut self, hwnd: isize) {
        self.teclado = teclado::KeyboardHook::install(hwnd, self.input.clone());
        if self.teclado.is_none() {
            log::warn!("gancho de teclado indisponível: atalhos do Windows ficam neste PC");
        }
    }

    /// A janela fechou: solta o teclado e as teclas apertadas lá.
    pub fn fechar(&mut self) {
        #[cfg(windows)]
        {
            self.teclado = None;
        }
        let _ = self.input.send(Input::ReleaseAll);
        self.saida.fechar();
    }

    /// A forma do cursor remoto mudou desde a última vez que o cursor daqui
    /// foi posto ("só o remoto"): o que pôr agora e, se for a de lá, a imagem
    /// dela e o ponto de clique.
    pub fn cursor_trocado(&mut self) -> Option<(CursorPick, Option<CursorImagem>)> {
        let c = self.saida.cursor.lock().ok()?;
        let pick = cursor_pick(&c);
        if self.cursor_mostrado == Some(pick) {
            return None;
        }
        self.cursor_mostrado = Some(pick);
        let imagem = match (pick, c.shape.as_ref()) {
            (CursorPick::Remote(_), Some(s)) => {
                Some((aylis::core::Image::bgra(s.width, s.height, s.bgra[..(s.width * s.height * 4) as usize].to_vec()), s.hot_x.min(s.width - 1), s.hot_y.min(s.height - 1)))
            }
            _ => None,
        };
        Some((pick, imagem))
    }

    /// Manda o tamanho da área da imagem (`pontos` do `FrameView`) como o da
    /// tela remota, se mudou (resolução "igual à janela").
    pub fn pedir_tamanho(&mut self, pontos: (f32, f32)) {
        let Some(send) = self.pedir_tamanho.as_ref() else { return };
        let k = self.escala;
        let client = ((pontos.0 * k).round() as i32, (pontos.1 * k).round() as i32);
        if let Some(want) = desired_for(client, (k * 96.0).round() as u32).filter(|w| self.ultimo_pedido != Some(*w)) {
            self.ultimo_pedido = Some(want);
            send(want);
        }
    }

    /// A janela terminou de mudar de tamanho. Se foi o ajuste à tela remota
    /// ([`Self::ajuste`]), não há o que pedir: ela já tem esse tamanho.
    pub fn mudou_de_tamanho(&mut self, pontos: (f32, f32)) {
        let ajuste = self.ajuste.take();
        if ajuste.is_some_and(|a| (a.0 - pontos.0).abs() < 1.0 && (a.1 - pontos.1).abs() < 1.0) {
            return;
        }
        self.pedir_tamanho(pontos);
    }

    /// As travas de lá iguais às daqui.
    pub fn travas(&mut self, t: aylis::core::LockKeys) {
        let _ = self.input.send(Input::Locks { caps: t.caps_lock, num: t.num_lock, scroll: t.scroll_lock });
    }

    /// O cursor remoto vai desenhado na imagem: o modo pede, e o mouse daqui
    /// não está em cima fazendo as vezes dele ("só o remoto").
    pub fn desenha_cursor(&self) -> bool {
        self.opcoes.cursor.draws_remote() && !(self.opcoes.cursor.hides_local() && self.dentro)
    }

    /// O mouse em cima da imagem (`pos` em pontos do `FrameView`), com o botão
    /// que mudou, se mudou.
    pub fn ponteiro(&mut self, pos: (f32, f32), botao: Option<(PointerButton, bool)>) {
        if let Some((b, down)) = botao {
            let bit = match b {
                PointerButton::Primary => MouseButtons::LEFT,
                PointerButton::Secondary => MouseButtons::RIGHT,
                PointerButton::Middle => MouseButtons::MIDDLE,
                PointerButton::Back => MouseButtons::X1,
                PointerButton::Forward => MouseButtons::X2,
            };
            if down { self.botoes |= bit } else { self.botoes &= !bit }
        }
        let k = self.escala;
        let (nx, ny) = norm((pos.0 * k).round() as i32, (pos.1 * k).round() as i32, self.imagem);
        let _ = self.input.send(Input::Mouse { x: nx, y: ny, buttons: MouseButtons(self.botoes) });
    }

    /// A roda (`delta` em pontos do Aylis; um dente = `WHEEL_LINE`). Vai em
    /// dentes do Windows (120 = um), positivo pra cima / pra direita.
    pub fn roda(&mut self, delta: (f32, f32)) {
        let (dx, dy) = geometria::wheel_notches(&mut self.roda, delta, WHEEL_LINE);
        if dx != 0 || dy != 0 {
            let _ = self.input.send(Input::Wheel { dx, dy });
        }
    }

    /// Uma tecla física (o `scancode` do `KeyEvent`). As travas não vão como
    /// tecla: ao soltar, vai o estado delas (`modifiers`). No Windows, com o
    /// gancho, só as travas chegam aqui.
    pub fn tecla(&mut self, scancode: u32, down: bool, modifiers: Modifiers) {
        if crate::keymap::LOCKS.contains(&scancode) {
            if !down {
                let _ = self.input.send(Input::Locks { caps: modifiers.caps_lock, num: modifiers.num_lock, scroll: modifiers.scroll_lock });
            }
            return;
        }
        match crate::keymap::from_event(scancode) {
            Some((scancode, extended)) => {
                let _ = self.input.send(Input::Key { scancode, extended, down });
            }
            None => log::debug!("tecla sem equivalente: {scancode:#x}"),
        }
    }

    /// A janela perdeu o foco: solta tudo lá.
    pub fn perdeu_foco(&mut self) {
        self.botoes = 0;
        let _ = self.input.send(Input::ReleaseAll);
    }
}
