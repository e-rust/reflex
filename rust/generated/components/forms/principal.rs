
/// O form frmPrincipal: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPrincipal {
    pub form: Form,
    pub tabPrincipal: TabControl,
    pub tabConectar: TabItem,
    pub lblTituloConectar: Label,
    pub lblEndereco: Label,
    pub lyEndereco: Layout,
    pub btnConectar: Button,
    pub edtEndereco: Edit,
    pub lblStatus: Label,
    pub lblCodigo: Label,
    pub edtCodigo: Edit,
    pub lblMeuId: Label,
    pub lyMeuId: Layout,
    pub btnCopiarId: Button,
    pub edtMeuId: Edit,
    pub lblOpcoes: Label,
    pub lyNitidez: Layout,
    pub lblNitidez: Label,
    pub cmbNitidez: ComboBox,
    pub lyEscala: Layout,
    pub lblEscala: Label,
    pub cmbEscala: ComboBox,
    pub lyResolucao: Layout,
    pub lblResolucao: Label,
    pub cmbResolucao: ComboBox,
    pub lyCor: Layout,
    pub lblCor: Label,
    pub cmbCor: ComboBox,
    pub lyCursor: Layout,
    pub lblCursor: Label,
    pub cmbCursor: ComboBox,
    pub lyClipboard: Layout,
    pub lblClipboard: Label,
    pub cmbClipboard: ComboBox,
    pub tabMaquina: TabItem,
    pub lyTituloMaquina: Layout,
    pub btnAtualizar: Button,
    pub lblTituloMaquina: Label,
    pub lblServico: Label,
    pub lyAtivar: Layout,
    pub btnAtivar: Button,
    pub lblAtivar: Label,
    pub lblIdMaquina: Label,
    pub lyEnderecos: Layout,
    pub lblEnderecos: Label,
    pub btnCopiarEnderecos: Button,
    pub lblUsuarios: Label,
    pub lvUsuarios: ListView,
    pub chkPerguntar: CheckBox,
    pub lyCompartilhar: Layout,
    pub btnCompartilhar: Button,
    pub lblConvite: Label,
    pub lblGerenciaTitulo: Label,
    pub lblGerencia: Label,
    pub lblGerenciadorAqui: Label,
    pub lyGerencia: Layout,
    pub btnGerenciar: Button,
    pub btnGerenciadorAqui: Button,
    pub tabContatos: TabItem,
    pub lblTituloContatos: Label,
    pub lblExplicaContatos: Label,
    pub lblGerenciadorContatos: Label,
    pub lyGerenciadorContatos: Layout,
    pub btnContatosAtualizar: Button,
    pub edtGerenciador: Edit,
    pub lblContatos: Label,
    pub lyContatoBotoes: Layout,
    pub btnContatoConectar: Button,
    pub lvContatos: ListView,
    pub tabGerenciamento: TabItem,
    pub lyTituloGer: Layout,
    pub btnGerAtualizar: Button,
    pub lblTituloGer: Label,
    pub lblGerStatus: Label,
    pub tabGer: TabControl,
    pub tabGerMaquinas: TabItem,
    pub lyMaquinaBotoes: Layout,
    pub btnMaquinaEditar: Button,
    pub btnMaquinaRemover: Button,
    pub lvMaquinas: ListView,
    pub tabGerPessoas: TabItem,
    pub lyPessoaBotoes: Layout,
    pub btnPessoaNova: Button,
    pub btnPessoaEditar: Button,
    pub btnPessoaRemover: Button,
    pub lvPessoas: ListView,
    pub tabGerRegras: TabItem,
    pub lyRegraBotoes: Layout,
    pub btnRegraNova: Button,
    pub btnRegraEditar: Button,
    pub btnRegraRemover: Button,
    pub lvRegras: ListView,
    pub tabGerRegistro: TabItem,
    pub mmoRegistro: Memo,
    pub tabGerAjustes: TabItem,
    pub lyGerenteNovo: Layout,
    pub btnGerenteAdicionar: Button,
    pub edtGerenteNovo: Edit,
    pub lyGerenteBotoes: Layout,
    pub btnTrocarSenha: Button,
    pub btnGerenteRemover: Button,
    pub lvGerentes: ListView,
    pub popRecentes: Popover,
    pub lstRecentes: ListBox,
    pub data: super::principal::Data,
}

