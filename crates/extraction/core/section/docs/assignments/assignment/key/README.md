# The key

A file is strict or lenient about its keys, so `Key` yields three texts:

- `text()` is the text up to the equals sign, for the files of the skins, where `Art =` is no `Art=`.
- `trimmed_text()` has no blanks around it, for the constants of the gameplay, whose case counts.
- `lowercase_text()` is the trimmed text in lower case, for every other file.

A colon belongs to the key: `Art`, `Art:sd` and `Ubertip:melee,V0` are three keys. The part behind the
colon names the graphics or the balance the value applies to.
