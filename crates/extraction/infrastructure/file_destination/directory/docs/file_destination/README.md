# The destination

`FileDestination::from(directory_path)` contains the directory. `try_write_file` creates the directory
and the directories the path of the file needs, writes the content into a temporary file beside the
file, waits until the disk has it, and renames it to the path of the file. The rename replaces a file in
one step. An error removes the temporary file and leaves an earlier file as it was.

Every directory on the way is resolved before anything is created inside it. A symbolic link that
leads out of the directory is an error, and one that stays inside it is followed. Where the path of the
file itself is a symbolic link, the rename replaces the link and leaves its target alone.

Nobody else may change the directory during an extraction: a link created between the check and the
write is not noticed.
