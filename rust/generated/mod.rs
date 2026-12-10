//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/video.rs"]
pub mod video;

#[path = "../src/forms/confirmar.rs"]
pub mod confirmar;

#[path = "../src/forms/senha.rs"]
pub mod senha;

#[path = "../src/forms/dominio.rs"]
pub mod dominio;

#[path = "../src/forms/gerenciar.rs"]
pub mod gerenciar;

#[path = "../src/forms/pessoa.rs"]
pub mod pessoa;

#[path = "../src/forms/regra.rs"]
pub mod regra;

#[path = "../src/forms/maquina_ger.rs"]
pub mod maquina_ger;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.frmPrincipal_show", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_show));
    ui.register_handler("frmPrincipal.btnConectar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnConectar_click));
    ui.register_handler("frmPrincipal.edtEndereco_click", aylis::prelude::instances::form_handler(FrmPrincipal::edtEndereco_click));
    ui.register_handler("frmPrincipal.btnCopiarId_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnCopiarId_click));
    ui.register_handler("frmPrincipal.btnAtualizar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAtualizar_click));
    ui.register_handler("frmPrincipal.btnAtivar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnAtivar_click));
    ui.register_handler("frmPrincipal.btnCopiarEnderecos_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnCopiarEnderecos_click));
    ui.register_handler("frmPrincipal.btnCompartilhar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnCompartilhar_click));
    ui.register_handler("frmPrincipal.btnGerenciar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnGerenciar_click));
    ui.register_handler("frmPrincipal.btnGerenciadorAqui_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnGerenciadorAqui_click));
    ui.register_handler("frmPrincipal.btnContatosAtualizar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnContatosAtualizar_click));
    ui.register_handler("frmPrincipal.btnContatoConectar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnContatoConectar_click));
    ui.register_handler("frmPrincipal.lvContatos_change", aylis::prelude::instances::form_handler(FrmPrincipal::lvContatos_change));
    ui.register_handler("frmPrincipal.lvContatos_dbl_click", aylis::prelude::instances::form_handler(FrmPrincipal::lvContatos_dbl_click));
    ui.register_handler("frmPrincipal.btnGerAtualizar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnGerAtualizar_click));
    ui.register_handler("frmPrincipal.btnMaquinaEditar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnMaquinaEditar_click));
    ui.register_handler("frmPrincipal.btnMaquinaRemover_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnMaquinaRemover_click));
    ui.register_handler("frmPrincipal.btnPessoaNova_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnPessoaNova_click));
    ui.register_handler("frmPrincipal.btnPessoaEditar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnPessoaEditar_click));
    ui.register_handler("frmPrincipal.btnPessoaRemover_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnPessoaRemover_click));
    ui.register_handler("frmPrincipal.btnRegraNova_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnRegraNova_click));
    ui.register_handler("frmPrincipal.btnRegraEditar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnRegraEditar_click));
    ui.register_handler("frmPrincipal.btnRegraRemover_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnRegraRemover_click));
    ui.register_handler("frmPrincipal.btnGerenteAdicionar_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnGerenteAdicionar_click));
    ui.register_handler("frmPrincipal.btnTrocarSenha_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnTrocarSenha_click));
    ui.register_handler("frmPrincipal.btnGerenteRemover_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnGerenteRemover_click));
    ui.register_handler("frmPrincipal.lstRecentes_change", aylis::prelude::instances::form_handler(FrmPrincipal::lstRecentes_change));
    ui.register_form_class("frmVideo", FrmVideo::bind);
    ui.register_handler("frmVideo.frmVideo_show", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_show));
    ui.register_handler("frmVideo.frmVideo_window_created", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_window_created));
    ui.register_handler("frmVideo.frmVideo_close", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_close));
    ui.register_handler("frmVideo.frmVideo_activate", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_activate));
    ui.register_handler("frmVideo.frmVideo_deactivate", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_deactivate));
    ui.register_handler("frmVideo.frmVideo_scale_change", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_scale_change));
    ui.register_handler("frmVideo.frmVideo_resize_end", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_resize_end));
    ui.register_handler("frmVideo.frmVideo_key_down", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_key_down));
    ui.register_handler("frmVideo.frmVideo_key_up", aylis::prelude::instances::form_handler(FrmVideo::frmVideo_key_up));
    ui.register_handler("frmVideo.fvTela_pointer_down", aylis::prelude::instances::form_handler(FrmVideo::fvTela_pointer_down));
    ui.register_handler("frmVideo.fvTela_pointer_up", aylis::prelude::instances::form_handler(FrmVideo::fvTela_pointer_up));
    ui.register_handler("frmVideo.fvTela_pointer_move", aylis::prelude::instances::form_handler(FrmVideo::fvTela_pointer_move));
    ui.register_handler("frmVideo.fvTela_pointer_enter", aylis::prelude::instances::form_handler(FrmVideo::fvTela_pointer_enter));
    ui.register_handler("frmVideo.fvTela_pointer_leave", aylis::prelude::instances::form_handler(FrmVideo::fvTela_pointer_leave));
    ui.register_handler("frmVideo.fvTela_wheel", aylis::prelude::instances::form_handler(FrmVideo::fvTela_wheel));
    ui.register_handler("frmVideo.tmrVideo_timer", aylis::prelude::instances::form_handler(FrmVideo::tmrVideo_timer));
    ui.register_form_class("frmConfirmar", FrmConfirmar::bind);
    ui.register_handler("frmConfirmar.frmConfirmar_show", aylis::prelude::instances::form_handler(FrmConfirmar::frmConfirmar_show));
    ui.register_handler("frmConfirmar.frmConfirmar_window_created", aylis::prelude::instances::form_handler(FrmConfirmar::frmConfirmar_window_created));
    ui.register_handler("frmConfirmar.btnPermitir_click", aylis::prelude::instances::form_handler(FrmConfirmar::btnPermitir_click));
    ui.register_handler("frmConfirmar.btnRecusar_click", aylis::prelude::instances::form_handler(FrmConfirmar::btnRecusar_click));
    ui.register_handler("frmConfirmar.tmrTempo_timer", aylis::prelude::instances::form_handler(FrmConfirmar::tmrTempo_timer));
    ui.register_form_class("frmSenha", FrmSenha::bind);
    ui.register_handler("frmSenha.frmSenha_show", aylis::prelude::instances::form_handler(FrmSenha::frmSenha_show));
    ui.register_handler("frmSenha.frmSenha_window_created", aylis::prelude::instances::form_handler(FrmSenha::frmSenha_window_created));
    ui.register_handler("frmSenha.btnEntrar_click", aylis::prelude::instances::form_handler(FrmSenha::btnEntrar_click));
    ui.register_handler("frmSenha.btnCancelarSenha_click", aylis::prelude::instances::form_handler(FrmSenha::btnCancelarSenha_click));
    ui.register_form_class("frmDominio", FrmDominio::bind);
    ui.register_handler("frmDominio.frmDominio_show", aylis::prelude::instances::form_handler(FrmDominio::frmDominio_show));
    ui.register_handler("frmDominio.frmDominio_window_created", aylis::prelude::instances::form_handler(FrmDominio::frmDominio_window_created));
    ui.register_handler("frmDominio.btnEntrarDominio_click", aylis::prelude::instances::form_handler(FrmDominio::btnEntrarDominio_click));
    ui.register_handler("frmDominio.btnCancelarDominio_click", aylis::prelude::instances::form_handler(FrmDominio::btnCancelarDominio_click));
    ui.register_form_class("frmGerenciar", FrmGerenciar::bind);
    ui.register_handler("frmGerenciar.frmGerenciar_show", aylis::prelude::instances::form_handler(FrmGerenciar::frmGerenciar_show));
    ui.register_handler("frmGerenciar.btnOkGer_click", aylis::prelude::instances::form_handler(FrmGerenciar::btnOkGer_click));
    ui.register_handler("frmGerenciar.btnCancelarGer_click", aylis::prelude::instances::form_handler(FrmGerenciar::btnCancelarGer_click));
    ui.register_form_class("frmPessoa", FrmPessoa::bind);
    ui.register_handler("frmPessoa.frmPessoa_show", aylis::prelude::instances::form_handler(FrmPessoa::frmPessoa_show));
    ui.register_handler("frmPessoa.btnSalvarPessoa_click", aylis::prelude::instances::form_handler(FrmPessoa::btnSalvarPessoa_click));
    ui.register_handler("frmPessoa.btnCancelarPessoa_click", aylis::prelude::instances::form_handler(FrmPessoa::btnCancelarPessoa_click));
    ui.register_form_class("frmRegra", FrmRegra::bind);
    ui.register_handler("frmRegra.frmRegra_show", aylis::prelude::instances::form_handler(FrmRegra::frmRegra_show));
    ui.register_handler("frmRegra.btnSalvarRegra_click", aylis::prelude::instances::form_handler(FrmRegra::btnSalvarRegra_click));
    ui.register_handler("frmRegra.btnCancelarRegra_click", aylis::prelude::instances::form_handler(FrmRegra::btnCancelarRegra_click));
    ui.register_form_class("frmMaquinaGer", FrmMaquinaGer::bind);
    ui.register_handler("frmMaquinaGer.frmMaquinaGer_show", aylis::prelude::instances::form_handler(FrmMaquinaGer::frmMaquinaGer_show));
    ui.register_handler("frmMaquinaGer.btnSalvarMaquinaGer_click", aylis::prelude::instances::form_handler(FrmMaquinaGer::btnSalvarMaquinaGer_click));
    ui.register_handler("frmMaquinaGer.btnCancelarMaquinaGer_click", aylis::prelude::instances::form_handler(FrmMaquinaGer::btnCancelarMaquinaGer_click));
}
