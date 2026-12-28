use alloc::string::String;
use extraction_core_record::coordinate::Coordinate;
use extraction_core_section::Section;
use extraction_core_section::assignments::assignment::Assignment;
use extraction_core_section::assignments::assignment::value::Value;

pub(crate) trait SectionValues {
    fn filter_values(&self, key_texts: &[&str]) -> impl DoubleEndedIterator<Item = &Value>;

    fn maybe_first_position(&self, key_text: &str) -> Option<Coordinate> {
        self.filter_values(&[key_text])
            .flat_map(|value| value.text().parse())
            .next()
    }

    fn maybe_first_quotation(&self, key_text: &str) -> Option<String> {
        self.filter_values(&[key_text])
            .next()
            .map(Value::parse_first_text)
            .map(String::from)
    }

    fn maybe_first_text(&self, key_texts: &[&str]) -> Option<String> {
        self.filter_values(key_texts)
            .map(Value::text)
            .find(|text| !text.is_empty())
            .map(String::from)
    }
}

impl SectionValues for Section {
    fn filter_values(&self, key_texts: &[&str]) -> impl DoubleEndedIterator<Item = &Value> {
        self.assignments()
            .into_iter()
            .filter(|assignment| {
                let assignment_text = assignment.key().trimmed_text();
                key_texts
                    .iter()
                    .any(|key_text| assignment_text.eq_ignore_ascii_case(key_text))
            })
            .map(Assignment::value)
    }
}
