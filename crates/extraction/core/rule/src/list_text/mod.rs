use extraction_core_record::identity::{IdentityList, RecordIdentity};

const PLACEHOLDERS: [&str; 3] = ["", "-", "_"];
const SEPARATOR: char = ',';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct ListText<'text> {
    text: &'text str,
}

impl<'text> From<&'text str> for ListText<'text> {
    fn from(text: &'text str) -> Self {
        Self { text }
    }
}

impl From<ListText<'_>> for IdentityList {
    fn from(list_text: ListText<'_>) -> Self {
        list_text
            .text
            .split(SEPARATOR)
            .map(str::trim)
            .filter(|segment| !PLACEHOLDERS.contains(segment))
            .map(RecordIdentity::from)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_contains_no_placeholder() {
        let texts = ["-,AIst,_, ,AIva", "_", "-", " "].map(ListText::from);

        let lists = texts.map(IdentityList::from);

        let identities = ["AIst", "AIva"].map(RecordIdentity::from);
        let expectation = [
            IdentityList::from_iter(identities),
            IdentityList::default(),
            IdentityList::default(),
            IdentityList::default(),
        ];
        assert_eq!(lists, expectation);
    }
}
