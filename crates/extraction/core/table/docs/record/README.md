# The record

A line such as `C;X3;Y7;K"Peasant"` states the column, the row and the value of a cell. A line
without a valid column or row inherits it from the line before, and a line without a value or
without anything to inherit contains no cell. A value loses the pair of quotes around it.

The semicolon separates the parts of a line even between quotes, so a value ends at its first one.
