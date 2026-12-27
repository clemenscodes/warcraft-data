use crate::content::FileContent;
use domain_driven_design_core::port::DrivenPort;
use extraction_core_image::Image;

pub trait ImageDecoder: DrivenPort {
    type ImageDecoderError;

    fn try_decode_image(&self, content: &FileContent) -> Result<Image, Self::ImageDecoderError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::content::FileContent;
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_core::port::{DrivenPort, Port};
        use extraction_core_image::Image;
        use extraction_core_image::tests::fixture::image_factory;

        pub(crate) struct ImageDecoder;

        impl Layer for ImageDecoder {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for ImageDecoder {}

        impl Port for ImageDecoder {}

        impl DrivenPort for ImageDecoder {}

        impl crate::image::decoder::ImageDecoder for ImageDecoder {
            type ImageDecoderError = String;

            fn try_decode_image(
                &self,
                content: &FileContent,
            ) -> Result<Image, Self::ImageDecoderError> {
                if content.bytes().is_empty() {
                    Err(String::from("the image is empty"))
                } else {
                    Ok(image_factory())
                }
            }
        }
    }
}
