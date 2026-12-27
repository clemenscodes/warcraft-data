# extraction_core_section

The sections of the text files of the game and the lists in them. A text such as
`humanunitfunc.txt` or `customkeys.txt` consists of headers in brackets and of assignments below
them. `text::SectionedText` divides such a text into its `Section`s and leaves every decision about
the keys to the rule that reads it.

The files differ in their syntax, so a rule names what its file needs: the `text::HeaderSyntax`, the
byte order mark, the preamble, and how it compares a key and parses a value.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no
port. Its tests are pure unit tests, run by
`cargo nextest run --profile debug -p extraction_core_section`.

## The book

- [The section](docs/section/README.md)
- [The identity](docs/identity/README.md)
- [The remark](docs/remark/README.md)
- [The assignments](docs/assignments/README.md)
- [The assignment](docs/assignments/assignment/README.md)
- [The key](docs/assignments/assignment/key/README.md)
- [The value](docs/assignments/assignment/value/README.md)
- [The list of a value](docs/assignments/assignment/value/list/README.md)
- [The text](docs/text/README.md)
- [The syntax of a header](docs/text/header_syntax/README.md)
- [The source](docs/text/source/README.md)
- [The line](docs/text/line/README.md)
- [The outline](docs/text/outline/README.md)
- [The header](docs/text/outline/header/README.md)
- [The lists of the sections](docs/lists/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
