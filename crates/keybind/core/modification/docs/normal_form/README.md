# The normal form

`NormalForm::from((&catalog, &grids, default_keys))` is computed once from the default file.
`normalize_keys` brings a file into the form the game reads without a surprise:

1. The file is an overlay of the baseline.
2. Abilities without a visible button are removed.
3. The commands of construction, the abilities of a morph and the talents have a mirror of their
   source.
4. An off state without a cell of its own has the position of its ability.
5. Every upgrade has a token for each tier.

The normal form of a normal form is the same file.
