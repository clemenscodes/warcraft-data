# The record of a catalog

`CatalogRecord` is the complete game data as plain data with public fields, and what crosses both
ports. An identity is its text, a count an integer, a fraction an integer in thousandths, a cooldown
an integer in milliseconds, and a choice an enum of this crate.

A record states what the game contains and checks nothing. `Catalog::from(record)` takes a record
whose texts are static, because an identity of the catalog borrows from them, and moves every text.
