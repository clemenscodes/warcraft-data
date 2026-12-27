# The source file

`SourceFile` is a path with the text of its file. It is made from the bytes of the file, and bytes that
are no text are a `SourceFileError` with the path. A rule parses a source file, so no rule can fail.
