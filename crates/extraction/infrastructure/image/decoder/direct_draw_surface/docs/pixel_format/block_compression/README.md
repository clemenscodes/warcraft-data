# The block compression

Both compressions store squares of four by four pixels. `BlockCompression::Color` is BC1, with eight
bytes for a block, and `BlockCompression::AlphaColor` is BC3, with sixteen, of which half are the
alpha channel.

An image whose width or height is no multiple of four has blocks that reach beyond its edge. Their
pixels outside the image are cut.
