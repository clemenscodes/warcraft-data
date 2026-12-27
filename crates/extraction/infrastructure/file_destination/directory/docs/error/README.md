# The error

`FileDestinationError` states the path and what is wrong:

| Variant | What is wrong |
|---|---|
| `Path` | the path is no [relative path](../relative_path/README.md) |
| `SymbolicLink` | a symbolic link leads out of the directory, to the target it states |
| `File` | the file system refuses a directory, the temporary file or the rename |
| `Removal` | the temporary file remains after an error, which it states as well |
