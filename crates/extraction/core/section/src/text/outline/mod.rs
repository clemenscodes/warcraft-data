mod header;

use super::SectionedText;
use super::line::Line;
use crate::Section;
use crate::assignments::Assignments;
use crate::remark::Remark;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use header::Header;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct Outline {
    sectioned_text: SectionedText,
    remark: Option<Remark>,
    header: Header,
    assignments: Assignments,
}

impl Layer for Outline {
    type Layer = DomainLayer;
}

impl ValueObject for Outline {}

impl Outline {
    pub(super) fn append_line(self, line: Line) -> Self {
        let Self {
            sectioned_text,
            remark,
            header,
            assignments,
        } = self;
        match line {
            Line::Header { section_identity } => {
                let sectioned_text = sectioned_text.append_block(header, assignments);
                let header = Header::Section {
                    section_identity,
                    remark,
                };
                Self {
                    sectioned_text,
                    remark: None,
                    header,
                    assignments: Assignments::default(),
                }
            }
            Line::OpenHeader => {
                let sectioned_text = sectioned_text.append_block(header, assignments);
                Self {
                    sectioned_text,
                    remark,
                    header: Header::Gap,
                    assignments: Assignments::default(),
                }
            }
            Line::Remark { remark } => Self {
                sectioned_text,
                remark: Some(remark),
                header,
                assignments,
            },
            Line::Assignment { assignment } => {
                let assignments = assignments.append_assignment(assignment);
                Self {
                    sectioned_text,
                    remark,
                    header,
                    assignments,
                }
            }
            Line::Blank => Self {
                sectioned_text,
                remark,
                header,
                assignments,
            },
        }
    }
}

impl SectionedText {
    fn append_block(self, header: Header, assignments: Assignments) -> Self {
        let Self {
            preamble,
            mut sections,
        } = self;
        match header {
            Header::Preamble => Self {
                preamble: assignments,
                sections,
            },
            Header::Section {
                section_identity,
                remark,
            } => {
                let section = Section::from((section_identity, remark, assignments));
                sections.push(section);
                Self { preamble, sections }
            }
            Header::Gap => Self { preamble, sections },
        }
    }
}

impl From<Outline> for SectionedText {
    fn from(outline: Outline) -> Self {
        let Outline {
            sectioned_text,
            header,
            assignments,
            ..
        } = outline;
        sectioned_text.append_block(header, assignments)
    }
}
