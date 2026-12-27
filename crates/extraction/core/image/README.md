# extraction_core_image

The images of the game and the format BLP. `Image` is the pixels of an image with its
`size::ImageSize` and its `color_space::ColorSpace`, whatever format it comes from.
`blizzard_picture::BlizzardPicture` decodes the older format of Blizzard from the bytes of a file,
without a library. The other formats are decoded by the adapters of the image decoder.

It belongs to the layer of the domain and has the tags `extraction` and `domain`. It declares no
port. Its feature `fixture` publishes `tests::fixture::image_factory` and
`blizzard_picture::tests::fixture::picture_bytes_factory` to the tests of other crates. Its tests are
pure unit tests, run by `cargo nextest run --profile debug -p extraction_core_image`.

## The book

- [The image](docs/image/README.md)
- [The size](docs/size/README.md)
- [The color space](docs/color_space/README.md)
- [The error of an image](docs/error/README.md)
- [The picture of Blizzard](docs/blizzard_picture/README.md)
- [The header of a picture](docs/blizzard_picture/header/README.md)
- [The depth of the alpha](docs/blizzard_picture/alpha_depth/README.md)
- [The bytes of a picture](docs/blizzard_picture/bytes/README.md)
- [The error of a picture](docs/blizzard_picture/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