/// Os componentes do frmPrincipal sem o estado, para o código fora dos handlers
/// (`FrmPrincipal::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPrincipalComponents {
    pub form: Form,
    pub tabPrincipal: TabControl,
    pub tabConectar: TabItem,
    pub lblTituloConectar: Label,
    pub lblEndereco: Label,
    pub lyEndereco: Layout,
    pub btnConectar: Button,
    pub edtEndereco: Edit,
    pub lblStatus: Label,
    pub lblCodigo: Label,
    pub edtCodigo: Edit,
    pub lblMeuId: Label,
    pub lyMeuId: Layout,
    pub btnCopiarId: Button,
    pub edtMeuId: Edit,
    pub lblOpcoes: Label,
    pub lyNitidez: Layout,
    pub lblNitidez: Label,
    pub cmbNitidez: ComboBox,
    pub lyEscala: Layout,
    pub lblEscala: Label,
    pub cmbEscala: ComboBox,
    pub lyResolucao: Layout,
    pub lblResolucao: Label,
    pub cmbResolucao: ComboBox,
    pub lyCor: Layout,
    pub lblCor: Label,
    pub cmbCor: ComboBox,
    pub lyCursor: Layout,
    pub lblCursor: Label,
    pub cmbCursor: ComboBox,
    pub lyClipboard: Layout,
    pub lblClipboard: Label,
    pub cmbClipboard: ComboBox,
    pub tabMaquina: TabItem,
    pub lyTituloMaquina: Layout,
    pub btnAtualizar: Button,
    pub lblTituloMaquina: Label,
    pub lblServico: Label,
    pub lyAtivar: Layout,
    pub btnAtivar: Button,
    pub lblAtivar: Label,
    pub lblIdMaquina: Label,
    pub lyEnderecos: Layout,
    pub lblEnderecos: Label,
    pub btnCopiarEnderecos: Button,
    pub lblUsuarios: Label,
    pub lvUsuarios: ListView,
    pub chkPerguntar: CheckBox,
    pub lyCompartilhar: Layout,
    pub btnCompartilhar: Button,
    pub lblConvite: Label,
    pub lblGerenciaTitulo: Label,
    pub lblGerencia: Label,
    pub lblGerenciadorAqui: Label,
    pub lyGerencia: Layout,
    pub btnGerenciar: Button,
    pub btnGerenciadorAqui: Button,
    pub tabContatos: TabItem,
    pub lblTituloContatos: Label,
    pub lblExplicaContatos: Label,
    pub lblGerenciadorContatos: Label,
    pub lyGerenciadorContatos: Layout,
    pub btnContatosAtualizar: Button,
    pub edtGerenciador: Edit,
    pub lblContatos: Label,
    pub lyContatoBotoes: Layout,
    pub btnContatoConectar: Button,
    pub lvContatos: ListView,
    pub tabGerenciamento: TabItem,
    pub lyTituloGer: Layout,
    pub btnGerAtualizar: Button,
    pub lblTituloGer: Label,
    pub lblGerStatus: Label,
    pub tabGer: TabControl,
    pub tabGerMaquinas: TabItem,
    pub lyMaquinaBotoes: Layout,
    pub btnMaquinaEditar: Button,
    pub btnMaquinaRemover: Button,
    pub lvMaquinas: ListView,
    pub tabGerPessoas: TabItem,
    pub lyPessoaBotoes: Layout,
    pub btnPessoaNova: Button,
    pub btnPessoaEditar: Button,
    pub btnPessoaRemover: Button,
    pub lvPessoas: ListView,
    pub tabGerRegras: TabItem,
    pub lyRegraBotoes: Layout,
    pub btnRegraNova: Button,
    pub btnRegraEditar: Button,
    pub btnRegraRemover: Button,
    pub lvRegras: ListView,
    pub tabGerRegistro: TabItem,
    pub mmoRegistro: Memo,
    pub tabGerAjustes: TabItem,
    pub lyGerenteNovo: Layout,
    pub btnGerenteAdicionar: Button,
    pub edtGerenteNovo: Edit,
    pub lyGerenteBotoes: Layout,
    pub btnTrocarSenha: Button,
    pub btnGerenteRemover: Button,
    pub lvGerentes: ListView,
    pub popRecentes: Popover,
    pub lstRecentes: ListBox,
}

