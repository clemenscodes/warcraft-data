use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use serde_json::ser::Formatter;
use std::io;
use std::io::Write;

const LINE_DEPTH: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(super) struct LineFormatter {
    depth: usize,
}

impl Layer for LineFormatter {
    type Layer = InfrastructureLayer;
}

impl LineFormatter {
    fn resolve_separator(&self, first_element: bool) -> &'static [u8] {
        match (first_element, self.depth <= LINE_DEPTH) {
            (true, true) => b"\n",
            (true, false) => b"",
            (false, true) => b",\n",
            (false, false) => b",",
        }
    }
}

impl Formatter for LineFormatter {
    fn begin_array<Writer: ?Sized + Write>(&mut self, writer: &mut Writer) -> io::Result<()> {
        self.depth += 1;
        writer.write_all(b"[")
    }

    fn end_array<Writer: ?Sized + Write>(&mut self, writer: &mut Writer) -> io::Result<()> {
        let ending: &[u8] = match self.depth <= LINE_DEPTH {
            true => b"\n]",
            false => b"]",
        };
        self.depth -= 1;
        writer.write_all(ending)
    }

    fn begin_array_value<Writer: ?Sized + Write>(
        &mut self,
        writer: &mut Writer,
        first_element: bool,
    ) -> io::Result<()> {
        let separator = self.resolve_separator(first_element);
        writer.write_all(separator)
    }

    fn begin_object<Writer: ?Sized + Write>(&mut self, writer: &mut Writer) -> io::Result<()> {
        self.depth += 1;
        writer.write_all(b"{")
    }

    fn end_object<Writer: ?Sized + Write>(&mut self, writer: &mut Writer) -> io::Result<()> {
        let ending: &[u8] = match self.depth {
            1 => b"\n}\n",
            LINE_DEPTH => b"\n}",
            _ => b"}",
        };
        self.depth -= 1;
        writer.write_all(ending)
    }

    fn begin_object_key<Writer: ?Sized + Write>(
        &mut self,
        writer: &mut Writer,
        first_element: bool,
    ) -> io::Result<()> {
        let separator = self.resolve_separator(first_element);
        writer.write_all(separator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;
    use serde_json::Serializer;
    use serde_json::value::Value;

    #[test]
    fn every_element_of_the_first_two_levels_starts_a_line() {
        let document_text = r#"{"levels":[[1,2],{"count":3,"index":[]}],"objects":[],"range":{"level":{"count":1}}}"#;
        let value: Value = serde_json::from_str(document_text).unwrap();
        let mut bytes: Vec<u8> = Vec::new();
        let mut serializer = Serializer::with_formatter(&mut bytes, LineFormatter::default());

        value.serialize(&mut serializer).unwrap();

        let text = String::from_utf8(bytes).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let expectation = [
            "{",
            r#""levels":["#,
            "[1,2],",
            r#"{"count":3,"index":[]}"#,
            "],",
            r#""objects":["#,
            "],",
            r#""range":{"#,
            r#""level":{"count":1}"#,
            "}",
            "}",
        ];
        assert_eq!(lines, expectation);
        assert!(text.ends_with("}\n"));
    }
}
