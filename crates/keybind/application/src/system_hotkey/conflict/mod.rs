use crate::key::KeyCode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::read_model::ReadModel;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeyConflicts {
    key_comments: BTreeMap<KeyCode, Vec<String>>,
}

impl Layer for KeyConflicts {
    type Layer = ApplicationLayer;
}

impl ReadModel for KeyConflicts {}

impl FromIterator<(KeyCode, String)> for KeyConflicts {
    fn from_iter<Entries: IntoIterator<Item = (KeyCode, String)>>(entries: Entries) -> Self {
        let mut key_comments: BTreeMap<KeyCode, Vec<String>> = BTreeMap::new();
        for (key_code, comment) in entries {
            key_comments.entry(key_code).or_default().push(comment);
        }
        for comments in key_comments.values_mut() {
            comments.sort();
        }
        Self { key_comments }
    }
}

impl KeyConflicts {
    pub fn comments(&self, key_code: KeyCode) -> &[String] {
        self.key_comments.get(&key_code).map_or(&[], Vec::as_slice)
    }
}
