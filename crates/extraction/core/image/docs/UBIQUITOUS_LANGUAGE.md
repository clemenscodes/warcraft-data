# The ubiquitous language

| Word | What it means |
|---|---|
| Alpha | The opacity of a pixel, from zero for a transparent one to the largest byte for an opaque one. |
| Alpha Byte | A byte of a picture that contains the alphas of its next pixels. |
| Alpha Byte Count | How many bytes the alphas of a picture fill. |
| Alpha Depth | How many bits the alpha of a pixel has: none, one, four or eight. |
| Alpha Offset | Where the alphas of a picture start. |
| Bit Count | A count of bits. |
| Bit Index | The position of a bit in its byte, counted from the lowest. |
| Blizzard Picture | An image of the format BLP in its first version, with a palette of colors, as the older icons of the game are stored. |
| Blue | The blue part of a color. |
| Byte | Eight bits of a file or of an image. |
| Byte Count | A count of bytes. |
| Color Space | What the numbers of a color mean: linear light or the standard space of screens. |
| Compression | The number in the header of a picture that states how its pixels are stored. |
| Compression Offset | Where the compression is stored in a header. |
| Count Byte | Compute how many bytes the alphas of the pixels fill. |
| Count Pixel | Compute how many pixels an image has. |
| Depth Offset | Where the depth of the alpha is stored in a header. |
| Eight Bits | An alpha of a byte for every pixel. |
| End Index | The index after the last byte of a slice. |
| End Offset | The offset after the last byte of a slice. |
| Extraction Core Image | The crate extraction_core_image. |
| Four Bit | The half of a byte. |
| Four Bit Mask | The lower half of a byte. |
| Four Bit Scale | The factor from an alpha of four bits to an alpha of eight. |
| Four Bits | An alpha of half a byte for every pixel, the lower half first. |
| Green | The green part of a color. |
| Header | The first bytes of a picture, which state how the others are stored, and the module of them. |
| Height | The height of an image in pixels. |
| Height Offset | Where the height is stored in a header. |
| Image | The pixels of an image together with its size and its color space. |
| Image Error | The error of bytes that are not the pixels of an image of their size. |
| Image Size | The width and the height of an image. |
| Index Offset | Where the indices of the colors of a picture start. |
| Integer | A number of four bytes in a picture, the lowest byte first. |
| Integer Byte | A byte of an integer of a picture. |
| Integer Byte Count | How many bytes an integer of a picture has. |
| Length | A count of the bytes a part of a picture needs. |
| Linear Light | The color space whose numbers grow with the light, or that a format leaves open. |
| Mipmap Offset | Where the largest version of a picture starts, and where that offset is stored in a header. |
| Offset | A position in the bytes of a picture, counted from its first byte. |
| Opacity | The depth of a picture without an alpha, whose every pixel is opaque. |
| Palette | The colors of a picture, which its pixels name by an index. |
| Palette Byte | A byte of the palette of a picture. |
| Palette Byte Count | How many bytes a palette has. |
| Palette Compression | The compression of a picture with a palette. |
| Palette Index | The index of the color of a pixel in the palette. |
| Palette Indices | The indices of the colors of the pixels of a picture. |
| Palette Offset | Where the palette of a picture starts. |
| Picture | A picture of Blizzard, in the format BLP. |
| Picture Byte | A byte of a picture. |
| Picture Bytes | The bytes of a picture, read by an offset and a length. |
| Picture Header | What the header of a picture states about its pixels. |
| Pixel Byte | One of the four bytes of a pixel: its red, its green, its blue and its alpha. |
| Pixel Byte Count | How many bytes a pixel has, and the error of an image with too many or too few of them. |
| Pixel Count | How many pixels an image has. |
| Red | The red part of a color. |
| Signature | The first four bytes of a picture, which name its format, and the error of bytes without them. |
| Single Bit | An alpha of one bit for every pixel, the lowest bit first. |
| Size | The size of an image, and the module of it. |
| Slice Range | The indices of the bytes of a slice. |
| Standard Red Green Blue | The color space of screens, sRGB. |
| Start Index | The index of the first byte of a slice. |
| Text | The text of an error. |
| Truncation | The error of a picture that ends before its last pixel. |
| Try Parse Integer | Parse the integer at an offset of a picture, or fail where the picture ends before it. |
| Try Slice Byte | Yield the bytes at an offset of a picture, or fail where the picture ends before the last of them. |
| Unpack Alpha | Compute the alphas a byte contains. |
| Width | The width of an image in pixels. |
| Width Offset | Where the width is stored in a header. |
