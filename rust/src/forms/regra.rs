//! Uma regra do gerenciador: quem (uma pessoa ou um grupo do domínio), onde
//! (todas, uma máquina ou uma etiqueta), com que nível e quando. A ida e
//! volta entre a regra e os campos fica em [`crate::gerencia::tela`].

use aylis::prelude::*;

use crate::gerencia::proto::{EstadoGerente, PedidoGerente, Regra};
use crate::gerencia::tela::{self, CamposRegra, NIVEIS};
use crate::generated::{CheckBox, FrmRegra, FrmRegraComponents};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// O que o gerenciador tem (as pessoas e as máquinas das listas).
    pub estado: Option<EstadoGerente>,
    /// 0: uma regra nova.
    pub id: u64,
}

fn dias(c: &FrmRegraComponents) -> [CheckBox; 7] {
    [c.chkSeg, c.chkTer, c.chkQua, c.chkQui, c.chkSex, c.chkSab, c.chkDom]
}

/// Abre o diálogo com `regra` (ou uma nova).
pub fn abrir(ui: &mut Ui, estado: EstadoGerente, regra: Option<Regra>) {
    let form = match FrmRegra::components(ui) {
        Some(c) => c.form.id,
        None => match FrmRegra::create(ui) {
            Ok(f) => f,
            Err(e) => {
                log::warn!("diálogo da regra: {e}");
                return;
            }
        },
    };
    let campos = tela::campos_da_regra(&estado, regra.as_ref());
    if let Some(c) = FrmRegra::components_of(ui, form) {
        c.lblTituloRegra.set_text(ui, if regra.is_some() { "Regra de acesso" } else { "Nova regra de acesso" });
        c.cmbQuem.set_items(ui, &tela::opcoes_quem(&estado));
        c.cmbQuem.set_item_index(ui, campos.quem);
        c.edtGrupoRegra.set_text(ui, campos.grupo.clone());
        c.cmbOnde.set_items(ui, &tela::opcoes_onde(&estado));
        c.cmbOnde.set_item_index(ui, campos.onde);
        c.edtEtiquetaRegra.set_text(ui, campos.etiqueta.clone());
        c.cmbNivelRegra.set_items(ui, &crate::escolha::items(&NIVEIS, crate::maquina::nivel));
        c.cmbNivelRegra.set_item_index(ui, campos.nivel);
        c.chkConfirmarRegra.set_checked(ui, campos.confirmar);
        for (chk, ligado) in dias(&c).into_iter().zip(campos.dias) {
            chk.set_checked(ui, ligado);
        }
        c.edtInicioRegra.set_text(ui, campos.inicio.clone());
        c.edtFimRegra.set_text(ui, campos.fim.clone());
        c.edtDeRegra.set_text(ui, campos.de.clone());
        c.edtAteRegra.set_text(ui, campos.ate.clone());
        c.lblErroRegra.set_text(ui, "");
        c.btnSalvarRegra.set_enabled(ui, true);
    }
    if let Some(f) = FrmRegra::get_mut(ui) {
        f.data.id = regra.map_or(0, |r| r.id);
        f.data.estado = Some(estado);
    }
    if let Err(e) = ui.show(form) {
        log::warn!("diálogo da regra: {e}");
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmRegra {
    pub fn frmRegra_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.cmbQuem.set_focus(ui);
    }

    pub fn btnSalvarRegra_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(estado) = self.data.estado.clone() else { return };
        let c = FrmRegra::components_of(ui, self.form.id);
        let marcados = c.as_ref().map(|c| dias(c).map(|chk| chk.checked(ui))).unwrap_or([true; 7]);
        let campos = CamposRegra {
            quem: self.cmbQuem.item_index(ui),
            grupo: self.edtGrupoRegra.text(ui),
            onde: self.cmbOnde.item_index(ui),
            etiqueta: self.edtEtiquetaRegra.text(ui),
            nivel: self.cmbNivelRegra.item_index(ui),
            confirmar: self.chkConfirmarRegra.checked(ui),
            dias: marcados,
            inicio: self.edtInicioRegra.text(ui),
            fim: self.edtFimRegra.text(ui),
            de: self.edtDeRegra.text(ui),
            ate: self.edtAteRegra.text(ui),
        };
        let regra = match tela::montar_regra(&estado, self.data.id, &campos, crate::auth::gerencia::ler_data) {
            Ok(r) => r,
            Err(e) => {
                self.lblErroRegra.set_text(ui, e);
                return;
            }
        };
        self.btnSalvarRegra.set_enabled(ui, false);
        let form = self.form.id;
        ui.background(form, move || tela::pedir_um(PedidoGerente::SalvarRegra(regra)), move |ui, feito| match feito {
            Ok(_) => {
                let _ = ui.close(form);
                crate::generated::principal::recarregar_console(ui);
            }
            Err(e) => {
                if let Some(c) = FrmRegra::components_of(ui, form) {
                    c.lblErroRegra.set_text(ui, crate::senha::frase(&e));
                    c.btnSalvarRegra.set_enabled(ui, true);
                }
            }
        });
    }

    pub fn btnCancelarRegra_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let _ = ui.close(self.form.id);
    }
}
