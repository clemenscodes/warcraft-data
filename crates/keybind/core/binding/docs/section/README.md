# The section

`Section` is what a file states about one object: the kind of the object and the fields in the order of
the file. `add_field` returns it with one more field, `texts` iterates over the texts of a key, and
`maybe_value` is the first of them that parses. A text that does not parse is ignored, so a later line
with the same key counts.

The section borrows the text of the file, and only the binding it makes contains texts of its own.
