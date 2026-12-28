# The images

The game stores its images in formats that no other program reads easily. An extraction decodes them
into an `Image` and encodes that for its destination. The two ports of this module do both.

`Image::try_from((size, color_space, pixel_bytes))` takes the bytes of the pixels without copying them, four
for every pixel, and is an `ImageError` where their count does not fit the size.

The files of the game name an icon with the extension `blp`, such as
`ReplaceableTextures\CommandButtons\BTNPeasant.blp`. The archive contains most of them as `dds` under a path
in lowercase letters, `war3.w3mod:replaceabletextures/commandbuttons/btnpeasant.dds`, and only some as `blp`.
The same path below `war3.w3mod:_hd.w3mod:` is the icon in the graphics of Reforged.
