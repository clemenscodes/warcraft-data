use crate::content::FileContent;
use crate::image::Image;
use domain_driven_design_application::port::DrivenPort;

pub trait ImageEncoder: DrivenPort {
    type ImageEncoderError;

    fn file_extension(&self) -> &str;

    fn try_encode_image(&self, image: &Image) -> Result<FileContent, Self::ImageEncoderError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::content::FileContent;
        use crate::image::Image;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Default)]
        pub(crate) struct ImageEncoder {
            pub(crate) error: Option<String>,
        }

        impl Layer for ImageEncoder {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for ImageEncoder {}

        impl Port for ImageEncoder {}

        impl DrivenPort for ImageEncoder {}

        impl crate::image::encoder::ImageEncoder for ImageEncoder {
            type ImageEncoderError = String;

            fn file_extension(&self) -> &str {
                "png"
            }

            fn try_encode_image(
                &self,
                image: &Image,
            ) -> Result<FileContent, Self::ImageEncoderError> {
                match &self.error {
                    Some(error) => Err(error.clone()),
                    None => {
                        let bytes = image.pixel_bytes().to_vec();
                        Ok(FileContent::from(bytes))
                    }
                }
            }
        }
    }
}
