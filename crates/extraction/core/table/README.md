# extraction_core_table

The tables of the format SLK, in which Warcraft III stores the data of its units, abilities, items
and upgrades. `Table` in `lib.rs` is made from the text of a file. `column::Columns` are its named
columns, `row::Row` is a row of cells, and `row::view::RowView` reaches the cells of a row by the
names of the columns.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p extraction_core_table`.

## The book

- [The table](docs/table/README.md)
- [The record](docs/record/README.md)
- [The column](docs/column/README.md)
- [The key of a column](docs/column/key/README.md)
- [The row](docs/row/README.md)
- [The key of a row](docs/row/key/README.md)
- [The view of a row](docs/row/view/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
