
/// O form frmSenha: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSenha {
    pub form: Form,
    pub lblTituloSenha: Label,
    pub lblInstrucao: Label,
    pub edtSenha: Edit,
    pub lblErroSenha: Label,
    pub lyBotoesSenha: Layout,
    pub btnEntrar: Button,
    pub btnCancelarSenha: Button,
    pub data: super::senha::Data,
}

/// Os componentes do frmSenha sem o estado, para o código fora dos handlers
/// (`FrmSenha::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSenhaComponents {
    pub form: Form,
    pub lblTituloSenha: Label,
    pub lblInstrucao: Label,
    pub edtSenha: Edit,
    pub lblErroSenha: Label,
    pub lyBotoesSenha: Layout,
    pub btnEntrar: Button,
    pub btnCancelarSenha: Button,
}

impl std::ops::Deref for FrmSenha {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSenha {
    /// Monta a instância de um frmSenha recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloSenha: Label { id: handles::resolve(ui, root, "lblTituloSenha", "Label", &mut problems) },
            lblInstrucao: Label { id: handles::resolve(ui, root, "lblInstrucao", "Label", &mut problems) },
            edtSenha: Edit { id: handles::resolve(ui, root, "edtSenha", "Edit", &mut problems) },
            lblErroSenha: Label { id: handles::resolve(ui, root, "lblErroSenha", "Label", &mut problems) },
            lyBotoesSenha: Layout { id: handles::resolve(ui, root, "lyBotoesSenha", "Layout", &mut problems) },
            btnEntrar: Button { id: handles::resolve(ui, root, "btnEntrar", "Button", &mut problems) },
            btnCancelarSenha: Button { id: handles::resolve(ui, root, "btnCancelarSenha", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSenha não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSenhaComponents {
            form: instance.form,
            lblTituloSenha: instance.lblTituloSenha,
            lblInstrucao: instance.lblInstrucao,
            edtSenha: instance.edtSenha,
            lblErroSenha: instance.lblErroSenha,
            lyBotoesSenha: instance.lyBotoesSenha,
            btnEntrar: instance.btnEntrar,
            btnCancelarSenha: instance.btnCancelarSenha,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSenha aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSenha chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSenhaComponents> {
        ui.form_components(ui.find_path("frmSenha")?)
    }

    /// Cria o frmSenha (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSenha")
    }

    /// Cria mais um frmSenha dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSenha`, `frmSenha2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSenhaComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSenha")?;
        let name = ui.free_name_in(parent, "frmSenha");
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

    /// Os componentes de uma instância do frmSenha (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSenhaComponents> {
        ui.form_components(root)
    }

    /// O frmSenha aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSenha, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSenha> {
        ui.form_instance(ui.find_path("frmSenha")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSenha> {
        let form = ui.find_path("frmSenha")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnEntrar" => Some(self.btnEntrar),
            "btnCancelarSenha" => Some(self.btnCancelarSenha),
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
            "edtSenha" => Some(self.edtSenha),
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
            "lblTituloSenha" => Some(self.lblTituloSenha),
            "lblInstrucao" => Some(self.lblInstrucao),
            "lblErroSenha" => Some(self.lblErroSenha),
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
            "lyBotoesSenha" => Some(self.lyBotoesSenha),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
