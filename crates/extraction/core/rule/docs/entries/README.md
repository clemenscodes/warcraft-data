# The entries

`Entries` contains what a file states, by the exact text of the identity. The files of the game do not
write an identity in one case, and `AChV` and `AChv` can both have an entry, so the entries stay
apart and iterate in the order of the bytes. `maybe_entry()` compares the case, and
`maybe_similar_entry()` falls back to the first identity in any case.

Collecting pairs preserves the last entry of an identity. `merge_entry()` and `merge_entries()` supplement an
existing entry instead, by the rule of its `Entry`.
