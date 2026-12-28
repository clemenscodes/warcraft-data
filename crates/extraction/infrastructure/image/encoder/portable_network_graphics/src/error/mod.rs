use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use image::ImageError;
use std::fmt;

#[derive(Debug)]
pub struct ImageEncoderError {
    error: ImageError,
}

impl Layer for ImageEncoderError {
    type Layer = InfrastructureLayer;
}

impl From<ImageError> for ImageEncoderError {
    fn from(error: ImageError) -> Self {
        Self { error }
    }
}

impl fmt::Display for ImageEncoderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl core::error::Error for ImageEncoderError {}
