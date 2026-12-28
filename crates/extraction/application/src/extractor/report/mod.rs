pub mod undecoded_image;

use crate::file_destination::path::DestinationPath;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use undecoded_image::UndecodedImage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractionReport<ImageDecoderError> {
    destination_paths: Vec<DestinationPath>,
    undecoded_images: Vec<UndecodedImage<ImageDecoderError>>,
}

impl<ImageDecoderError> Layer for ExtractionReport<ImageDecoderError> {
    type Layer = ApplicationLayer;
}

impl<ImageDecoderError> ExtractionReport<ImageDecoderError> {
    pub fn destination_paths(&self) -> &[DestinationPath] {
        &self.destination_paths
    }

    pub fn undecoded_images(&self) -> &[UndecodedImage<ImageDecoderError>] {
        &self.undecoded_images
    }

    pub(crate) fn append_path(self, destination_path: DestinationPath) -> Self {
        let Self {
            mut destination_paths,
            undecoded_images,
        } = self;
        destination_paths.push(destination_path);
        Self {
            destination_paths,
            undecoded_images,
        }
    }

    pub(crate) fn append_image(self, image: UndecodedImage<ImageDecoderError>) -> Self {
        let Self {
            destination_paths,
            mut undecoded_images,
        } = self;
        undecoded_images.push(image);
        Self {
            destination_paths,
            undecoded_images,
        }
    }
}

impl<ImageDecoderError> Default for ExtractionReport<ImageDecoderError> {
    fn default() -> Self {
        Self {
            destination_paths: Vec::new(),
            undecoded_images: Vec::new(),
        }
    }
}
