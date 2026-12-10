
/// O form frmRegra: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRegra {
    pub form: Form,
    pub lblTituloRegra: Label,
    pub lyQuem: Layout,
    pub lblQuem: Label,
    pub cmbQuem: ComboBox,
    pub edtGrupoRegra: Edit,
    pub lyOnde: Layout,
    pub lblOnde: Label,
    pub cmbOnde: ComboBox,
    pub edtEtiquetaRegra: Edit,
    pub lyNivelRegra: Layout,
    pub lblNivelRegra: Label,
    pub cmbNivelRegra: ComboBox,
    pub chkConfirmarRegra: CheckBox,
    pub lblQuando: Label,
    pub lyDias: Layout,
    pub chkSeg: CheckBox,
    pub chkTer: CheckBox,
    pub chkQua: CheckBox,
    pub chkQui: CheckBox,
    pub chkSex: CheckBox,
    pub chkSab: CheckBox,
    pub chkDom: CheckBox,
    pub lyHoras: Layout,
    pub lblDas: Label,
    pub edtInicioRegra: Edit,
    pub lblAs: Label,
    pub edtFimRegra: Edit,
    pub lblHorasDica: Label,
    pub lyDatas: Layout,
    pub lblDe: Label,
    pub edtDeRegra: Edit,
    pub lblAte: Label,
    pub edtAteRegra: Edit,
    pub lblDatasDica: Label,
    pub lblHorarioDica: Label,
    pub lyBotoesRegra: Layout,
    pub btnSalvarRegra: Button,
    pub btnCancelarRegra: Button,
    pub lblErroRegra: Label,
    pub data: super::regra::Data,
}

/// Os componentes do frmRegra sem o estado, para o código fora dos handlers
/// (`FrmRegra::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRegraComponents {
    pub form: Form,
    pub lblTituloRegra: Label,
    pub lyQuem: Layout,
    pub lblQuem: Label,
    pub cmbQuem: ComboBox,
    pub edtGrupoRegra: Edit,
    pub lyOnde: Layout,
    pub lblOnde: Label,
    pub cmbOnde: ComboBox,
    pub edtEtiquetaRegra: Edit,
    pub lyNivelRegra: Layout,
    pub lblNivelRegra: Label,
    pub cmbNivelRegra: ComboBox,
    pub chkConfirmarRegra: CheckBox,
    pub lblQuando: Label,
    pub lyDias: Layout,
    pub chkSeg: CheckBox,
    pub chkTer: CheckBox,
    pub chkQua: CheckBox,
    pub chkQui: CheckBox,
    pub chkSex: CheckBox,
    pub chkSab: CheckBox,
    pub chkDom: CheckBox,
    pub lyHoras: Layout,
    pub lblDas: Label,
    pub edtInicioRegra: Edit,
    pub lblAs: Label,
    pub edtFimRegra: Edit,
    pub lblHorasDica: Label,
    pub lyDatas: Layout,
    pub lblDe: Label,
    pub edtDeRegra: Edit,
    pub lblAte: Label,
    pub edtAteRegra: Edit,
    pub lblDatasDica: Label,
    pub lblHorarioDica: Label,
    pub lyBotoesRegra: Layout,
    pub btnSalvarRegra: Button,
    pub btnCancelarRegra: Button,
    pub lblErroRegra: Label,
}