impl std::ops::Deref for FrmPrincipal {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPrincipal {
    /// Monta a instância de um frmPrincipal recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            tabPrincipal: TabControl { id: handles::resolve(ui, root, "tabPrincipal", "TabControl", &mut problems) },
            tabConectar: TabItem { id: handles::resolve(ui, root, "tabConectar", "TabItem", &mut problems) },
            lblTituloConectar: Label { id: handles::resolve(ui, root, "lblTituloConectar", "Label", &mut problems) },
            lblEndereco: Label { id: handles::resolve(ui, root, "lblEndereco", "Label", &mut problems) },
            lyEndereco: Layout { id: handles::resolve(ui, root, "lyEndereco", "Layout", &mut problems) },
            btnConectar: Button { id: handles::resolve(ui, root, "btnConectar", "Button", &mut problems) },
            edtEndereco: Edit { id: handles::resolve(ui, root, "edtEndereco", "Edit", &mut problems) },
            lblStatus: Label { id: handles::resolve(ui, root, "lblStatus", "Label", &mut problems) },
            lblCodigo: Label { id: handles::resolve(ui, root, "lblCodigo", "Label", &mut problems) },
            edtCodigo: Edit { id: handles::resolve(ui, root, "edtCodigo", "Edit", &mut problems) },
            lblMeuId: Label { id: handles::resolve(ui, root, "lblMeuId", "Label", &mut problems) },
            lyMeuId: Layout { id: handles::resolve(ui, root, "lyMeuId", "Layout", &mut problems) },
            btnCopiarId: Button { id: handles::resolve(ui, root, "btnCopiarId", "Button", &mut problems) },
            edtMeuId: Edit { id: handles::resolve(ui, root, "edtMeuId", "Edit", &mut problems) },
            lblOpcoes: Label { id: handles::resolve(ui, root, "lblOpcoes", "Label", &mut problems) },
            lyNitidez: Layout { id: handles::resolve(ui, root, "lyNitidez", "Layout", &mut problems) },
            lblNitidez: Label { id: handles::resolve(ui, root, "lblNitidez", "Label", &mut problems) },
            cmbNitidez: ComboBox { id: handles::resolve(ui, root, "cmbNitidez", "ComboBox", &mut problems) },
            lyEscala: Layout { id: handles::resolve(ui, root, "lyEscala", "Layout", &mut problems) },
            lblEscala: Label { id: handles::resolve(ui, root, "lblEscala", "Label", &mut problems) },
            cmbEscala: ComboBox { id: handles::resolve(ui, root, "cmbEscala", "ComboBox", &mut problems) },
            lyResolucao: Layout { id: handles::resolve(ui, root, "lyResolucao", "Layout", &mut problems) },
            lblResolucao: Label { id: handles::resolve(ui, root, "lblResolucao", "Label", &mut problems) },
            cmbResolucao: ComboBox { id: handles::resolve(ui, root, "cmbResolucao", "ComboBox", &mut problems) },
            lyCor: Layout { id: handles::resolve(ui, root, "lyCor", "Layout", &mut problems) },
            lblCor: Label { id: handles::resolve(ui, root, "lblCor", "Label", &mut problems) },
            cmbCor: ComboBox { id: handles::resolve(ui, root, "cmbCor", "ComboBox", &mut problems) },
            lyCursor: Layout { id: handles::resolve(ui, root, "lyCursor", "Layout", &mut problems) },
            lblCursor: Label { id: handles::resolve(ui, root, "lblCursor", "Label", &mut problems) },
            cmbCursor: ComboBox { id: handles::resolve(ui, root, "cmbCursor", "ComboBox", &mut problems) },
            lyClipboard: Layout { id: handles::resolve(ui, root, "lyClipboard", "Layout", &mut problems) },
            lblClipboard: Label { id: handles::resolve(ui, root, "lblClipboard", "Label", &mut problems) },
            cmbClipboard: ComboBox { id: handles::resolve(ui, root, "cmbClipboard", "ComboBox", &mut problems) },
            tabMaquina: TabItem { id: handles::resolve(ui, root, "tabMaquina", "TabItem", &mut problems) },
            lyTituloMaquina: Layout { id: handles::resolve(ui, root, "lyTituloMaquina", "Layout", &mut problems) },
            btnAtualizar: Button { id: handles::resolve(ui, root, "btnAtualizar", "Button", &mut problems) },
            lblTituloMaquina: Label { id: handles::resolve(ui, root, "lblTituloMaquina", "Label", &mut problems) },
            lblServico: Label { id: handles::resolve(ui, root, "lblServico", "Label", &mut problems) },
            lyAtivar: Layout { id: handles::resolve(ui, root, "lyAtivar", "Layout", &mut problems) },
            btnAtivar: Button { id: handles::resolve(ui, root, "btnAtivar", "Button", &mut problems) },
            lblAtivar: Label { id: handles::resolve(ui, root, "lblAtivar", "Label", &mut problems) },
            lblIdMaquina: Label { id: handles::resolve(ui, root, "lblIdMaquina", "Label", &mut problems) },
            lyEnderecos: Layout { id: handles::resolve(ui, root, "lyEnderecos", "Layout", &mut problems) },
            lblEnderecos: Label { id: handles::resolve(ui, root, "lblEnderecos", "Label", &mut problems) },
            btnCopiarEnderecos: Button { id: handles::resolve(ui, root, "btnCopiarEnderecos", "Button", &mut problems) },
            lblUsuarios: Label { id: handles::resolve(ui, root, "lblUsuarios", "Label", &mut problems) },
            lvUsuarios: ListView { id: handles::resolve(ui, root, "lvUsuarios", "ListView", &mut problems) },
            chkPerguntar: CheckBox { id: handles::resolve(ui, root, "chkPerguntar", "CheckBox", &mut problems) },
            lyCompartilhar: Layout { id: handles::resolve(ui, root, "lyCompartilhar", "Layout", &mut problems) },
            btnCompartilhar: Button { id: handles::resolve(ui, root, "btnCompartilhar", "Button", &mut problems) },
            lblConvite: Label { id: handles::resolve(ui, root, "lblConvite", "Label", &mut problems) },
            lblGerenciaTitulo: Label { id: handles::resolve(ui, root, "lblGerenciaTitulo", "Label", &mut problems) },
            lblGerencia: Label { id: handles::resolve(ui, root, "lblGerencia", "Label", &mut problems) },
            lblGerenciadorAqui: Label { id: handles::resolve(ui, root, "lblGerenciadorAqui", "Label", &mut problems) },
            lyGerencia: Layout { id: handles::resolve(ui, root, "lyGerencia", "Layout", &mut problems) },
            btnGerenciar: Button { id: handles::resolve(ui, root, "btnGerenciar", "Button", &mut problems) },
            btnGerenciadorAqui: Button { id: handles::resolve(ui, root, "btnGerenciadorAqui", "Button", &mut problems) },
            tabContatos: TabItem { id: handles::resolve(ui, root, "tabContatos", "TabItem", &mut problems) },
            lblTituloContatos: Label { id: handles::resolve(ui, root, "lblTituloContatos", "Label", &mut problems) },
            lblExplicaContatos: Label { id: handles::resolve(ui, root, "lblExplicaContatos", "Label", &mut problems) },
            lblGerenciadorContatos: Label { id: handles::resolve(ui, root, "lblGerenciadorContatos", "Label", &mut problems) },
            lyGerenciadorContatos: Layout { id: handles::resolve(ui, root, "lyGerenciadorContatos", "Layout", &mut problems) },
            btnContatosAtualizar: Button { id: handles::resolve(ui, root, "btnContatosAtualizar", "Button", &mut problems) },
            edtGerenciador: Edit { id: handles::resolve(ui, root, "edtGerenciador", "Edit", &mut problems) },
            lblContatos: Label { id: handles::resolve(ui, root, "lblContatos", "Label", &mut problems) },
            lyContatoBotoes: Layout { id: handles::resolve(ui, root, "lyContatoBotoes", "Layout", &mut problems) },
            btnContatoConectar: Button { id: handles::resolve(ui, root, "btnContatoConectar", "Button", &mut problems) },
            lvContatos: ListView { id: handles::resolve(ui, root, "lvContatos", "ListView", &mut problems) },
            tabGerenciamento: TabItem { id: handles::resolve(ui, root, "tabGerenciamento", "TabItem", &mut problems) },
            lyTituloGer: Layout { id: handles::resolve(ui, root, "lyTituloGer", "Layout", &mut problems) },
            btnGerAtualizar: Button { id: handles::resolve(ui, root, "btnGerAtualizar", "Button", &mut problems) },
            lblTituloGer: Label { id: handles::resolve(ui, root, "lblTituloGer", "Label", &mut problems) },
            lblGerStatus: Label { id: handles::resolve(ui, root, "lblGerStatus", "Label", &mut problems) },
            tabGer: TabControl { id: handles::resolve(ui, root, "tabGer", "TabControl", &mut problems) },
            tabGerMaquinas: TabItem { id: handles::resolve(ui, root, "tabGerMaquinas", "TabItem", &mut problems) },
            lyMaquinaBotoes: Layout { id: handles::resolve(ui, root, "lyMaquinaBotoes", "Layout", &mut problems) },
            btnMaquinaEditar: Button { id: handles::resolve(ui, root, "btnMaquinaEditar", "Button", &mut problems) },
            btnMaquinaRemover: Button { id: handles::resolve(ui, root, "btnMaquinaRemover", "Button", &mut problems) },
            lvMaquinas: ListView { id: handles::resolve(ui, root, "lvMaquinas", "ListView", &mut problems) },
            tabGerPessoas: TabItem { id: handles::resolve(ui, root, "tabGerPessoas", "TabItem", &mut problems) },
            lyPessoaBotoes: Layout { id: handles::resolve(ui, root, "lyPessoaBotoes", "Layout", &mut problems) },
            btnPessoaNova: Button { id: handles::resolve(ui, root, "btnPessoaNova", "Button", &mut problems) },
            btnPessoaEditar: Button { id: handles::resolve(ui, root, "btnPessoaEditar", "Button", &mut problems) },
            btnPessoaRemover: Button { id: handles::resolve(ui, root, "btnPessoaRemover", "Button", &mut problems) },
            lvPessoas: ListView { id: handles::resolve(ui, root, "lvPessoas", "ListView", &mut problems) },
            tabGerRegras: TabItem { id: handles::resolve(ui, root, "tabGerRegras", "TabItem", &mut problems) },
            lyRegraBotoes: Layout { id: handles::resolve(ui, root, "lyRegraBotoes", "Layout", &mut problems) },
            btnRegraNova: Button { id: handles::resolve(ui, root, "btnRegraNova", "Button", &mut problems) },
            btnRegraEditar: Button { id: handles::resolve(ui, root, "btnRegraEditar", "Button", &mut problems) },
            btnRegraRemover: Button { id: handles::resolve(ui, root, "btnRegraRemover", "Button", &mut problems) },
            lvRegras: ListView { id: handles::resolve(ui, root, "lvRegras", "ListView", &mut problems) },
            tabGerRegistro: TabItem { id: handles::resolve(ui, root, "tabGerRegistro", "TabItem", &mut problems) },
            mmoRegistro: Memo { id: handles::resolve(ui, root, "mmoRegistro", "Memo", &mut problems) },
            tabGerAjustes: TabItem { id: handles::resolve(ui, root, "tabGerAjustes", "TabItem", &mut problems) },
            lyGerenteNovo: Layout { id: handles::resolve(ui, root, "lyGerenteNovo", "Layout", &mut problems) },
            btnGerenteAdicionar: Button { id: handles::resolve(ui, root, "btnGerenteAdicionar", "Button", &mut problems) },
            edtGerenteNovo: Edit { id: handles::resolve(ui, root, "edtGerenteNovo", "Edit", &mut problems) },
            lyGerenteBotoes: Layout { id: handles::resolve(ui, root, "lyGerenteBotoes", "Layout", &mut problems) },
            btnTrocarSenha: Button { id: handles::resolve(ui, root, "btnTrocarSenha", "Button", &mut problems) },
            btnGerenteRemover: Button { id: handles::resolve(ui, root, "btnGerenteRemover", "Button", &mut problems) },
            lvGerentes: ListView { id: handles::resolve(ui, root, "lvGerentes", "ListView", &mut problems) },
            popRecentes: Popover { id: handles::resolve(ui, root, "popRecentes", "Popover", &mut problems) },
            lstRecentes: ListBox { id: handles::resolve(ui, root, "lstRecentes", "ListBox", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPrincipal não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPrincipalComponents {
            form: instance.form,
            tabPrincipal: instance.tabPrincipal,
            tabConectar: instance.tabConectar,
            lblTituloConectar: instance.lblTituloConectar,
            lblEndereco: instance.lblEndereco,
            lyEndereco: instance.lyEndereco,
            btnConectar: instance.btnConectar,
            edtEndereco: instance.edtEndereco,
            lblStatus: instance.lblStatus,
            lblCodigo: instance.lblCodigo,
            edtCodigo: instance.edtCodigo,
            lblMeuId: instance.lblMeuId,
            lyMeuId: instance.lyMeuId,
            btnCopiarId: instance.btnCopiarId,
            edtMeuId: instance.edtMeuId,
            lblOpcoes: instance.lblOpcoes,
            lyNitidez: instance.lyNitidez,
            lblNitidez: instance.lblNitidez,
            cmbNitidez: instance.cmbNitidez,
            lyEscala: instance.lyEscala,
            lblEscala: instance.lblEscala,
            cmbEscala: instance.cmbEscala,
            lyResolucao: instance.lyResolucao,
            lblResolucao: instance.lblResolucao,
            cmbResolucao: instance.cmbResolucao,
            lyCor: instance.lyCor,
            lblCor: instance.lblCor,
            cmbCor: instance.cmbCor,
            lyCursor: instance.lyCursor,
            lblCursor: instance.lblCursor,
            cmbCursor: instance.cmbCursor,
            lyClipboard: instance.lyClipboard,
            lblClipboard: instance.lblClipboard,
            cmbClipboard: instance.cmbClipboard,
            tabMaquina: instance.tabMaquina,
            lyTituloMaquina: instance.lyTituloMaquina,
            btnAtualizar: instance.btnAtualizar,
            lblTituloMaquina: instance.lblTituloMaquina,
            lblServico: instance.lblServico,
            lyAtivar: instance.lyAtivar,
            btnAtivar: instance.btnAtivar,
            lblAtivar: instance.lblAtivar,
            lblIdMaquina: instance.lblIdMaquina,
            lyEnderecos: instance.lyEnderecos,
            lblEnderecos: instance.lblEnderecos,
            btnCopiarEnderecos: instance.btnCopiarEnderecos,
            lblUsuarios: instance.lblUsuarios,
            lvUsuarios: instance.lvUsuarios,
            chkPerguntar: instance.chkPerguntar,
            lyCompartilhar: instance.lyCompartilhar,
            btnCompartilhar: instance.btnCompartilhar,
            lblConvite: instance.lblConvite,
            lblGerenciaTitulo: instance.lblGerenciaTitulo,
            lblGerencia: instance.lblGerencia,
            lblGerenciadorAqui: instance.lblGerenciadorAqui,
            lyGerencia: instance.lyGerencia,
            btnGerenciar: instance.btnGerenciar,
            btnGerenciadorAqui: instance.btnGerenciadorAqui,
            tabContatos: instance.tabContatos,
            lblTituloContatos: instance.lblTituloContatos,
            lblExplicaContatos: instance.lblExplicaContatos,
            lblGerenciadorContatos: instance.lblGerenciadorContatos,
            lyGerenciadorContatos: instance.lyGerenciadorContatos,
            btnContatosAtualizar: instance.btnContatosAtualizar,
            edtGerenciador: instance.edtGerenciador,
            lblContatos: instance.lblContatos,
            lyContatoBotoes: instance.lyContatoBotoes,
            btnContatoConectar: instance.btnContatoConectar,
            lvContatos: instance.lvContatos,
            tabGerenciamento: instance.tabGerenciamento,
            lyTituloGer: instance.lyTituloGer,
            btnGerAtualizar: instance.btnGerAtualizar,
            lblTituloGer: instance.lblTituloGer,
            lblGerStatus: instance.lblGerStatus,
            tabGer: instance.tabGer,
            tabGerMaquinas: instance.tabGerMaquinas,
            lyMaquinaBotoes: instance.lyMaquinaBotoes,
            btnMaquinaEditar: instance.btnMaquinaEditar,
            btnMaquinaRemover: instance.btnMaquinaRemover,
            lvMaquinas: instance.lvMaquinas,
            tabGerPessoas: instance.tabGerPessoas,
            lyPessoaBotoes: instance.lyPessoaBotoes,
            btnPessoaNova: instance.btnPessoaNova,
            btnPessoaEditar: instance.btnPessoaEditar,
            btnPessoaRemover: instance.btnPessoaRemover,
            lvPessoas: instance.lvPessoas,
            tabGerRegras: instance.tabGerRegras,
            lyRegraBotoes: instance.lyRegraBotoes,
            btnRegraNova: instance.btnRegraNova,
            btnRegraEditar: instance.btnRegraEditar,
            btnRegraRemover: instance.btnRegraRemover,
            lvRegras: instance.lvRegras,
            tabGerRegistro: instance.tabGerRegistro,
            mmoRegistro: instance.mmoRegistro,
            tabGerAjustes: instance.tabGerAjustes,
            lyGerenteNovo: instance.lyGerenteNovo,
            btnGerenteAdicionar: instance.btnGerenteAdicionar,
            edtGerenteNovo: instance.edtGerenteNovo,
            lyGerenteBotoes: instance.lyGerenteBotoes,
            btnTrocarSenha: instance.btnTrocarSenha,
            btnGerenteRemover: instance.btnGerenteRemover,
            lvGerentes: instance.lvGerentes,
            popRecentes: instance.popRecentes,
            lstRecentes: instance.lstRecentes,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPrincipal aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPrincipal chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPrincipalComponents> {
        ui.form_components(ui.find_path("frmPrincipal")?)
    }

    /// Cria o frmPrincipal (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPrincipal")
    }

    /// Cria mais um frmPrincipal dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPrincipal`, `frmPrincipal2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPrincipalComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPrincipal")?;
        let name = ui.free_name_in(parent, "frmPrincipal");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmPrincipal (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPrincipalComponents> {
        ui.form_components(root)
    }

    /// O frmPrincipal aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPrincipal, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPrincipal> {
        ui.form_instance(ui.find_path("frmPrincipal")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPrincipal> {
        let form = ui.find_path("frmPrincipal")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnConectar" => Some(self.btnConectar),
            "btnCopiarId" => Some(self.btnCopiarId),
            "btnAtualizar" => Some(self.btnAtualizar),
            "btnAtivar" => Some(self.btnAtivar),
            "btnCopiarEnderecos" => Some(self.btnCopiarEnderecos),
            "btnCompartilhar" => Some(self.btnCompartilhar),
            "btnGerenciar" => Some(self.btnGerenciar),
            "btnGerenciadorAqui" => Some(self.btnGerenciadorAqui),
            "btnContatosAtualizar" => Some(self.btnContatosAtualizar),
            "btnContatoConectar" => Some(self.btnContatoConectar),
            "btnGerAtualizar" => Some(self.btnGerAtualizar),
            "btnMaquinaEditar" => Some(self.btnMaquinaEditar),
            "btnMaquinaRemover" => Some(self.btnMaquinaRemover),
            "btnPessoaNova" => Some(self.btnPessoaNova),
            "btnPessoaEditar" => Some(self.btnPessoaEditar),
            "btnPessoaRemover" => Some(self.btnPessoaRemover),
            "btnRegraNova" => Some(self.btnRegraNova),
            "btnRegraEditar" => Some(self.btnRegraEditar),
            "btnRegraRemover" => Some(self.btnRegraRemover),
            "btnGerenteAdicionar" => Some(self.btnGerenteAdicionar),
            "btnTrocarSenha" => Some(self.btnTrocarSenha),
            "btnGerenteRemover" => Some(self.btnGerenteRemover),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O CheckBox deste form com o nome (`None` se não há um CheckBox com ele).
    pub fn find_check_box(&self, name: &str) -> Option<CheckBox> {
        match name {
            "chkPerguntar" => Some(self.chkPerguntar),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cmbNitidez" => Some(self.cmbNitidez),
            "cmbEscala" => Some(self.cmbEscala),
            "cmbResolucao" => Some(self.cmbResolucao),
            "cmbCor" => Some(self.cmbCor),
            "cmbCursor" => Some(self.cmbCursor),
            "cmbClipboard" => Some(self.cmbClipboard),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtEndereco" => Some(self.edtEndereco),
            "edtCodigo" => Some(self.edtCodigo),
            "edtMeuId" => Some(self.edtMeuId),
            "edtGerenciador" => Some(self.edtGerenciador),
            "edtGerenteNovo" => Some(self.edtGerenteNovo),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloConectar" => Some(self.lblTituloConectar),
            "lblEndereco" => Some(self.lblEndereco),
            "lblStatus" => Some(self.lblStatus),
            "lblCodigo" => Some(self.lblCodigo),
            "lblMeuId" => Some(self.lblMeuId),
            "lblOpcoes" => Some(self.lblOpcoes),
            "lblNitidez" => Some(self.lblNitidez),
            "lblEscala" => Some(self.lblEscala),
            "lblResolucao" => Some(self.lblResolucao),
            "lblCor" => Some(self.lblCor),
            "lblCursor" => Some(self.lblCursor),
            "lblClipboard" => Some(self.lblClipboard),
            "lblTituloMaquina" => Some(self.lblTituloMaquina),
            "lblServico" => Some(self.lblServico),
            "lblAtivar" => Some(self.lblAtivar),
            "lblIdMaquina" => Some(self.lblIdMaquina),
            "lblEnderecos" => Some(self.lblEnderecos),
            "lblUsuarios" => Some(self.lblUsuarios),
            "lblConvite" => Some(self.lblConvite),
            "lblGerenciaTitulo" => Some(self.lblGerenciaTitulo),
            "lblGerencia" => Some(self.lblGerencia),
            "lblGerenciadorAqui" => Some(self.lblGerenciadorAqui),
            "lblTituloContatos" => Some(self.lblTituloContatos),
            "lblExplicaContatos" => Some(self.lblExplicaContatos),
            "lblGerenciadorContatos" => Some(self.lblGerenciadorContatos),
            "lblContatos" => Some(self.lblContatos),
            "lblTituloGer" => Some(self.lblTituloGer),
            "lblGerStatus" => Some(self.lblGerStatus),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "lyEndereco" => Some(self.lyEndereco),
            "lyMeuId" => Some(self.lyMeuId),
            "lyNitidez" => Some(self.lyNitidez),
            "lyEscala" => Some(self.lyEscala),
            "lyResolucao" => Some(self.lyResolucao),
            "lyCor" => Some(self.lyCor),
            "lyCursor" => Some(self.lyCursor),
            "lyClipboard" => Some(self.lyClipboard),
            "lyTituloMaquina" => Some(self.lyTituloMaquina),
            "lyAtivar" => Some(self.lyAtivar),
            "lyEnderecos" => Some(self.lyEnderecos),
            "lyCompartilhar" => Some(self.lyCompartilhar),
            "lyGerencia" => Some(self.lyGerencia),
            "lyGerenciadorContatos" => Some(self.lyGerenciadorContatos),
            "lyContatoBotoes" => Some(self.lyContatoBotoes),
            "lyTituloGer" => Some(self.lyTituloGer),
            "lyMaquinaBotoes" => Some(self.lyMaquinaBotoes),
            "lyPessoaBotoes" => Some(self.lyPessoaBotoes),
            "lyRegraBotoes" => Some(self.lyRegraBotoes),
            "lyGerenteNovo" => Some(self.lyGerenteNovo),
            "lyGerenteBotoes" => Some(self.lyGerenteBotoes),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lstRecentes" => Some(self.lstRecentes),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O ListView deste form com o nome (`None` se não há um ListView com ele).
    pub fn find_list_view(&self, name: &str) -> Option<ListView> {
        match name {
            "lvUsuarios" => Some(self.lvUsuarios),
            "lvContatos" => Some(self.lvContatos),
            "lvMaquinas" => Some(self.lvMaquinas),
            "lvPessoas" => Some(self.lvPessoas),
            "lvRegras" => Some(self.lvRegras),
            "lvGerentes" => Some(self.lvGerentes),
            _ => None,
        }
    }

    /// O ListView que disparou o evento (`None` se o `sender` não é um ListView deste form).
    pub fn sender_as_list_view(&self, ui: &Ui, sender: ComponentId) -> Option<ListView> {
        self.find_list_view(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "mmoRegistro" => Some(self.mmoRegistro),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O Popover deste form com o nome (`None` se não há um Popover com ele).
    pub fn find_popover(&self, name: &str) -> Option<Popover> {
        match name {
            "popRecentes" => Some(self.popRecentes),
            _ => None,
        }
    }

    /// O Popover que disparou o evento (`None` se o `sender` não é um Popover deste form).
    pub fn sender_as_popover(&self, ui: &Ui, sender: ComponentId) -> Option<Popover> {
        self.find_popover(ui.name(sender)?)
    }

    /// O TabControl deste form com o nome (`None` se não há um TabControl com ele).
    pub fn find_tab_control(&self, name: &str) -> Option<TabControl> {
        match name {
            "tabPrincipal" => Some(self.tabPrincipal),
            "tabGer" => Some(self.tabGer),
            _ => None,
        }
    }

    /// O TabControl que disparou o evento (`None` se o `sender` não é um TabControl deste form).
    pub fn sender_as_tab_control(&self, ui: &Ui, sender: ComponentId) -> Option<TabControl> {
        self.find_tab_control(ui.name(sender)?)
    }

    /// O TabItem deste form com o nome (`None` se não há um TabItem com ele).
    pub fn find_tab_item(&self, name: &str) -> Option<TabItem> {
        match name {
            "tabConectar" => Some(self.tabConectar),
            "tabMaquina" => Some(self.tabMaquina),
            "tabContatos" => Some(self.tabContatos),
            "tabGerenciamento" => Some(self.tabGerenciamento),
            "tabGerMaquinas" => Some(self.tabGerMaquinas),
            "tabGerPessoas" => Some(self.tabGerPessoas),
            "tabGerRegras" => Some(self.tabGerRegras),
            "tabGerRegistro" => Some(self.tabGerRegistro),
            "tabGerAjustes" => Some(self.tabGerAjustes),
            _ => None,
        }
    }

    /// O TabItem que disparou o evento (`None` se o `sender` não é um TabItem deste form).
    pub fn sender_as_tab_item(&self, ui: &Ui, sender: ComponentId) -> Option<TabItem> {
        self.find_tab_item(ui.name(sender)?)
    }
}
