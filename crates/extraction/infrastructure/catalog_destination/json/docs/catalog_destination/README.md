# The destination

`CatalogDestination::from(document_path)` contains the path of the document. `try_write_catalog` writes
the document into a temporary file in the directory of the document, waits until the disk has it, and
renames it to the path of the document. The rename replaces the document in one step, so the file
always contains a complete document. An error before the rename removes the temporary file and leaves
the document as it was.

The directory has to exist. The same catalog always yields the same bytes.
