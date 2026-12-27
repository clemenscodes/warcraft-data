# The text

`SectionedText::from((&source_text, header_syntax))` divides a text into its sections, in their order
and with every repetition. The assignments before the first header are its `preamble()`.

Some files count the preamble as a part of the first section. A rule for them calls
`join_preamble()`, and every other rule ignores the preamble. `chain_assignments()` yields the
assignments of the text without regard to its sections.
