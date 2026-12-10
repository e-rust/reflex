//! A janela principal (§5.2): a aba "Conectar" (endereço, Meu ID, opções de
//! imagem) e a aba "Esta máquina" (o serviço daqui, usuários, convite).
//!
//! Os handlers só leem e escrevem a tela: as regras ficam em [`crate::escolha`],
//! [`crate::maquina`] e no viewer; o que bloqueia (pipe do serviço, a conexão)
//! roda fora da thread da tela e volta pelo `post`.

use std::sync::{Arc, OnceLock};

use aylis::prelude::*;
use crate::proto::msg::{Chroma, Refine, RemoteSize};
use crate::viewer::hosts::{ClipboardMode, CursorMode, ViewScale};

use crate::escolha;
use crate::gerencia::proto::{Contato, EstadoGerente, PedidoGerente, Quem};
use crate::gerencia::tela::{self, Modo};
use crate::generated::{ComboBox, FrmPrincipal, FrmPrincipalComponents};
use crate::maquina;
use crate::sessao::{self, Report, ViewOptions};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// Os endereços desta máquina, um por linha: o que o "Copiar" da aba
    /// "Esta máquina" põe no clipboard.
    enderecos: String,
    /// Esta máquina é gerenciada / roda um gerenciador (a seção Gerenciamento).
    gerenciada: bool,
    gerenciador_aqui: bool,
    /// Os contatos da última leitura (a ordem da lista).
    contatos: Vec<Contato>,
    /// O gerenciador, na última leitura do console (a ordem das listas).
    console: Option<EstadoGerente>,
}

/// O item `i` (o `item_index` de uma lista) de `itens`.
fn escolhido<T: Clone>(itens: &[T], i: i64) -> Option<T> {
    usize::try_from(i).ok().and_then(|i| itens.get(i).cloned())
}

/// Lê de novo a seção Gerenciamento da aba "Esta máquina" (fora da tela).
pub fn recarregar_gerencia(ui: &mut Ui) {
    let Some(c) = FrmPrincipal::components(ui) else { return };
    let form = c.form.id;
    c.btnGerenciar.set_enabled(ui, false);
    c.btnGerenciadorAqui.set_enabled(ui, false);
    ui.background(form, tela::ler_secao, move |ui, estado| {
        let s = tela::secao(&estado, crate::auth::gerencia::Agora::local().unix);
        if let Some(c) = FrmPrincipal::components_of(ui, form) {
            c.lblGerencia.set_text(ui, s.texto.as_str());
            c.btnGerenciar.set_text(ui, s.botao);
            c.btnGerenciar.set_enabled(ui, s.pode);
            c.lblGerenciadorAqui.set_text(ui, s.aqui_texto.as_str());
            c.btnGerenciadorAqui.set_text(ui, s.aqui_botao);
            c.btnGerenciadorAqui.set_enabled(ui, s.pode);
            if s.gerenciada {
                let servico = c.lblServico.text(ui);
                c.lblServico.set_text(ui, servico.replace(maquina::SEM_MASTER, ""));
            }
        }
        if let Some(f) = FrmPrincipal::get_mut(ui) {
            f.data.gerenciada = s.gerenciada;
            f.data.gerenciador_aqui = s.tem_aqui;
        }
    });
}

