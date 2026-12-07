//! A janela da senha da tela de lá (bloqueada, ou a de login no Linux): o
//! pedido vem do [`crate::senha`], a senha vai pela conexão, e a resposta volta
//! por [`recusada`] ou [`fechar`] (chamadas pela conexão, na thread da tela).

use aylis::prelude::*;

use crate::generated::{FrmSenha, FrmSenhaComponents};
use crate::senha;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

/// Abre a janela com o pedido atual (ou atualiza e mostra de novo a que já
/// existe: fechar só a esconde).
pub fn abrir(ui: &mut Ui) {
    if let Some(c) = FrmSenha::components(ui) {
        preencher(ui, &c);
        c.edtSenha.set_text(ui, "");
        if let Err(e) = ui.show(c.form.id) {
            log::warn!("janela da senha: {e}");
        }
        return;
    }
    match FrmSenha::create(ui) {
        Ok(form) => {
            if let Err(e) = ui.show(form) {
                log::warn!("janela da senha: {e}");
            }
        }
        Err(e) => log::warn!("janela da senha: {e}"),
    }
}

/// A tela de lá voltou a aparecer (ou a senha foi aceita): fecha a janela.
pub fn fechar(ui: &mut Ui) {
    if let Some(c) = FrmSenha::components(ui) {
        let _ = ui.close(c.form.id);
    }
}

/// A senha foi recusada: o motivo na janela, e ela volta a aceitar outra.
pub fn recusada(ui: &mut Ui, motivo: &str) {
    if let Some(c) = FrmSenha::components(ui) {
        c.lblErroSenha.set_text(ui, crate::senha::frase(motivo));
        c.btnEntrar.set_text(ui, senha::atual().map_or("Desbloquear", |p| p.botao()));
        c.btnEntrar.set_enabled(ui, true);
        c.edtSenha.set_focus(ui);
    }
}

/// Os textos do pedido atual na janela.
fn preencher(ui: &mut Ui, c: &FrmSenhaComponents) {
    if let Some(p) = senha::atual() {
        c.lblTituloSenha.set_text(ui, p.titulo());
        c.lblInstrucao.set_text(ui, p.instrucao());
        c.btnEntrar.set_text(ui, p.botao());
    }
    c.lblErroSenha.set_text(ui, "");
    c.btnEntrar.set_enabled(ui, true);
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSenha {
    pub fn frmSenha_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(c) = FrmSenha::components_of(ui, self.form.id) {
            preencher(ui, &c);
        }
    }

    /// Na frente, com o cursor na senha.
    pub fn frmSenha_window_created(&mut self, ui: &mut Ui, sender: crate::generated::Form) {
        if let Err(e) = sender.bring_to_front(ui) {
            log::warn!("janela da senha: não veio para a frente ({e})");
        }
        self.edtSenha.set_focus(ui);
    }

    /// Manda a senha; o botão espera a resposta da máquina.
    pub fn btnEntrar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let senha_digitada = self.edtSenha.text(ui);
        if senha_digitada.is_empty() {
            self.lblErroSenha.set_text(ui, "Digite a senha.");
            return;
        }
        self.edtSenha.set_text(ui, "");
        if senha::enviar(senha_digitada) {
            self.lblErroSenha.set_text(ui, "");
            self.btnEntrar.set_text(ui, "Conferindo…");
            self.btnEntrar.set_enabled(ui, false);
        } else {
            let _ = ui.close(self.form.id);
        }
    }

    pub fn btnCancelarSenha_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let _ = ui.close(self.form.id);
    }
}
