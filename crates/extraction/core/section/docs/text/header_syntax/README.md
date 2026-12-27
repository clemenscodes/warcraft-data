# The syntax of a header

`HeaderSyntax` states which line is a header:

- `LineEnd`: the closing bracket ends the line. A line such as `[Hleo] leonid` is no header, and the
  assignments below it belong to the section before it.
- `ClosingBracket`: the identity ends at the first closing bracket, and a remark may follow it. A
  line without a closing bracket is no header.
- `OpeningBracket`: like `ClosingBracket`, but a line without a closing bracket ends the section
  before it, and the assignments below it belong to no section.
