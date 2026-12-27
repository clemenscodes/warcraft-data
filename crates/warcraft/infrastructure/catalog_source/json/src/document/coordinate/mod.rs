use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use serde::{Deserialize, Serialize};
use warcraft_core_grid::{Coordinate, CoordinateError};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Deserialize, Serialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct CoordinateRecord {
    coordinate: Coordinate,
}

impl Layer for CoordinateRecord {
    type Layer = InfrastructureLayer;
}

impl From<Coordinate> for CoordinateRecord {
    fn from(coordinate: Coordinate) -> Self {
        Self { coordinate }
    }
}

impl From<CoordinateRecord> for Coordinate {
    fn from(record: CoordinateRecord) -> Self {
        record.coordinate
    }
}

impl TryFrom<String> for CoordinateRecord {
    type Error = CoordinateError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
            .map(|coordinate: Coordinate| Self { coordinate })
    }
}

impl From<CoordinateRecord> for String {
    fn from(record: CoordinateRecord) -> Self {
        record.coordinate.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coordinate_reads_from_its_column_and_row() {
        let text = r#""3,1""#;

        let record: CoordinateRecord = serde_json::from_str(text).unwrap();

        let coordinate = Coordinate::from(record);
        assert_eq!(coordinate.to_string(), "3,1");
    }

    #[test]
    fn a_coordinate_serializes_as_its_column_and_row() {
        let coordinate: Coordinate = "2,0".parse().unwrap();

        let record = CoordinateRecord::from(coordinate);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(text, r#""2,0""#);
    }

    #[test]
    fn a_text_outside_the_grid_is_an_error() {
        let text = String::from("4,0");

        let error = CoordinateRecord::try_from(text).unwrap_err();

        assert_eq!(error.to_string(), "the grid has no column 4");
    }
}
