//! Uma pessoa do gerenciador: o nome e os IDs dos viewers dela (cada
//! computador de onde ela acessa tem o seu). Grava pelo gerenciador.

use aylis::prelude::*;

use crate::gerencia::proto::{PedidoGerente, Pessoa};
use crate::gerencia::tela;
use crate::generated::FrmPessoa;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// 0: uma pessoa nova.
    pub id: u64,
}

/// Abre o diálogo com `pessoa` (ou vazio, para uma nova).
pub fn abrir(ui: &mut Ui, pessoa: Option<Pessoa>) {
    let form = match FrmPessoa::components(ui) {
        Some(c) => c.form.id,
        None => match FrmPessoa::create(ui) {
            Ok(f) => f,
            Err(e) => {
                log::warn!("diálogo da pessoa: {e}");
                return;
            }
        },
    };
    let p = pessoa.unwrap_or(Pessoa { id: 0, nome: String::new(), viewers: vec![], ativa: true });
    if let Some(f) = FrmPessoa::get_mut(ui) {
        f.data.id = p.id;
    }
    if let Some(c) = FrmPessoa::components_of(ui, form) {
        c.lblTituloPessoa.set_text(ui, if p.id == 0 { "Nova pessoa" } else { "Pessoa" });
        c.edtNomePessoa.set_text(ui, p.nome.clone());
        let ids: Vec<String> = p.viewers.iter().map(|v| v.to_string()).collect();
        c.mmoIdsPessoa.set_text(ui, ids.join("\n"));
        c.chkAtivaPessoa.set_checked(ui, p.ativa);
        c.lblErroPessoa.set_text(ui, "");
        c.btnSalvarPessoa.set_enabled(ui, true);
    }
    if let Err(e) = ui.show(form) {
        log::warn!("diálogo da pessoa: {e}");
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPessoa {
    pub fn frmPessoa_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.edtNomePessoa.set_focus(ui);
    }

    pub fn btnSalvarPessoa_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let pessoa = match tela::montar_pessoa(self.data.id, &self.edtNomePessoa.text(ui), &self.mmoIdsPessoa.text(ui), self.chkAtivaPessoa.checked(ui)) {
            Ok(p) => p,
            Err(e) => {
                self.lblErroPessoa.set_text(ui, crate::senha::frase(&e));
                return;
            }
        };
        self.btnSalvarPessoa.set_enabled(ui, false);
        let form = self.form.id;
        ui.background(form, move || tela::pedir_um(PedidoGerente::SalvarPessoa(pessoa)), move |ui, feito| match feito {
            Ok(_) => {
                let _ = ui.close(form);
                crate::generated::principal::recarregar_console(ui);
            }
            Err(e) => {
                if let Some(c) = FrmPessoa::components_of(ui, form) {
                    c.lblErroPessoa.set_text(ui, crate::senha::frase(&e));
                    c.btnSalvarPessoa.set_enabled(ui, true);
                }
            }
        });
    }

    pub fn btnCancelarPessoa_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let _ = ui.close(self.form.id);
    }
}
