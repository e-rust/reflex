//! A janela da conta do domínio: a máquina de lá aceita a conta do domínio,
//! mas este computador não tem o login dela (ou a senha não serviu). O pedido
//! vem do [`crate::login_dominio`]; Entrar conecta de novo com o que foi
//! digitado.

use aylis::prelude::*;

use crate::generated::{FrmDominio, FrmDominioComponents};
use crate::login_dominio;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

/// Abre a janela com o pedido atual (ou atualiza e mostra de novo a que já
/// existe: fechar só a esconde).
pub fn abrir(ui: &mut Ui) {
    if let Some(c) = FrmDominio::components(ui) {
        preencher(ui, &c);
        if let Err(e) = ui.show(c.form.id) {
            log::warn!("janela da conta do domínio: {e}");
        }
        return;
    }
    match FrmDominio::create(ui) {
        Ok(form) => {
            if let Err(e) = ui.show(form) {
                log::warn!("janela da conta do domínio: {e}");
            }
        }
        Err(e) => log::warn!("janela da conta do domínio: {e}"),
    }
}

/// Os textos do pedido atual na janela; a senha sempre vazia.
fn preencher(ui: &mut Ui, c: &FrmDominioComponents) {
    if let Some(p) = login_dominio::atual() {
        c.lblTituloDominio.set_text(ui, p.titulo());
        c.lblErroDominio.set_text(ui, crate::senha::frase(&p.motivo));
        if !p.usuario.is_empty() {
            c.edtUsuarioDominio.set_text(ui, p.usuario.clone());
        }
    }
    c.edtSenhaDominio.set_text(ui, "");
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDominio {
    pub fn frmDominio_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(c) = FrmDominio::components_of(ui, self.form.id) {
            preencher(ui, &c);
        }
    }

    /// Na frente, com o cursor no usuário (ou na senha, se ele já veio).
    pub fn frmDominio_window_created(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        if let Err(e) = sender.bring_to_front(ui) {
            log::warn!("janela da conta do domínio: não veio para a frente ({e})");
        }
        if self.edtUsuarioDominio.text(ui).is_empty() {
            self.edtUsuarioDominio.set_focus(ui);
        } else {
            self.edtSenhaDominio.set_focus(ui);
        }
    }

    /// Confere o que foi digitado e conecta de novo; a janela fecha (a
    /// resposta vem na linha de status, ou esta janela volta com o motivo).
    pub fn btnEntrarDominio_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let usuario = self.edtUsuarioDominio.text(ui);
        let senha = self.edtSenhaDominio.text(ui);
        match login_dominio::conferir(&usuario, &senha) {
            Ok(cred) => {
                self.edtSenhaDominio.set_text(ui, "");
                login_dominio::entrar(cred);
                let _ = ui.close(self.form.id);
            }
            Err(falta) => {
                self.lblErroDominio.set_text(ui, falta);
                if usuario.trim().is_empty() || falta.contains("EMPRESA") {
                    self.edtUsuarioDominio.set_focus(ui);
                } else {
                    self.edtSenhaDominio.set_focus(ui);
                }
            }
        }
    }

    pub fn btnCancelarDominio_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        login_dominio::definir(None);
        let _ = ui.close(self.form.id);
    }
}
