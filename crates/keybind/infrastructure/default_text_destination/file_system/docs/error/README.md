# The error

`DefaultTextDestinationError` states the path and what is wrong:

| Variant | What is wrong |
|---|---|
| `FileName` | the path names no file |
| `File` | the file system refuses the temporary file, its text or the rename |
| `Removal` | the temporary file remains after an error, which it states as well |
