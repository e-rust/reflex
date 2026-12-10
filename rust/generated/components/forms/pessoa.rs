
/// O form frmPessoa: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPessoa {
    pub form: Form,
    pub lblTituloPessoa: Label,
    pub lblNomePessoa: Label,
    pub edtNomePessoa: Edit,
    pub lblIdsPessoa: Label,
    pub lyBotoesPessoa: Layout,
    pub btnSalvarPessoa: Button,
    pub btnCancelarPessoa: Button,
    pub lblErroPessoa: Label,
    pub chkAtivaPessoa: CheckBox,
    pub mmoIdsPessoa: Memo,
    pub data: super::pessoa::Data,
}

/// Os componentes do frmPessoa sem o estado, para o código fora dos handlers
/// (`FrmPessoa::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPessoaComponents {
    pub form: Form,
    pub lblTituloPessoa: Label,
    pub lblNomePessoa: Label,
    pub edtNomePessoa: Edit,
    pub lblIdsPessoa: Label,
    pub lyBotoesPessoa: Layout,
    pub btnSalvarPessoa: Button,
    pub btnCancelarPessoa: Button,
    pub lblErroPessoa: Label,
    pub chkAtivaPessoa: CheckBox,
    pub mmoIdsPessoa: Memo,
}

impl std::ops::Deref for FrmPessoa {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPessoa {
    /// Monta a instância de um frmPessoa recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloPessoa: Label { id: handles::resolve(ui, root, "lblTituloPessoa", "Label", &mut problems) },
            lblNomePessoa: Label { id: handles::resolve(ui, root, "lblNomePessoa", "Label", &mut problems) },
            edtNomePessoa: Edit { id: handles::resolve(ui, root, "edtNomePessoa", "Edit", &mut problems) },
            lblIdsPessoa: Label { id: handles::resolve(ui, root, "lblIdsPessoa", "Label", &mut problems) },
            lyBotoesPessoa: Layout { id: handles::resolve(ui, root, "lyBotoesPessoa", "Layout", &mut problems) },
            btnSalvarPessoa: Button { id: handles::resolve(ui, root, "btnSalvarPessoa", "Button", &mut problems) },
            btnCancelarPessoa: Button { id: handles::resolve(ui, root, "btnCancelarPessoa", "Button", &mut problems) },
            lblErroPessoa: Label { id: handles::resolve(ui, root, "lblErroPessoa", "Label", &mut problems) },
            chkAtivaPessoa: CheckBox { id: handles::resolve(ui, root, "chkAtivaPessoa", "CheckBox", &mut problems) },
            mmoIdsPessoa: Memo { id: handles::resolve(ui, root, "mmoIdsPessoa", "Memo", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPessoa não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPessoaComponents {
            form: instance.form,
            lblTituloPessoa: instance.lblTituloPessoa,
            lblNomePessoa: instance.lblNomePessoa,
            edtNomePessoa: instance.edtNomePessoa,
            lblIdsPessoa: instance.lblIdsPessoa,
            lyBotoesPessoa: instance.lyBotoesPessoa,
            btnSalvarPessoa: instance.btnSalvarPessoa,
            btnCancelarPessoa: instance.btnCancelarPessoa,
            lblErroPessoa: instance.lblErroPessoa,
            chkAtivaPessoa: instance.chkAtivaPessoa,
            mmoIdsPessoa: instance.mmoIdsPessoa,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPessoa aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPessoa chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPessoaComponents> {
        ui.form_components(ui.find_path("frmPessoa")?)
    }

    /// Cria o frmPessoa (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPessoa")
    }

    /// Cria mais um frmPessoa dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPessoa`, `frmPessoa2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPessoaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPessoa")?;
        let name = ui.free_name_in(parent, "frmPessoa");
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

    /// Os componentes de uma instância do frmPessoa (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPessoaComponents> {
        ui.form_components(root)
    }

    /// O frmPessoa aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPessoa, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPessoa> {
        ui.form_instance(ui.find_path("frmPessoa")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPessoa> {
        let form = ui.find_path("frmPessoa")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvarPessoa" => Some(self.btnSalvarPessoa),
            "btnCancelarPessoa" => Some(self.btnCancelarPessoa),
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
            "chkAtivaPessoa" => Some(self.chkAtivaPessoa),
            _ => None,
        }
    }

    /// O CheckBox que disparou o evento (`None` se o `sender` não é um CheckBox deste form).
    pub fn sender_as_check_box(&self, ui: &Ui, sender: ComponentId) -> Option<CheckBox> {
        self.find_check_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtNomePessoa" => Some(self.edtNomePessoa),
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
            "lblTituloPessoa" => Some(self.lblTituloPessoa),
            "lblNomePessoa" => Some(self.lblNomePessoa),
            "lblIdsPessoa" => Some(self.lblIdsPessoa),
            "lblErroPessoa" => Some(self.lblErroPessoa),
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
            "lyBotoesPessoa" => Some(self.lyBotoesPessoa),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "mmoIdsPessoa" => Some(self.mmoIdsPessoa),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }
}
