//! Os componentes dos forms com as propriedades tipadas e a struct de cada form, com os
//! componentes resolvidos ao abrir (`self.edtNome.set_text(ui, ...)`).
//! Gerado pela IDE do Aylis a cada "Gerar código": não edite.

#![allow(non_snake_case, dead_code, unused_imports, clippy::too_many_arguments)]

use aylis::prelude::handles::{self, Handle};
use aylis::prelude::{ComponentId, PropValue, Ui};

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    #[default]
    Default,
    Accent,
    Danger,
    Elevated,
    Fab,
    FabExtended,
    Flat,
    Ghost,
    Glass,
    GlassProminent,
    Glossy,
    Icon,
    IconFilled,
    IconOutlined,
    IconTonal,
    Info,
    Link,
    Negative,
    Outline,
    Pill,
    Positive,
    Push,
    Reveal,
    Round,
    Rounded,
    Secondary,
    Success,
    Text,
    Tonal,
    Unelevated,
    Warning,
}

impl aylis::prelude::PropEnum for ButtonStyle {
    const NAMES: &'static [&'static str] = &["", "accent", "danger", "elevated", "fab", "fab_extended", "flat", "ghost", "glass", "glass_prominent", "glossy", "icon", "icon_filled", "icon_outlined", "icon_tonal", "info", "link", "negative", "outline", "pill", "positive", "push", "reveal", "round", "rounded", "secondary", "success", "text", "tonal", "unelevated", "warning"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Accent, Self::Danger, Self::Elevated, Self::Fab, Self::FabExtended, Self::Flat, Self::Ghost, Self::Glass, Self::GlassProminent, Self::Glossy, Self::Icon, Self::IconFilled, Self::IconOutlined, Self::IconTonal, Self::Info, Self::Link, Self::Negative, Self::Outline, Self::Pill, Self::Positive, Self::Push, Self::Reveal, Self::Round, Self::Rounded, Self::Secondary, Self::Success, Self::Text, Self::Tonal, Self::Unelevated, Self::Warning].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckBoxStyle {
    #[default]
    Default,
    Round,
}

impl aylis::prelude::PropEnum for CheckBoxStyle {
    const NAMES: &'static [&'static str] = &["", "round"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Round].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComboBoxStyle {
    #[default]
    Default,
    Outlined,
}

impl aylis::prelude::PropEnum for ComboBoxStyle {
    const NAMES: &'static [&'static str] = &["", "outlined"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Outlined].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditStyle {
    #[default]
    Default,
    Filled,
    Flat,
    Outlined,
    Search,
}

impl aylis::prelude::PropEnum for EditStyle {
    const NAMES: &'static [&'static str] = &["", "filled", "flat", "outlined", "search"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Filled, Self::Flat, Self::Outlined, Self::Search].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FormStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FrameViewStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FrameViewStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ImageStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    #[default]
    Default,
    Caption,
    Error,
    Heading,
    Kbd,
    Link,
    Mono,
    Muted,
    Title,
}

impl aylis::prelude::PropEnum for LabelStyle {
    const NAMES: &'static [&'static str] = &["", "caption", "error", "heading", "kbd", "link", "mono", "muted", "title"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Caption, Self::Error, Self::Heading, Self::Kbd, Self::Link, Self::Mono, Self::Muted, Self::Title].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for LayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListBoxStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for ListBoxStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListViewStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for ListViewStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemoStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for MemoStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PopoverStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabItemStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabItemStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeName {
    #[default]
    Default,
    AylisLight,
    AylisDark,
    Material3Light,
    Material3Dark,
    Material2Light,
    Material2Dark,
    Android7Light,
    Android7Dark,
    IOS26Light,
    IOS26Dark,
    IOS13Light,
    IOS13Dark,
    IOS7Light,
    WinUI3Light,
    WinUI3Dark,
    Windows11Light,
    Windows11Dark,
    Windows10Light,
    Windows10Dark,
    Win32,
    Windows7,
    WindowsPhoneDark,
    WindowsPhoneLight,
    Vuetify3Light,
    Vuetify3Dark,
    Bootstrap5Light,
    Bootstrap5Dark,
    ShadcnUiLight,
    ShadcnUiDark,
    AntDesign5Light,
    AntDesign5Dark,
    ChakraUILight,
    ChakraUIDark,
    Quasar2Light,
    Quasar2Dark,
}

impl aylis::prelude::PropEnum for ThemeName {
    const NAMES: &'static [&'static str] = &["", "Aylis Light", "Aylis Dark", "Material 3 Light", "Material 3 Dark", "Material 2 Light", "Material 2 Dark", "Android 7 Light", "Android 7 Dark", "iOS 26 Light", "iOS 26 Dark", "iOS 13 Light", "iOS 13 Dark", "iOS 7 Light", "WinUI 3 Light", "WinUI 3 Dark", "Windows 11 Light", "Windows 11 Dark", "Windows 10 Light", "Windows 10 Dark", "Win32", "Windows 7", "Windows Phone Dark", "Windows Phone Light", "Vuetify 3 Light", "Vuetify 3 Dark", "Bootstrap 5 Light", "Bootstrap 5 Dark", "shadcn/ui Light", "shadcn/ui Dark", "Ant Design 5 Light", "Ant Design 5 Dark", "Chakra UI Light", "Chakra UI Dark", "Quasar 2 Light", "Quasar 2 Dark"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::AylisLight, Self::AylisDark, Self::Material3Light, Self::Material3Dark, Self::Material2Light, Self::Material2Dark, Self::Android7Light, Self::Android7Dark, Self::IOS26Light, Self::IOS26Dark, Self::IOS13Light, Self::IOS13Dark, Self::IOS7Light, Self::WinUI3Light, Self::WinUI3Dark, Self::Windows11Light, Self::Windows11Dark, Self::Windows10Light, Self::Windows10Dark, Self::Win32, Self::Windows7, Self::WindowsPhoneDark, Self::WindowsPhoneLight, Self::Vuetify3Light, Self::Vuetify3Dark, Self::Bootstrap5Light, Self::Bootstrap5Dark, Self::ShadcnUiLight, Self::ShadcnUiDark, Self::AntDesign5Light, Self::AntDesign5Dark, Self::ChakraUILight, Self::ChakraUIDark, Self::Quasar2Light, Self::Quasar2Dark].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImagePoint {
    pub x: f64,
    pub y: f64,
}

