//! Uma máquina do gerenciador: as etiquetas (as regras podem valer por
//! etiqueta) e as opções que o gerenciador impõe a ela.

use aylis::prelude::*;

use crate::gerencia::proto::{Maquina, PedidoGerente};
use crate::gerencia::tela;
use crate::generated::FrmMaquinaGer;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    pub maquina: Option<Maquina>,
}

/// Abre o diálogo com a máquina `m`.
pub fn abrir(ui: &mut Ui, m: Maquina) {
    let form = match FrmMaquinaGer::components(ui) {
        Some(c) => c.form.id,
        None => match FrmMaquinaGer::create(ui) {
            Ok(f) => f,
            Err(e) => {
                log::warn!("diálogo da máquina: {e}");
                return;
            }
        },
    };
    if let Some(c) = FrmMaquinaGer::components_of(ui, form) {
        c.lblTituloMaquinaGer.set_text(ui, m.nome.clone());
        c.edtEtiquetasGer.set_text(ui, m.etiquetas.join(", "));
        c.chkClipboardGer.set_checked(ui, m.config.allow_clipboard);
        c.chkArquivosGer.set_checked(ui, m.config.allow_files);
        c.chkConviteGer.set_checked(ui, m.config.allow_invites);
        c.lblErroMaquinaGer.set_text(ui, "");
        c.btnSalvarMaquinaGer.set_enabled(ui, true);
    }
    if let Some(f) = FrmMaquinaGer::get_mut(ui) {
        f.data.maquina = Some(m);
    }
    if let Err(e) = ui.show(form) {
        log::warn!("diálogo da máquina: {e}");
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmMaquinaGer {
    pub fn frmMaquinaGer_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.edtEtiquetasGer.set_focus(ui);
    }

    pub fn btnSalvarMaquinaGer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(m) = self.data.maquina.clone() else { return };
        let config = tela::config_da_maquina(&m.config, self.chkClipboardGer.checked(ui), self.chkArquivosGer.checked(ui), self.chkConviteGer.checked(ui));
        let pedido = PedidoGerente::SalvarMaquina { id: m.id, etiquetas: tela::ler_etiquetas(&self.edtEtiquetasGer.text(ui)), config };
        self.btnSalvarMaquinaGer.set_enabled(ui, false);
        let form = self.form.id;
        ui.background(form, move || tela::pedir_um(pedido), move |ui, feito| match feito {
            Ok(_) => {
                let _ = ui.close(form);
                crate::generated::principal::recarregar_console(ui);
            }
            Err(e) => {
                if let Some(c) = FrmMaquinaGer::components_of(ui, form) {
                    c.lblErroMaquinaGer.set_text(ui, crate::senha::frase(&e));
                    c.btnSalvarMaquinaGer.set_enabled(ui, true);
                }
            }
        });
    }

    pub fn btnCancelarMaquinaGer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let _ = ui.close(self.form.id);
    }
}
