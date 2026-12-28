# The identity

`ObjectIdentity` names an object of the game: a unit, an ability, an upgrade, an item, a command or
a section of the system hotkeys. It is made with `ObjectIdentity::from(text)`, or with
`ObjectIdentity::new(text)` in a constant, and `text` hands the text back as it was spelled.

The files of the game spell the same identity in different cases, `Acvs` in the list of a unit and
`ACvs` in the table of the abilities. So two identities compare, order and hash without regard to
the case of ASCII, and any map or set merges the spellings. None of the three allocates.

`compare_text(text)` compares an identity with a text of any lifetime in the order of the
identities. A list in that order is searched with
`identities.binary_search_by(|identity| identity.compare_text(text))`.
