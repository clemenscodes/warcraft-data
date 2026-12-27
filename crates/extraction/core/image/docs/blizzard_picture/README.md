# The picture of Blizzard

`BlizzardPicture::try_from(bytes)` decodes a file of the format BLP in its first version, in which
some icons of the game exist alone. It converts into an `Image`. Only a picture with a palette is
decoded; one compressed as JPEG is an error.

| Offset | What is stored there |
|---|---|
| 0 | the signature `BLP1` |
| 4 | the compression, 1 for a palette |
| 8 | the depth of the alpha in bits |
| 12 | the width |
| 16 | the height |
| 20 | the type and the subtype, which are not read |
| 28 | the offsets of the mipmaps, of which the first counts |
| 92 | the sizes of the mipmaps, which are not read |
| 156 | the palette, whose colors are a blue, a green, a red and an unused byte |

At the offset of the first mipmap there is an index into the palette for every pixel, and after the
indices the alphas. The unused byte of a color is no alpha.
