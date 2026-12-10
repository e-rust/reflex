//! O diálogo da senha do gerenciador ([`crate::gerencia`]): entrar num
//! gerenciador, sair dele, criar ou desligar o gerenciador desta máquina e
//! trocar a senha. O que cada modo pede e faz fica em
//! [`crate::gerencia::tela`]; aqui só a tela.

use aylis::prelude::*;

use crate::gerencia::tela::{self, Campos, Modo};
use crate::generated::{FrmGerenciar, FrmGerenciarComponents};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    pub modo: Modo,
}

/// Abre o diálogo no modo `modo` (reaproveita a janela, se já existe).
pub fn abrir(ui: &mut Ui, modo: Modo) {
    let form = match FrmGerenciar::components(ui) {
        Some(c) => c.form.id,
        None => match FrmGerenciar::create(ui) {
            Ok(f) => f,
            Err(e) => {
                log::warn!("diálogo do gerenciamento: {e}");
                return;
            }
        },
    };
    if let Some(f) = FrmGerenciar::get_mut(ui) {
        f.data.modo = modo;
    }
    if let Some(c) = FrmGerenciar::components_of(ui, form) {
        preencher(ui, &c, modo);
    }
    if let Err(e) = ui.show(form) {
        log::warn!("diálogo do gerenciamento: {e}");
    }
}

/// Os textos e os campos do modo, vazios.
fn preencher(ui: &mut Ui, c: &FrmGerenciarComponents, modo: Modo) {
    c.lblTituloGerenciar.set_text(ui, modo.titulo());
    c.lblInstrucaoGerenciar.set_text(ui, modo.instrucao());
    c.btnOkGer.set_text(ui, modo.botao());
    c.btnOkGer.set_enabled(ui, true);
    c.lblErroGer.set_text(ui, "");
    c.edtEnderecoGer.set_visible(ui, modo.pede_endereco());
    c.edtNomeGer.set_visible(ui, modo.pede_nome());
    c.edtConfirmarGer.set_visible(ui, modo.pede_confirmacao());
    let senha = if modo.pede_confirmacao() { format!("Senha nova (pelo menos {} caracteres)", crate::auth::gerencia::SENHA_MINIMA) } else { "Senha do gerenciador".to_string() };
    c.edtSenhaGer.set_placeholder(ui, senha);
    c.edtEnderecoGer.set_text(ui, crate::gerencia::confianca::carregar().endereco);
    c.edtNomeGer.set_text(ui, "");
    c.edtSenhaGer.set_text(ui, "");
    c.edtConfirmarGer.set_text(ui, "");
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmGerenciar {
    pub fn frmGerenciar_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let modo = self.data.modo;
        if modo.pede_endereco() && self.edtEnderecoGer.text(ui).is_empty() {
            self.edtEnderecoGer.set_focus(ui);
        } else if modo.pede_nome() {
            self.edtNomeGer.set_focus(ui);
        } else {
            self.edtSenhaGer.set_focus(ui);
        }
    }

    /// Confere e faz (fora da tela: o serviço fala com o gerenciador pela rede).
    pub fn btnOkGer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let modo = self.data.modo;
        let campos = Campos { endereco: self.edtEnderecoGer.text(ui), nome: self.edtNomeGer.text(ui), senha: self.edtSenhaGer.text(ui), confirmacao: self.edtConfirmarGer.text(ui) };
        if let Err(e) = tela::validar(modo, &campos) {
            self.lblErroGer.set_text(ui, e);
            return;
        }
        self.lblErroGer.set_text(ui, "");
        self.btnOkGer.set_text(ui, "Aguarde…");
        self.btnOkGer.set_enabled(ui, false);
        let form = self.form.id;
        ui.background(form, move || tela::executar(modo, campos), move |ui, feito| match feito {
            Ok(mensagem) => {
                let _ = ui.close(form);
                message_dlg(ui, &mensagem, DlgKind::Information, &[ModalResult::Ok], |_, _| {});
                crate::generated::principal::recarregar_gerencia(ui);
            }
            Err(e) => {
                if let Some(c) = FrmGerenciar::components_of(ui, form) {
                    c.lblErroGer.set_text(ui, crate::senha::frase(&e));
                    c.btnOkGer.set_text(ui, modo.botao());
                    c.btnOkGer.set_enabled(ui, true);
                    c.edtSenhaGer.set_text(ui, "");
                    c.edtSenhaGer.set_focus(ui);
                }
            }
        });
    }

    pub fn btnCancelarGer_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let _ = ui.close(self.form.id);
    }
}
