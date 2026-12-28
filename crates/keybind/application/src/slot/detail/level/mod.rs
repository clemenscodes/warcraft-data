use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use keybind_core_object::Object;
use keybind_core_text::color_code::ColorlessText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LevelDetail {
    names: Vec<String>,
    ubertips: Vec<String>,
    icon_count: usize,
}

impl Layer for LevelDetail {
    type Layer = ApplicationLayer;
}

impl ReadModel for LevelDetail {}

impl From<&Object> for LevelDetail {
    fn from(object: &Object) -> Self {
        let ubertip_levels = object.text().ubertip_levels().iter();
        let ubertips = ubertip_levels
            .map(|ubertip| ColorlessText::from(ubertip.as_str()).to_string());
        Self {
            names: object.names().to_vec(),
            ubertips: ubertips.collect(),
            icon_count: object.icons().len(),
        }
    }
}

impl LevelDetail {
    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn ubertips(&self) -> &[String] {
        &self.ubertips
    }

    pub fn icon_count(&self) -> usize {
        self.icon_count
    }
}
