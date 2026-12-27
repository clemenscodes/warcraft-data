# The table

`Table::from(text)` reads every line that starts with `C;` up to the line `E`. The first row
contains the names of the columns, and every other row contains cells. `view_rows()` yields the rows
in the order of their keys, and `maybe_cell(row_key, column_name)` a single cell.

Tables merge by collecting them into a table. A row of a later table replaces the row of an earlier
one with the same key.

```text
ID;PWXL;N;E
B;X62;Y929;D0
C;X1;Y1;K"unitBalanceID"
C;X2;K"goldcost"
C;X1;Y2;K"hpea"
C;X2;K75
E
```

The cell in the column `goldcost` of the row 2 is `75` here. Every cell is a text, also a number, and
the rule that reads it converts it. Formulas and formats are not read.

The key of a row is its index and not the identity of the object in it. Two files may
list the same object at different indices, so files are merged by the identity of their objects and not as
tables.