impl std::ops::Deref for FrmRegra {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRegra {
    /// Monta a instância de um frmRegra recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            lblTituloRegra: Label { id: handles::resolve(ui, root, "lblTituloRegra", "Label", &mut problems) },
            lyQuem: Layout { id: handles::resolve(ui, root, "lyQuem", "Layout", &mut problems) },
            lblQuem: Label { id: handles::resolve(ui, root, "lblQuem", "Label", &mut problems) },
            cmbQuem: ComboBox { id: handles::resolve(ui, root, "cmbQuem", "ComboBox", &mut problems) },
            edtGrupoRegra: Edit { id: handles::resolve(ui, root, "edtGrupoRegra", "Edit", &mut problems) },
            lyOnde: Layout { id: handles::resolve(ui, root, "lyOnde", "Layout", &mut problems) },
            lblOnde: Label { id: handles::resolve(ui, root, "lblOnde", "Label", &mut problems) },
            cmbOnde: ComboBox { id: handles::resolve(ui, root, "cmbOnde", "ComboBox", &mut problems) },
            edtEtiquetaRegra: Edit { id: handles::resolve(ui, root, "edtEtiquetaRegra", "Edit", &mut problems) },
            lyNivelRegra: Layout { id: handles::resolve(ui, root, "lyNivelRegra", "Layout", &mut problems) },
            lblNivelRegra: Label { id: handles::resolve(ui, root, "lblNivelRegra", "Label", &mut problems) },
            cmbNivelRegra: ComboBox { id: handles::resolve(ui, root, "cmbNivelRegra", "ComboBox", &mut problems) },
            chkConfirmarRegra: CheckBox { id: handles::resolve(ui, root, "chkConfirmarRegra", "CheckBox", &mut problems) },
            lblQuando: Label { id: handles::resolve(ui, root, "lblQuando", "Label", &mut problems) },
            lyDias: Layout { id: handles::resolve(ui, root, "lyDias", "Layout", &mut problems) },
            chkSeg: CheckBox { id: handles::resolve(ui, root, "chkSeg", "CheckBox", &mut problems) },
            chkTer: CheckBox { id: handles::resolve(ui, root, "chkTer", "CheckBox", &mut problems) },
            chkQua: CheckBox { id: handles::resolve(ui, root, "chkQua", "CheckBox", &mut problems) },
            chkQui: CheckBox { id: handles::resolve(ui, root, "chkQui", "CheckBox", &mut problems) },
            chkSex: CheckBox { id: handles::resolve(ui, root, "chkSex", "CheckBox", &mut problems) },
            chkSab: CheckBox { id: handles::resolve(ui, root, "chkSab", "CheckBox", &mut problems) },
            chkDom: CheckBox { id: handles::resolve(ui, root, "chkDom", "CheckBox", &mut problems) },
            lyHoras: Layout { id: handles::resolve(ui, root, "lyHoras", "Layout", &mut problems) },
            lblDas: Label { id: handles::resolve(ui, root, "lblDas", "Label", &mut problems) },
            edtInicioRegra: Edit { id: handles::resolve(ui, root, "edtInicioRegra", "Edit", &mut problems) },
            lblAs: Label { id: handles::resolve(ui, root, "lblAs", "Label", &mut problems) },
            edtFimRegra: Edit { id: handles::resolve(ui, root, "edtFimRegra", "Edit", &mut problems) },
            lblHorasDica: Label { id: handles::resolve(ui, root, "lblHorasDica", "Label", &mut problems) },
            lyDatas: Layout { id: handles::resolve(ui, root, "lyDatas", "Layout", &mut problems) },
            lblDe: Label { id: handles::resolve(ui, root, "lblDe", "Label", &mut problems) },
            edtDeRegra: Edit { id: handles::resolve(ui, root, "edtDeRegra", "Edit", &mut problems) },
            lblAte: Label { id: handles::resolve(ui, root, "lblAte", "Label", &mut problems) },
            edtAteRegra: Edit { id: handles::resolve(ui, root, "edtAteRegra", "Edit", &mut problems) },
            lblDatasDica: Label { id: handles::resolve(ui, root, "lblDatasDica", "Label", &mut problems) },
            lblHorarioDica: Label { id: handles::resolve(ui, root, "lblHorarioDica", "Label", &mut problems) },
            lyBotoesRegra: Layout { id: handles::resolve(ui, root, "lyBotoesRegra", "Layout", &mut problems) },
            btnSalvarRegra: Button { id: handles::resolve(ui, root, "btnSalvarRegra", "Button", &mut problems) },
            btnCancelarRegra: Button { id: handles::resolve(ui, root, "btnCancelarRegra", "Button", &mut problems) },
            lblErroRegra: Label { id: handles::resolve(ui, root, "lblErroRegra", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRegra não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRegraComponents {
            form: instance.form,
            lblTituloRegra: instance.lblTituloRegra,
            lyQuem: instance.lyQuem,
            lblQuem: instance.lblQuem,
            cmbQuem: instance.cmbQuem,
            edtGrupoRegra: instance.edtGrupoRegra,
            lyOnde: instance.lyOnde,
            lblOnde: instance.lblOnde,
            cmbOnde: instance.cmbOnde,
            edtEtiquetaRegra: instance.edtEtiquetaRegra,
            lyNivelRegra: instance.lyNivelRegra,
            lblNivelRegra: instance.lblNivelRegra,
            cmbNivelRegra: instance.cmbNivelRegra,
            chkConfirmarRegra: instance.chkConfirmarRegra,
            lblQuando: instance.lblQuando,
            lyDias: instance.lyDias,
            chkSeg: instance.chkSeg,
            chkTer: instance.chkTer,
            chkQua: instance.chkQua,
            chkQui: instance.chkQui,
            chkSex: instance.chkSex,
            chkSab: instance.chkSab,
            chkDom: instance.chkDom,
            lyHoras: instance.lyHoras,
            lblDas: instance.lblDas,
            edtInicioRegra: instance.edtInicioRegra,
            lblAs: instance.lblAs,
            edtFimRegra: instance.edtFimRegra,
            lblHorasDica: instance.lblHorasDica,
            lyDatas: instance.lyDatas,
            lblDe: instance.lblDe,
            edtDeRegra: instance.edtDeRegra,
            lblAte: instance.lblAte,
            edtAteRegra: instance.edtAteRegra,
            lblDatasDica: instance.lblDatasDica,
            lblHorarioDica: instance.lblHorarioDica,
            lyBotoesRegra: instance.lyBotoesRegra,
            btnSalvarRegra: instance.btnSalvarRegra,
            btnCancelarRegra: instance.btnCancelarRegra,
            lblErroRegra: instance.lblErroRegra,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRegra aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRegra chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRegraComponents> {
        ui.form_components(ui.find_path("frmRegra")?)
    }

    /// Cria o frmRegra (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRegra")
    }

    /// Cria mais um frmRegra dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRegra`, `frmRegra2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRegraComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRegra")?;
        let name = ui.free_name_in(parent, "frmRegra");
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

    /// Os componentes de uma instância do frmRegra (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRegraComponents> {
        ui.form_components(root)
    }

    /// O frmRegra aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRegra, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRegra> {
        ui.form_instance(ui.find_path("frmRegra")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRegra> {
        let form = ui.find_path("frmRegra")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSalvarRegra" => Some(self.btnSalvarRegra),
            "btnCancelarRegra" => Some(self.btnCancelarRegra),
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
            "chkConfirmarRegra" => Some(self.chkConfirmarRegra),
            "chkSeg" => Some(self.chkSeg),
            "chkTer" => Some(self.chkTer),
            "chkQua" => Some(self.chkQua),
            "chkQui" => Some(self.chkQui),
            "chkSex" => Some(self.chkSex),
            "chkSab" => Some(self.chkSab),
            "chkDom" => Some(self.chkDom),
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
            "cmbQuem" => Some(self.cmbQuem),
            "cmbOnde" => Some(self.cmbOnde),
            "cmbNivelRegra" => Some(self.cmbNivelRegra),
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
            "edtGrupoRegra" => Some(self.edtGrupoRegra),
            "edtEtiquetaRegra" => Some(self.edtEtiquetaRegra),
            "edtInicioRegra" => Some(self.edtInicioRegra),
            "edtFimRegra" => Some(self.edtFimRegra),
            "edtDeRegra" => Some(self.edtDeRegra),
            "edtAteRegra" => Some(self.edtAteRegra),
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
            "lblTituloRegra" => Some(self.lblTituloRegra),
            "lblQuem" => Some(self.lblQuem),
            "lblOnde" => Some(self.lblOnde),
            "lblNivelRegra" => Some(self.lblNivelRegra),
            "lblQuando" => Some(self.lblQuando),
            "lblDas" => Some(self.lblDas),
            "lblAs" => Some(self.lblAs),
            "lblHorasDica" => Some(self.lblHorasDica),
            "lblDe" => Some(self.lblDe),
            "lblAte" => Some(self.lblAte),
            "lblDatasDica" => Some(self.lblDatasDica),
            "lblHorarioDica" => Some(self.lblHorarioDica),
            "lblErroRegra" => Some(self.lblErroRegra),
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
            "lyQuem" => Some(self.lyQuem),
            "lyOnde" => Some(self.lyOnde),
            "lyNivelRegra" => Some(self.lyNivelRegra),
            "lyDias" => Some(self.lyDias),
            "lyHoras" => Some(self.lyHoras),
            "lyDatas" => Some(self.lyDatas),
            "lyBotoesRegra" => Some(self.lyBotoesRegra),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }
}
