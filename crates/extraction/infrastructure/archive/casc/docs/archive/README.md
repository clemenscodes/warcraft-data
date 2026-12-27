# The archive

`Archive` lists the paths of a storage and reads its files. CascLib opens a storage from the
directory of the installation or from its directory `Data`, and it never writes there.

A storage names files whose content the game never downloaded, such as the sounds of another
language. CascLib reports the code 1007 for them, and the archive yields their content as empty.
Every other failure of a read is an error.

CascLib allows a storage to move to another thread and forbids two threads to use it at once, so an
`Archive` is `Send` and not `Sync`.

The archive reads the storage on the disk and nothing else: neither the memory of a running game nor a
server.
