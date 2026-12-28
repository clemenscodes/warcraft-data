# The table

`Table` is a table of the game, such as `units/unitbalance.slk`. `Table::from(text)` parses the text of the
file, and several tables are collected into one, in which a later table replaces the cells of an earlier one.

`maybe_cell(row_key, column_name)` reads one cell, and `view_rows()` yields every row together with its key.
