use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct ProgramReport {
    text: String,
    remarks: String,
}

impl Layer for ProgramReport {
    type Layer = PresentationLayer;
}

impl ProgramReport {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn remarks(&self) -> &str {
        &self.remarks
    }

    pub(crate) fn append_remarks<Remark: fmt::Display>(
        self,
        remarks: impl IntoIterator<Item = Remark>,
    ) -> Self {
        let remarks = Self::compose_lines(remarks);
        Self { remarks, ..self }
    }

    fn compose_lines<Line: fmt::Display>(lines: impl IntoIterator<Item = Line>) -> String {
        lines.into_iter().map(|line| format!("{line}\n")).collect()
    }
}

impl<Line: fmt::Display> FromIterator<Line> for ProgramReport {
    fn from_iter<Sequence: IntoIterator<Item = Line>>(sequence: Sequence) -> Self {
        let text = Self::compose_lines(sequence);
        let remarks = String::new();
        Self { text, remarks }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_has_a_line_for_every_value() {
        let report = ProgramReport::from_iter(["a.dds", "b.dds"]);

        let report = report.append_remarks(["c.dds is no image"]);

        assert_eq!(report.text(), "a.dds\nb.dds\n");
        assert_eq!(report.remarks(), "c.dds is no image\n");
    }
}