/// Lê de novo o console do gerente (a aba Gerenciamento), fora da tela.
pub fn recarregar_console(ui: &mut Ui) {
    let Some(c) = FrmPrincipal::components(ui) else { return };
    let form = c.form.id;
    c.btnGerAtualizar.set_enabled(ui, false);
    c.lblGerStatus.set_text(ui, "Lendo o gerenciador…");
    ui.background(form, || tela::ler_console(0), move |ui, lido| {
        let Some(c) = FrmPrincipal::components_of(ui, form) else { return };
        c.btnGerAtualizar.set_enabled(ui, true);
        let estado = match lido {
            Ok((estado, log)) => {
                let agora = crate::auth::gerencia::Agora::local().unix;
                c.lblGerStatus.set_text(
                    ui,
                    format!(
                        "{}: {} máquina(s), {} conectada(s) agora, {} pessoa(s), {} regra(s).",
                        estado.nome,
                        estado.maquinas.len(),
                        estado.online.len(),
                        estado.pessoas.len(),
                        estado.regras.len()
                    ),
                );
                c.lvMaquinas.set_items(ui, &tela::itens_maquinas(&estado, agora));
                c.lvPessoas.set_items(ui, &tela::itens_pessoas(&estado));
                c.lvRegras.set_items(ui, &tela::itens_regras(&estado));
                c.lvGerentes.set_items(ui, &tela::itens_gerentes(&estado));
                c.mmoRegistro.set_text(ui, tela::texto_log(&log, tela::data_hora));
                Some(estado)
            }
            Err(e) => {
                c.lblGerStatus.set_text(ui, format!("Não foi possível ler o gerenciador: {}", crate::senha::frase(&e)));
                None
            }
        };
        if let Some(f) = FrmPrincipal::get_mut(ui) {
            f.data.console = estado;
        }
    });
}

