# extraction_infrastructure_image_decoder_direct_draw_surface

The port `extraction_application::image::decoder::ImageDecoder` filled for the format DDS, in which
the game stores its icons and textures. `ImageDecoder` reads the header with the crate `ddsfile` and
decodes the blocks with the crate `bcdec_rs`.

It belongs to the layer of the infrastructure and has the tags `extraction` and `infrastructure`.
Its tests build their surfaces in memory and are run by
`cargo nextest run --profile debug -p extraction_infrastructure_image_decoder_direct_draw_surface`.

## The book

- [The image decoder](docs/image_decoder/README.md)
- [The pixel format](docs/pixel_format/README.md)
- [The block compression](docs/pixel_format/block_compression/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
