
/// O form frmGerenciar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmGerenciar {
    pub form: Form,
    pub lblTituloGerenciar: Label,
    pub lblInstrucaoGerenciar: Label,
    pub edtEnderecoGer: Edit,
    pub edtNomeGer: Edit,
    pub edtSenhaGer: Edit,
    pub edtConfirmarGer: Edit,
    pub lblErroGer: Label,
    pub lyBotoesGer: Layout,
    pub btnOkGer: Button,
    pub btnCancelarGer: Button,
    pub data: super::gerenciar::Data,
}

/// Os componentes do frmGerenciar sem o estado, para o código fora dos handlers
/// (`FrmGerenciar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmGerenciarComponents {
    pub form: Form,
    pub lblTituloGerenciar: Label,
    pub lblInstrucaoGerenciar: Label,
    pub edtEnderecoGer: Edit,
    pub edtNomeGer: Edit,
    pub edtSenhaGer: Edit,
    pub edtConfirmarGer: Edit,
    pub lblErroGer: Label,
    pub lyBotoesGer: Layout,
    pub btnOkGer: Button,
    pub btnCancelarGer: Button,
}

impl std::ops::Deref for FrmGerenciar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmGerenciar {
    /// Monta a instância de um frmGerenciar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloGerenciar: Label { id: handles::resolve(ui, root, "lblTituloGerenciar", "Label", &mut problems) },
            lblInstrucaoGerenciar: Label { id: handles::resolve(ui, root, "lblInstrucaoGerenciar", "Label", &mut problems) },
            edtEnderecoGer: Edit { id: handles::resolve(ui, root, "edtEnderecoGer", "Edit", &mut problems) },
            edtNomeGer: Edit { id: handles::resolve(ui, root, "edtNomeGer", "Edit", &mut problems) },
            edtSenhaGer: Edit { id: handles::resolve(ui, root, "edtSenhaGer", "Edit", &mut problems) },
            edtConfirmarGer: Edit { id: handles::resolve(ui, root, "edtConfirmarGer", "Edit", &mut problems) },
            lblErroGer: Label { id: handles::resolve(ui, root, "lblErroGer", "Label", &mut problems) },
            lyBotoesGer: Layout { id: handles::resolve(ui, root, "lyBotoesGer", "Layout", &mut problems) },
            btnOkGer: Button { id: handles::resolve(ui, root, "btnOkGer", "Button", &mut problems) },
            btnCancelarGer: Button { id: handles::resolve(ui, root, "btnCancelarGer", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmGerenciar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmGerenciarComponents {
            form: instance.form,
            lblTituloGerenciar: instance.lblTituloGerenciar,
            lblInstrucaoGerenciar: instance.lblInstrucaoGerenciar,
            edtEnderecoGer: instance.edtEnderecoGer,
            edtNomeGer: instance.edtNomeGer,
            edtSenhaGer: instance.edtSenhaGer,
            edtConfirmarGer: instance.edtConfirmarGer,
            lblErroGer: instance.lblErroGer,
            lyBotoesGer: instance.lyBotoesGer,
            btnOkGer: instance.btnOkGer,
            btnCancelarGer: instance.btnCancelarGer,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmGerenciar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmGerenciar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmGerenciarComponents> {
        ui.form_components(ui.find_path("frmGerenciar")?)
    }

    /// Cria o frmGerenciar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmGerenciar")
    }

    /// Cria mais um frmGerenciar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmGerenciar`, `frmGerenciar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmGerenciarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmGerenciar")?;
        let name = ui.free_name_in(parent, "frmGerenciar");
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

    /// Os componentes de uma instância do frmGerenciar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmGerenciarComponents> {
        ui.form_components(root)
    }

    /// O frmGerenciar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmGerenciar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmGerenciar> {
        ui.form_instance(ui.find_path("frmGerenciar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmGerenciar> {
        let form = ui.find_path("frmGerenciar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnOkGer" => Some(self.btnOkGer),
            "btnCancelarGer" => Some(self.btnCancelarGer),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtEnderecoGer" => Some(self.edtEnderecoGer),
            "edtNomeGer" => Some(self.edtNomeGer),
            "edtSenhaGer" => Some(self.edtSenhaGer),
            "edtConfirmarGer" => Some(self.edtConfirmarGer),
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
            "lblTituloGerenciar" => Some(self.lblTituloGerenciar),
            "lblInstrucaoGerenciar" => Some(self.lblInstrucaoGerenciar),
            "lblErroGer" => Some(self.lblErroGer),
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
            "lyBotoesGer" => Some(self.lyBotoesGer),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
