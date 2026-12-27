# The path in the archive

`ArchivePath` is the path of a file in the archive of the game. A backslash becomes a slash, and the
case stays, because some rules compare it and others ignore it.

- `is_base_file()` accepts the units directory of the game itself.
- `is_balance_file()` accepts the overlays of the balance as well, but no file the game does not use.
- `is_english_file()` accepts the units directory of the English language.

An overlay is another balance and no addition to the base. The items a shop sells there would mix with
those of the base, so only the tables of abilities and upgrades are read from an overlay.

A segment that ends in `.w3mod:` is a directory of its own, and one contains another:

| Start of the path | What is there |
|---|---|
| `war3.w3mod:units/` | the tables, the buttons and the icons of the base |
| `war3.w3mod:_balance/melee_v0.w3mod:units/` | the overlay of a balance, with the same names of files |
| `war3.w3mod:_locales/enus.w3mod:units/` | the names and the tooltips in English |
| `war3.w3mod:_locales/dede.w3mod:units/` | the same files in German, as in every other language |
| `war3.w3mod:_hd.w3mod:` | the files of the graphics of Reforged |

The language is a part of the path, so the texts are English whatever language the installed game has.
