use crate::archive::Archive;
use crate::file_destination::FileDestination;
use crate::image::decoder::ImageDecoder;
use crate::image::encoder::ImageEncoder;

pub trait ExtractorComposition {
    type Archive: Archive;
    type ImageDecoder: ImageDecoder;
    type ImageEncoder: ImageEncoder;
    type FileDestination: FileDestination;
}
