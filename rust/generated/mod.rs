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
}
