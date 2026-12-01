//! A pergunta "deixar entrar?" (`reflex --confirmar`): o pedido e a contagem
//! vêm do [`crate::confirmacao`]; a resposta vira o código de saída. Fechar a
//! janela ou deixar o tempo acabar recusa.

use aylis::prelude::*;

use crate::confirmacao;
use crate::generated::FrmConfirmar;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Segundos até recusar sozinha.
    restam: u64,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmConfirmar {
    pub fn frmConfirmar_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(pedido) = confirmacao::pedido() {
            self.lblPedido.set_text(ui, confirmacao::texto(pedido));
        }
        self.data.restam = confirmacao::TEMPO.as_secs();
        self.lblTempo.set_text(ui, confirmacao::contagem(self.data.restam));
    }

    /// A pergunta aparece na frente (quem está na máquina pode estar em outra janela).
    pub fn frmConfirmar_window_created(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        if let Err(e) = sender.bring_to_front(ui) {
            log::warn!("pergunta: não veio para a frente ({e})");
        }
    }

    pub fn btnPermitir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.responder(ui, true);
    }

    pub fn btnRecusar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.responder(ui, false);
    }

    pub fn tmrTempo_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.data.restam = self.data.restam.saturating_sub(1);
        self.lblTempo.set_text(ui, confirmacao::contagem(self.data.restam));
        if self.data.restam == 0 {
            self.responder(ui, false);
        }
    }

    /// Grava a resposta e fecha (o processo sai com ela).
    fn responder(&mut self, ui: &mut Ui, permitir: bool) {
        self.tmrTempo.set_enabled(ui, false);
        confirmacao::responder(permitir);
        ui.close(self.form.id);
    }
}
