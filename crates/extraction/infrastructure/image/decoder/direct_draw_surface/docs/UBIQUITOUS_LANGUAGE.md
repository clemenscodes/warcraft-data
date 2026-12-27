# The ubiquitous language

| Word | What it means |
|---|---|
| Alpha Color | The compression BC3, whose block has an alpha channel beside its colors. |
| Block | A square of four by four pixels, the unit of the compression. |
| Block Byte Count | How many bytes a compressed block has. |
| Block Bytes | The bytes of the compressed blocks. |
| Block Compression | The compression of a surface: BC1 with colors alone or BC3 with an alpha channel. |
| Block Pixel Byte Count | How many bytes the pixels of a block have. |
| Block Row | The compressed blocks beside each other across the width of an image. |
| Block Row Byte Count | How many bytes a row of blocks has. |
| Blocks | The decoded blocks of a row. |
| Color | The compression BC1, whose block has colors alone. |
| Decode Block | Yield the pixels of a compressed block. |
| Decode Blocks | Yield the pixels of an image from its compressed blocks. |
| Decode Row | Yield the pixels of a row of blocks, cut at the width of the image. |
| Edge Byte Count | How many bytes the pixels along the edge of a block have. |
| Edge Pixel Count | How many pixels the edge of a block has. |
| Extraction Infrastructure Image Decoder Direct Draw Surface | The crate extraction_infrastructure_image_decoder_direct_draw_surface, the decoder of the format DDS. |
| Maybe Format | The format the header of a surface names, or none. |
| Pixel Format | The compression and the color space of a surface. |
| Row | A row of pixels in a block. |
| Row Block Count | How many blocks a row of blocks has. |
| Row Byte Count | How many bytes a row of pixels has. |
| Surface | A file of the format DDS, a texture of the graphics card. |
