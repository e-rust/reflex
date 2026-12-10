
/// O form frmMaquinaGer: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmMaquinaGer {
    pub form: Form,
    pub lblTituloMaquinaGer: Label,
    pub lblEtiquetasGer: Label,
    pub edtEtiquetasGer: Edit,
    pub chkClipboardGer: CheckBox,
    pub chkArquivosGer: CheckBox,
    pub chkConviteGer: CheckBox,
    pub lyBotoesMaquinaGer: Layout,
    pub btnSalvarMaquinaGer: Button,
    pub btnCancelarMaquinaGer: Button,
    pub lblErroMaquinaGer: Label,
    pub data: super::maquina_ger::Data,
}

/// Os componentes do frmMaquinaGer sem o estado, para o código fora dos handlers
/// (`FrmMaquinaGer::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmMaquinaGerComponents {
    pub form: Form,
    pub lblTituloMaquinaGer: Label,
    pub lblEtiquetasGer: Label,
    pub edtEtiquetasGer: Edit,
    pub chkClipboardGer: CheckBox,
    pub chkArquivosGer: CheckBox,
    pub chkConviteGer: CheckBox,
    pub lyBotoesMaquinaGer: Layout,
    pub btnSalvarMaquinaGer: Button,
    pub btnCancelarMaquinaGer: Button,
    pub lblErroMaquinaGer: Label,
}

impl std::ops::Deref for FrmMaquinaGer {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmMaquinaGer {
    /// Monta a instância de um frmMaquinaGer recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloMaquinaGer: Label { id: handles::resolve(ui, root, "lblTituloMaquinaGer", "Label", &mut problems) },
            lblEtiquetasGer: Label { id: handles::resolve(ui, root, "lblEtiquetasGer", "Label", &mut problems) },
            edtEtiquetasGer: Edit { id: handles::resolve(ui, root, "edtEtiquetasGer", "Edit", &mut problems) },
            chkClipboardGer: CheckBox { id: handles::resolve(ui, root, "chkClipboardGer", "CheckBox", &mut problems) },
            chkArquivosGer: CheckBox { id: handles::resolve(ui, root, "chkArquivosGer", "CheckBox", &mut problems) },
            chkConviteGer: CheckBox { id: handles::resolve(ui, root, "chkConviteGer", "CheckBox", &mut problems) },
            lyBotoesMaquinaGer: Layout { id: handles::resolve(ui, root, "lyBotoesMaquinaGer", "Layout", &mut problems) },
            btnSalvarMaquinaGer: Button { id: handles::resolve(ui, root, "btnSalvarMaquinaGer", "Button", &mut problems) },
            btnCancelarMaquinaGer: Button { id: handles::resolve(ui, root, "btnCancelarMaquinaGer", "Button", &mut problems) },
            lblErroMaquinaGer: Label { id: handles::resolve(ui, root, "lblErroMaquinaGer", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmMaquinaGer não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmMaquinaGerComponents {
            form: instance.form,
            lblTituloMaquinaGer: instance.lblTituloMaquinaGer,
            lblEtiquetasGer: instance.lblEtiquetasGer,
            edtEtiquetasGer: instance.edtEtiquetasGer,
            chkClipboardGer: instance.chkClipboardGer,
            chkArquivosGer: instance.chkArquivosGer,
            chkConviteGer: instance.chkConviteGer,
            lyBotoesMaquinaGer: instance.lyBotoesMaquinaGer,
            btnSalvarMaquinaGer: instance.btnSalvarMaquinaGer,
            btnCancelarMaquinaGer: instance.btnCancelarMaquinaGer,
            lblErroMaquinaGer: instance.lblErroMaquinaGer,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmMaquinaGer aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmMaquinaGer chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmMaquinaGerComponents> {
        ui.form_components(ui.find_path("frmMaquinaGer")?)
    }

    /// Cria o frmMaquinaGer (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmMaquinaGer")
    }

    /// Cria mais um frmMaquinaGer dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmMaquinaGer`, `frmMaquinaGer2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmMaquinaGerComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmMaquinaGer")?;
        let name = ui.free_name_in(parent, "frmMaquinaGer");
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

    /// Os componentes de uma instância do frmMaquinaGer (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmMaquinaGerComponents> {
        ui.form_components(root)
    }

    /// O frmMaquinaGer aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmMaquinaGer, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmMaquinaGer> {
        ui.form_instance(ui.find_path("frmMaquinaGer")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmMaquinaGer> {
        let form = ui.find_path("frmMaquinaGer")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvarMaquinaGer" => Some(self.btnSalvarMaquinaGer),
            "btnCancelarMaquinaGer" => Some(self.btnCancelarMaquinaGer),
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
            "chkClipboardGer" => Some(self.chkClipboardGer),
            "chkArquivosGer" => Some(self.chkArquivosGer),
            "chkConviteGer" => Some(self.chkConviteGer),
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
            "edtEtiquetasGer" => Some(self.edtEtiquetasGer),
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
            "lblTituloMaquinaGer" => Some(self.lblTituloMaquinaGer),
            "lblEtiquetasGer" => Some(self.lblEtiquetasGer),
            "lblErroMaquinaGer" => Some(self.lblErroMaquinaGer),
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
            "lyBotoesMaquinaGer" => Some(self.lyBotoesMaquinaGer),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
