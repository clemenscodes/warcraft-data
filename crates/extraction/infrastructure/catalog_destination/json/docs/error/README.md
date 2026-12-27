# The error

`CatalogDestinationError` states the path and what is wrong:

| Variant | What is wrong |
|---|---|
| `FileName` | the path names no file |
| `Document` | the text of the document did not reach the temporary file |
| `File` | the file system refuses the temporary file or the rename |
| `Removal` | the temporary file remains after an error, which it states as well |
