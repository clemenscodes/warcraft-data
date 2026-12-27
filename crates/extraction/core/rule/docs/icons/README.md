# The icons

`Icons` contains the path of an icon for every section of a file, read from one key such as `Art`. Where
the section has no such key, `Art:sd` states the icon.

An `Art:sd` that a section does not use belongs to the next section that states neither key, unless a
section between them states an `Art:sd` of its own.

`Art:sd` is the icon in the classic graphics, `Art:hd` the one in the graphics of Reforged. `Art` applies to
both, and `Art:hd` is not read.

The files of skins may start with a byte order mark, which is removed here. Otherwise it would hide the
header of the first section.
