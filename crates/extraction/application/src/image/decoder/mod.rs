use crate::content::FileContent;
use crate::image::Image;
use domain_driven_design_application::port::DrivenPort;

pub trait ImageDecoder: DrivenPort {
    type ImageDecoderError;

    fn try_decode_image(&self, content: &FileContent) -> Result<Image, Self::ImageDecoderError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::content::FileContent;
        use crate::image::Image;
        use crate::image::tests::fixture::image_factory;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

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
