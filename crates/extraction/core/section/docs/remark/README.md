# The remark

`Remark` is the text after `//` in a line, without the blanks around it. `Section::maybe_remark`
yields the last remark between the header of the section and the header before it. A remark without
a text, or of slashes alone, does not count, because the game uses such lines as rulers.