/// Manda um pedido ao gerenciador (fora da tela) e relê o console; a recusa
/// aparece num diálogo.
fn pedir_e_recarregar(ui: &mut Ui, form: ComponentId, pedido: PedidoGerente) {
    ui.background(form, move || tela::pedir_um(pedido), move |ui, feito| {
        if let Err(e) = feito {
            message_dlg(ui, &format!("O gerenciador recusou.\n\n{}", crate::senha::frase(&e)), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
        }
        recarregar_console(ui);
    });
}

/// Pergunta antes de `pedido` (Sim / Não).
fn confirmar_e_pedir(ui: &mut Ui, form: ComponentId, pergunta: String, pedido: PedidoGerente) {
    message_dlg(ui, &pergunta, DlgKind::Confirmation, &[ModalResult::Yes, ModalResult::No], move |ui, r| {
        if r == ModalResult::Yes {
            pedir_e_recarregar(ui, form, pedido);
        }
    });
}

/// `reflex --connect <endereço>`: a janela abre já conectando, e fechar o
/// vídeo fecha o app.
static DIRETO: OnceLock<String> = OnceLock::new();

/// Liga o modo `--connect` (antes de subir a interface).
pub fn conectar_direto(endereco: &str) {
    let _ = DIRETO.set(endereco.to_string());
}

/// Uma janela de vídeo fechou: no modo `--connect`, o app termina junto.
pub fn video_fechou(ui: &mut Ui) {
    if DIRETO.get().is_some()
        && let Some(c) = FrmPrincipal::components(ui)
    {
        ui.close(c.form.id);
    }
}

/// Uma lista de opções: os itens (de `all`) e o valor atual escolhido.
fn preencher<T: Copy + PartialEq>(ui: &mut Ui, combo: ComboBox, all: &[T], label: fn(T) -> &'static str, atual: T) {
    combo.set_items(ui, &escolha::items(all, label));
    combo.set_item_index(ui, escolha::index_of(all, &atual));
}

/// O ID de acesso deste viewer (o que se cadastra na outra máquina).
fn meu_id() -> String {
    crate::identity::viewer_cert()
        .map(|c| crate::auth::identity::AccessId::of_cert(&c.cert_der).to_string())
        .unwrap_or_else(|e| format!("indisponível: {e}"))
}

/// Mostra o resumo da aba "Esta máquina".
fn mostrar_maquina(ui: &mut Ui, c: &FrmPrincipalComponents, r: &maquina::Resumo) {
    c.lblServico.set_text(ui, r.servico.as_str());
    c.lblIdMaquina.set_text(ui, r.id.as_str());
    c.lblEnderecos.set_text(ui, r.enderecos.as_str());
    c.btnCopiarEnderecos.set_text(ui, "Copiar");
    c.btnCopiarEnderecos.set_enabled(ui, !r.copiar.is_empty());
    c.lvUsuarios.set_items(ui, &r.usuarios);
    c.lblConvite.set_text(ui, r.convite.as_str());
    c.btnCompartilhar.set_text(ui, r.botao_compartilhar);
    c.btnCompartilhar.set_enabled(ui, r.pode_compartilhar);
    // A escolha vale para o próximo código: com um ativo, fica travada.
    c.chkPerguntar.set_enabled(ui, r.pode_compartilhar && !r.compartilhando);
    c.lyAtivar.set_visible(ui, r.pode_ativar);
    c.btnAtualizar.set_enabled(ui, true);
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    pub fn frmPrincipal_show(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.edtEndereco.set_text(ui, DIRETO.get().cloned().unwrap_or_else(sessao::last_address));
        self.edtMeuId.set_text(ui, meu_id());
        let o = ViewOptions::saved();
        preencher(ui, self.cmbNitidez, &Refine::ALL, Refine::label, o.refine);
        preencher(ui, self.cmbEscala, &ViewScale::ALL, ViewScale::label, o.scale);
        preencher(ui, self.cmbResolucao, &RemoteSize::ALL, RemoteSize::label, o.remote_size);
        preencher(ui, self.cmbCor, &Chroma::ALL, Chroma::label, o.chroma);
        preencher(ui, self.cmbCursor, &CursorMode::ALL, CursorMode::label, o.cursor);
        preencher(ui, self.cmbClipboard, &ClipboardMode::ALL, ClipboardMode::label, o.clipboard);
        self.edtGerenciador.set_text(ui, crate::gerencia::confianca::carregar().endereco);
        recarregar_maquina(ui, self.form.id);
        if DIRETO.get().is_some() {
            self.btnConectar_click(ui, self.btnConectar.id, &EventArgs::None);
        }
    }

    /// Enter no endereço também chega aqui (é o botão padrão).
    pub fn btnConectar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let Some(endereco) = crate::addr::normalize_address(&self.edtEndereco.text(ui)) else {
            self.lblStatus.set_text(ui, "Informe o endereço da máquina.");
            return;
        };
        self.lblStatus.set_text(ui, format!("Conectando a {endereco}…"));
        let opcoes = self.opcoes(ui);
        opcoes.save();
        // O código vale uma vez: sai do campo assim que é usado.
        let credencial = sessao::credencial(&self.edtCodigo.text(ui));
        self.edtCodigo.set_text(ui, "");
        // A linha de status mostra o que a conexão conta (de outra thread, pelo post).
        let (poster, form, status) = (ui.poster(), self.form.id, self.lblStatus);
        let report: Report = Arc::new(move |texto: &str| {
            let texto = texto.to_string();
            poster.post_to(form, move |ui| status.set_text(ui, texto));
        });
        let poster = ui.poster();
        std::thread::spawn(move || sessao::rodar(&endereco, credencial, opcoes, report, poster, crate::generated::video::JANELA));
    }

    pub fn btnCopiarId_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        let id = self.edtMeuId.text(ui);
        clipboard::set_text(ui, &id);
        // No botão: a linha de status fica embaixo do endereço, longe dele.
        self.btnCopiarId.set_text(ui, "Copiado");
    }

    /// O endereço desta máquina, para mandar a quem vai conectar.
    pub fn btnCopiarEnderecos_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        clipboard::set_text(ui, &self.data.enderecos);
        self.btnCopiarEnderecos.set_text(ui, "Copiado");
    }

    pub fn btnAtualizar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        recarregar_maquina(ui, self.form.id);
    }

    pub fn btnCompartilhar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.btnCompartilhar.set_enabled(ui, false);
        let form = self.form.id;
        let perguntar = self.chkPerguntar.checked(ui);
        ui.background(form, move || maquina::alternar_compartilhar(perguntar), move |ui, feito| {
            if let Err(e) = feito {
                message_dlg(ui, &format!("Não foi possível mudar o compartilhamento.\n\n{e}"), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            }
            recarregar_maquina(ui, form);
        });
    }

    /// As opções de imagem escolhidas na tela.
    fn opcoes(&self, ui: &Ui) -> ViewOptions {
        ViewOptions {
            refine: escolha::at(&Refine::ALL, self.cmbNitidez.item_index(ui)),
            scale: escolha::at(&ViewScale::ALL, self.cmbEscala.item_index(ui)),
            remote_size: escolha::at(&RemoteSize::ALL, self.cmbResolucao.item_index(ui)),
            chroma: escolha::at(&Chroma::ALL, self.cmbCor.item_index(ui)),
            cursor: escolha::at(&CursorMode::ALL, self.cmbCursor.item_index(ui)),
            clipboard: escolha::at(&ClipboardMode::ALL, self.cmbClipboard.item_index(ui)),
        }
    }

    /// Liga o acesso a esta máquina (no Windows, o UAC pergunta).
    pub fn btnAtivar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.btnAtivar.set_enabled(ui, false);
        self.lblAtivar.set_text(ui, "Ativando…");
        let form = self.form.id;
        ui.background(form, maquina::ativar, move |ui, feito| {
            if let Some(c) = FrmPrincipal::components_of(ui, form) {
                c.btnAtivar.set_enabled(ui, true);
                c.lblAtivar.set_text(ui, "Deixa esta máquina ser acessada pelo Reflex.");
            }
            if let Err(e) = feito {
                message_dlg(ui, &format!("Não foi possível ativar o acesso.\n\n{e}"), DlgKind::Error, &[ModalResult::Ok], |_, _| {});
            }
            recarregar_maquina(ui, form);
        });
    }

    /// Clicar no endereço abre as últimas conexões embaixo dele.
    pub fn edtEndereco_click(&mut self, ui: &mut Ui, _sender: crate::generated::Edit) {
        let recentes = sessao::recent_addresses();
        if recentes.is_empty() {
            return;
        }
        // Até 6 linhas à vista (as outras rolam), mais o padding do popup e a borda da lista.
        let altura = recentes.len().min(6) as f64 * self.lstRecentes.item_height(ui) + 16.0;
        self.lstRecentes.set_items(ui, &recentes);
        self.lstRecentes.set_item_index(ui, -1);
        self.popRecentes.set_width(ui, self.edtEndereco.width(ui));
        self.popRecentes.set_height(ui, altura);
        if let Err(e) = self.popRecentes.popup(ui, self.edtEndereco) {
            log::warn!("abrir as últimas conexões: {e}");
        }
    }

    /// Uma das últimas conexões escolhida: vai para o campo de endereço.
    pub fn lstRecentes_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListBox, _value: String) {
        let escolhido = usize::try_from(self.lstRecentes.item_index(ui)).ok().and_then(|i| self.lstRecentes.items(ui).into_iter().nth(i));
        let Some(endereco) = escolhido else { return };
        self.edtEndereco.set_text(ui, endereco);
        let _ = self.popRecentes.close(ui);
        self.edtEndereco.set_focus(ui);
    }

    /// Entra num gerenciador ou sai dele (as duas com a senha do gerenciador).
    pub fn btnGerenciar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::gerenciar::abrir(ui, if self.data.gerenciada { Modo::Sair } else { Modo::Entrar });
    }

    /// Cria o gerenciador nesta máquina, ou o desliga.
    pub fn btnGerenciadorAqui_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::gerenciar::abrir(ui, if self.data.gerenciador_aqui { Modo::Apagar } else { Modo::Criar });
    }

    /// As máquinas liberadas para este viewer, segundo o gerenciador.
    pub fn btnContatosAtualizar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let endereco = self.edtGerenciador.text(ui);
        self.btnContatosAtualizar.set_enabled(ui, false);
        self.btnContatoConectar.set_enabled(ui, false);
        self.lblContatos.set_text(ui, "Buscando…");
        let form = self.form.id;
        ui.background(form, move || tela::ler_contatos(&endereco), move |ui, lido| {
            let Some(c) = FrmPrincipal::components_of(ui, form) else { return };
            c.btnContatosAtualizar.set_enabled(ui, true);
            let contatos = match lido {
                Ok(contatos) => {
                    let texto = match contatos.len() {
                        0 => "Nenhuma máquina liberada para você. Peça ao gerente que cadastre o seu ID (aba Conectar) numa regra.".to_string(),
                        n => format!("{n} máquina(s). Dois cliques (ou Conectar) para entrar."),
                    };
                    c.lblContatos.set_text(ui, texto);
                    c.lvContatos.set_items(ui, &tela::itens_contatos(&contatos));
                    contatos
                }
                Err(e) => {
                    c.lblContatos.set_text(ui, format!("Não foi possível falar com o gerenciador: {}", crate::senha::frase(&e)));
                    c.lvContatos.set_items(ui, &[]);
                    Vec::new()
                }
            };
            if let Some(f) = FrmPrincipal::get_mut(ui) {
                f.data.contatos = contatos;
            }
        });
    }

    pub fn btnContatoConectar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.conectar_contato(ui);
    }

    pub fn lvContatos_change(&mut self, ui: &mut Ui, _sender: crate::generated::ListView, value: i64) {
        self.btnContatoConectar.set_enabled(ui, escolhido(&self.data.contatos, value).is_some());
    }

    pub fn lvContatos_dbl_click(&mut self, ui: &mut Ui, _sender: crate::generated::ListView, _value: aylis::prelude::PointerEvent) {
        self.conectar_contato(ui);
    }

    /// Conecta ao contato escolhido pela aba Conectar (com as opções de lá). O
    /// ID que o gerenciador informou fica salvo para conferir a máquina.
    fn conectar_contato(&mut self, ui: &mut Ui) {
        let Some(contato) = escolhido(&self.data.contatos, self.lvContatos.item_index(ui)) else { return };
        let endereco = tela::endereco_do_contato(&contato);
        if let Some(normal) = crate::addr::normalize_address(&endereco) {
            crate::gerencia::confianca::semear_host(&normal.to_string(), &contato.nome, &contato.impressao);
        }
        self.edtEndereco.set_text(ui, endereco);
        self.tabPrincipal.set_tab_index(ui, 0);
        self.btnConectar_click(ui, self.btnConectar.id, &EventArgs::None);
    }

    pub fn btnGerAtualizar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        recarregar_console(ui);
    }

    fn maquina_escolhida(&self, ui: &Ui) -> Option<crate::gerencia::proto::Maquina> {
        escolhido(&self.data.console.as_ref()?.maquinas, self.lvMaquinas.item_index(ui))
    }

    fn pessoa_escolhida(&self, ui: &Ui) -> Option<crate::gerencia::proto::Pessoa> {
        escolhido(&self.data.console.as_ref()?.pessoas, self.lvPessoas.item_index(ui))
    }

    fn regra_escolhida(&self, ui: &Ui) -> Option<crate::gerencia::proto::Regra> {
        escolhido(&self.data.console.as_ref()?.regras, self.lvRegras.item_index(ui))
    }

    pub fn btnMaquinaEditar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(m) = self.maquina_escolhida(ui) {
            crate::generated::maquina_ger::abrir(ui, m);
        }
    }

    pub fn btnMaquinaRemover_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(m) = self.maquina_escolhida(ui) else { return };
        let pergunta = format!("Tirar {} do gerenciamento?\n\nA máquina volta ao modo de sempre, sem nenhum usuário cadastrado (se estiver desligada, ao se conectar de novo).", m.nome);
        confirmar_e_pedir(ui, self.form.id, pergunta, PedidoGerente::RemoverMaquina(m.id));
    }

    pub fn btnPessoaNova_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.console.is_some() {
            crate::generated::pessoa::abrir(ui, None);
        }
    }

    pub fn btnPessoaEditar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let Some(p) = self.pessoa_escolhida(ui) {
            crate::generated::pessoa::abrir(ui, Some(p));
        }
    }

    pub fn btnPessoaRemover_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.pessoa_escolhida(ui) else { return };
        let regras = self.data.console.as_ref().map_or(0, |e| e.regras.iter().filter(|r| r.quem == Quem::Pessoa(p.id)).count());
        let pergunta = format!("Remover {}? As {regras} regra(s) dela também saem, e ela perde o acesso às máquinas.", p.nome);
        confirmar_e_pedir(ui, self.form.id, pergunta, PedidoGerente::RemoverPessoa(p.id));
    }

    pub fn btnRegraNova_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(e) = self.data.console.clone() {
            crate::generated::regra::abrir(ui, e, None);
        }
    }

    pub fn btnRegraEditar_click(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        if let (Some(e), Some(r)) = (self.data.console.clone(), self.regra_escolhida(ui)) {
            crate::generated::regra::abrir(ui, e, Some(r));
        }
    }

    pub fn btnRegraRemover_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(r) = self.regra_escolhida(ui) else { return };
        let Some(e) = &self.data.console else { return };
        let pergunta = format!("Remover a regra \"{}\"?", crate::gerencia::base::descrever_regra(e, &r));
        confirmar_e_pedir(ui, self.form.id, pergunta, PedidoGerente::RemoverRegra(r.id));
    }

    pub fn btnGerenteAdicionar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let texto = self.edtGerenteNovo.text(ui);
        let Some(id) = crate::auth::identity::AccessId::parse(texto.trim()) else {
            message_dlg(ui, "Informe o ID do viewer do novo gerente (o \"Meu ID\" da aba Conectar dele).", DlgKind::Warning, &[ModalResult::Ok], |_, _| {});
            return;
        };
        self.edtGerenteNovo.set_text(ui, "");
        pedir_e_recarregar(ui, self.form.id, PedidoGerente::AdicionarGerente(id));
    }

    pub fn btnTrocarSenha_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        crate::generated::gerenciar::abrir(ui, Modo::TrocarSenha);
    }

    pub fn btnGerenteRemover_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(e) = &self.data.console else { return };
        let Some(id) = escolhido(&e.gerentes, self.lvGerentes.item_index(ui)) else { return };
        let pergunta = format!("Tirar {id} dos gerentes? (O último gerente não sai.)");
        confirmar_e_pedir(ui, self.form.id, pergunta, PedidoGerente::RemoverGerente(id));
    }
}

/// Relê o serviço (fora da tela: o pipe pode demorar) e mostra na aba "Esta máquina"
/// do form `form`.
fn recarregar_maquina(ui: &mut Ui, form: ComponentId) {
    if let Some(c) = FrmPrincipal::components_of(ui, form) {
        c.btnAtualizar.set_enabled(ui, false);
    }
    recarregar_gerencia(ui);
    ui.background(form, maquina::ler, move |ui, leitura| {
        let mut r = maquina::resumo(&leitura);
        // Numa máquina gerenciada, quem administra é o gerenciador.
        if FrmPrincipal::get_mut(ui).is_some_and(|f| f.data.gerenciada) {
            r.servico = r.servico.replace(maquina::SEM_MASTER, "");
        }
        if let Some(c) = FrmPrincipal::components_of(ui, form) {
            mostrar_maquina(ui, &c, &r);
        }
        if let Some(f) = FrmPrincipal::get_mut(ui) {
            f.data.enderecos = r.copiar;
        }
    });
}
