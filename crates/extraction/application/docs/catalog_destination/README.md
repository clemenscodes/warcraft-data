# The destination of the catalog

`CatalogDestination` is the driven port that receives the extracted game data as a `CatalogRecord` of
`extraction_core_record`. Its adapter replaces the document of an earlier extraction or leaves it
as it is where it fails.

The record names an icon by a path in lowercase letters below the directory of the textures, such as
`commandbuttons/btnpeasant.blp`. [The images](../image/README.md) states where the archive has it. The record
contains no image and no sound of the game, so a program that shows an icon reads it from an installed game
or from an extraction of images.
