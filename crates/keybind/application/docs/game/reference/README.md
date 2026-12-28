# The reference of the game

`GameReference` is the application service an editor reads while it runs. It composes the catalog, the
grids of every unit and the normal form of the default keys once, in the order they need each other.
`parse_keys` reads a text into its normal form, `import_text` reads the text of a person and counts what
it contains. A clone shares its content.
