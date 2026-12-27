# The tokens of the levels

An upgrade with several levels has a list such as `F,F,F` in the file, and the game uses the token of
the level that is researched next. `LevelTokens` contains at least the token of the first level and at
most four tokens.

It is made of a token and a count of levels, of a slice of tokens, or of the text of the list.
`first_token` is the token of the first level, and `tokens` iterates over all of them. The list reads
as the labels of its tokens, so a letter reads as the file spells it, and the key Esc reads as `Esc`.