impl ImagePoint {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImagePoint {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRect {
    pub x: f64,
    pub y: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl ImageRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImageRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageViewport {
    pub zoom: f64,
    pub x: f64,
    pub y: f64,
}

impl ImageViewport {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            zoom: v.get("zoom").and_then(|x| x.as_f64()).unwrap_or_default(),
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("zoom".into(), aylis::json::serde_json::Value::from(self.zoom));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImageViewport {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct LineColor {
    pub line: i64,
    pub color: Option<aylis::prelude::Color>,
}

impl LineColor {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            line: v.get("line").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("line".into(), aylis::json::serde_json::Value::from(self.line));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for LineColor {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ListViewItem {
    pub title: String,
    pub detail: String,
    pub image: String,
}

impl ListViewItem {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            title: v.get("title").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            detail: v.get("detail").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            image: v.get("image").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("title".into(), aylis::json::serde_json::Value::from(self.title.clone()));
        m.insert("detail".into(), aylis::json::serde_json::Value::from(self.detail.clone()));
        m.insert("image".into(), aylis::json::serde_json::Value::from(self.image.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ListViewItem {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub label: String,
    pub detail: String,
    pub insert: String,
    pub kind: String,
}

impl Suggestion {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            label: v.get("label").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            detail: v.get("detail").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            insert: v.get("insert").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            kind: v.get("kind").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("label".into(), aylis::json::serde_json::Value::from(self.label.clone()));
        m.insert("detail".into(), aylis::json::serde_json::Value::from(self.detail.clone()));
        m.insert("insert".into(), aylis::json::serde_json::Value::from(self.insert.clone()));
        m.insert("kind".into(), aylis::json::serde_json::Value::from(self.kind.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for Suggestion {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxToken {
    pub name: String,
    pub words: Vec<String>,
    pub prefix: String,
    pub color: Option<aylis::prelude::Color>,
}

impl SyntaxToken {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            words: v.get("words").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            prefix: v.get("prefix").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("words".into(), aylis::json::serde_json::Value::from(self.words.clone()));
        m.insert("prefix".into(), aylis::json::serde_json::Value::from(self.prefix.clone()));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for SyntaxToken {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRange {
    pub start: i64,
    pub end: i64,
}

impl TextRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRect {
    pub start: i64,
    pub end: i64,
    pub left: f64,
    pub top: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl TextRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            left: v.get("left").and_then(|x| x.as_f64()).unwrap_or_default(),
            top: v.get("top").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        m.insert("left".into(), aylis::json::serde_json::Value::from(self.left));
        m.insert("top".into(), aylis::json::serde_json::Value::from(self.top));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyleRange {
    pub start: i64,
    pub end: i64,
    pub color: Option<aylis::prelude::Color>,
    pub fill: Option<aylis::prelude::Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
    pub style: String,
}

impl TextStyleRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            fill: v.get("fill").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            bold: v.get("bold").and_then(|x| x.as_bool()).unwrap_or_default(),
            italic: v.get("italic").and_then(|x| x.as_bool()).unwrap_or_default(),
            underline: v.get("underline").and_then(|x| x.as_bool()).unwrap_or_default(),
            strikeout: v.get("strikeout").and_then(|x| x.as_bool()).unwrap_or_default(),
            style: v.get("style").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        if let Some(x) = self.fill {
            m.insert("fill".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        m.insert("bold".into(), aylis::json::serde_json::Value::from(self.bold));
        m.insert("italic".into(), aylis::json::serde_json::Value::from(self.italic));
        m.insert("underline".into(), aylis::json::serde_json::Value::from(self.underline));
        m.insert("strikeout".into(), aylis::json::serde_json::Value::from(self.strikeout));
        m.insert("style".into(), aylis::json::serde_json::Value::from(self.style.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextStyleRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}
include!("components/classes/Button.rs");
include!("components/classes/CheckBox.rs");
include!("components/classes/ComboBox.rs");
include!("components/classes/Edit.rs");
include!("components/classes/Form.rs");
include!("components/classes/FrameView.rs");
include!("components/classes/Image.rs");
include!("components/classes/KeyboardCapture.rs");
include!("components/classes/Label.rs");
include!("components/classes/Layout.rs");
include!("components/classes/ListBox.rs");
include!("components/classes/ListView.rs");
include!("components/classes/Memo.rs");
include!("components/classes/Popover.rs");
include!("components/classes/TabControl.rs");
include!("components/classes/TabItem.rs");
include!("components/classes/Timer.rs");
include!("components/forms/principal.rs");
include!("components/forms/video.rs");
include!("components/forms/confirmar.rs");
include!("components/forms/senha.rs");
include!("components/forms/dominio.rs");
include!("components/forms/gerenciar.rs");
include!("components/forms/pessoa.rs");
include!("components/forms/regra.rs");
include!("components/forms/maquina_ger.rs");
