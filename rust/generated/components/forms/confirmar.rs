
/// O form frmConfirmar: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmConfirmar {
    pub form: Form,
    pub lblTituloConfirmar: Label,
    pub lblPedido: Label,
    pub lblTempo: Label,
    pub lyBotoes: Layout,
    pub btnPermitir: Button,
    pub btnRecusar: Button,
    pub tmrTempo: Timer,
    pub data: super::confirmar::Data,
}

/// Os componentes do frmConfirmar sem o estado, para o código fora dos handlers
/// (`FrmConfirmar::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmConfirmarComponents {
    pub form: Form,
    pub lblTituloConfirmar: Label,
    pub lblPedido: Label,
    pub lblTempo: Label,
    pub lyBotoes: Layout,
    pub btnPermitir: Button,
    pub btnRecusar: Button,
    pub tmrTempo: Timer,
}

impl std::ops::Deref for FrmConfirmar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmConfirmar {
    /// Monta a instância de um frmConfirmar recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloConfirmar: Label { id: handles::resolve(ui, root, "lblTituloConfirmar", "Label", &mut problems) },
            lblPedido: Label { id: handles::resolve(ui, root, "lblPedido", "Label", &mut problems) },
            lblTempo: Label { id: handles::resolve(ui, root, "lblTempo", "Label", &mut problems) },
            lyBotoes: Layout { id: handles::resolve(ui, root, "lyBotoes", "Layout", &mut problems) },
            btnPermitir: Button { id: handles::resolve(ui, root, "btnPermitir", "Button", &mut problems) },
            btnRecusar: Button { id: handles::resolve(ui, root, "btnRecusar", "Button", &mut problems) },
            tmrTempo: Timer { id: handles::resolve(ui, root, "tmrTempo", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmConfirmar não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmConfirmarComponents {
            form: instance.form,
            lblTituloConfirmar: instance.lblTituloConfirmar,
            lblPedido: instance.lblPedido,
            lblTempo: instance.lblTempo,
            lyBotoes: instance.lyBotoes,
            btnPermitir: instance.btnPermitir,
            btnRecusar: instance.btnRecusar,
            tmrTempo: instance.tmrTempo,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmConfirmar aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmConfirmar chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmConfirmarComponents> {
        ui.form_components(ui.find_path("frmConfirmar")?)
    }

    /// Cria o frmConfirmar (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmConfirmar")
    }

    /// Cria mais um frmConfirmar dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmConfirmar`, `frmConfirmar2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmConfirmarComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmConfirmar")?;
        let name = ui.free_name_in(parent, "frmConfirmar");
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

    /// Os componentes de uma instância do frmConfirmar (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmConfirmarComponents> {
        ui.form_components(root)
    }

    /// O frmConfirmar aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmConfirmar, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmConfirmar> {
        ui.form_instance(ui.find_path("frmConfirmar")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmConfirmar> {
        let form = ui.find_path("frmConfirmar")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPermitir" => Some(self.btnPermitir),
            "btnRecusar" => Some(self.btnRecusar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTituloConfirmar" => Some(self.lblTituloConfirmar),
            "lblPedido" => Some(self.lblPedido),
            "lblTempo" => Some(self.lblTempo),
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
            "lyBotoes" => Some(self.lyBotoes),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrTempo" => Some(self.tmrTempo),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }
}
