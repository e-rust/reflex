
/// O form frmDominio: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmDominio {
    pub form: Form,
    pub lblTituloDominio: Label,
    pub lblInstrucaoDominio: Label,
    pub edtUsuarioDominio: Edit,
    pub edtSenhaDominio: Edit,
    pub lblErroDominio: Label,
    pub lyBotoesDominio: Layout,
    pub btnEntrarDominio: Button,
    pub btnCancelarDominio: Button,
    pub data: super::dominio::Data,
}

/// Os componentes do frmDominio sem o estado, para o código fora dos handlers
/// (`FrmDominio::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmDominioComponents {
    pub form: Form,
    pub lblTituloDominio: Label,
    pub lblInstrucaoDominio: Label,
    pub edtUsuarioDominio: Edit,
    pub edtSenhaDominio: Edit,
    pub lblErroDominio: Label,
    pub lyBotoesDominio: Layout,
    pub btnEntrarDominio: Button,
    pub btnCancelarDominio: Button,
}

impl std::ops::Deref for FrmDominio {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmDominio {
    /// Monta a instância de um frmDominio recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloDominio: Label { id: handles::resolve(ui, root, "lblTituloDominio", "Label", &mut problems) },
            lblInstrucaoDominio: Label { id: handles::resolve(ui, root, "lblInstrucaoDominio", "Label", &mut problems) },
            edtUsuarioDominio: Edit { id: handles::resolve(ui, root, "edtUsuarioDominio", "Edit", &mut problems) },
            edtSenhaDominio: Edit { id: handles::resolve(ui, root, "edtSenhaDominio", "Edit", &mut problems) },
            lblErroDominio: Label { id: handles::resolve(ui, root, "lblErroDominio", "Label", &mut problems) },
            lyBotoesDominio: Layout { id: handles::resolve(ui, root, "lyBotoesDominio", "Layout", &mut problems) },
            btnEntrarDominio: Button { id: handles::resolve(ui, root, "btnEntrarDominio", "Button", &mut problems) },
            btnCancelarDominio: Button { id: handles::resolve(ui, root, "btnCancelarDominio", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmDominio não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmDominioComponents {
            form: instance.form,
            lblTituloDominio: instance.lblTituloDominio,
            lblInstrucaoDominio: instance.lblInstrucaoDominio,
            edtUsuarioDominio: instance.edtUsuarioDominio,
            edtSenhaDominio: instance.edtSenhaDominio,
            lblErroDominio: instance.lblErroDominio,
            lyBotoesDominio: instance.lyBotoesDominio,
            btnEntrarDominio: instance.btnEntrarDominio,
            btnCancelarDominio: instance.btnCancelarDominio,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmDominio aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmDominio chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmDominioComponents> {
        ui.form_components(ui.find_path("frmDominio")?)
    }

    /// Cria o frmDominio (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmDominio")
    }

    /// Cria mais um frmDominio dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmDominio`, `frmDominio2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmDominioComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmDominio")?;
        let name = ui.free_name_in(parent, "frmDominio");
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

    /// Os componentes de uma instância do frmDominio (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmDominioComponents> {
        ui.form_components(root)
    }

    /// O frmDominio aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmDominio, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmDominio> {
        ui.form_instance(ui.find_path("frmDominio")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmDominio> {
        let form = ui.find_path("frmDominio")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEntrarDominio" => Some(self.btnEntrarDominio),
            "btnCancelarDominio" => Some(self.btnCancelarDominio),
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
            "edtUsuarioDominio" => Some(self.edtUsuarioDominio),
            "edtSenhaDominio" => Some(self.edtSenhaDominio),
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
            "lblTituloDominio" => Some(self.lblTituloDominio),
            "lblInstrucaoDominio" => Some(self.lblInstrucaoDominio),
            "lblErroDominio" => Some(self.lblErroDominio),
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
            "lyBotoesDominio" => Some(self.lyBotoesDominio),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
