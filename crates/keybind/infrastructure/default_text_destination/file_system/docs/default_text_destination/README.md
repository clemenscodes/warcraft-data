# The destination

`DefaultTextDestination::from(template_path)` contains the path of the template. `try_write_text` writes the
text into a temporary file in the directory of the template, waits until the disk has it, and renames it to
the path of the template. The rename replaces the template in one step, so the file always contains a
complete template. An error before the rename removes the temporary file and leaves the template as it was.

The directory has to exist.
