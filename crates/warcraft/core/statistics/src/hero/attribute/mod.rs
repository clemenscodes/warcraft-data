use crate::count_figure::CountFigure;
use crate::floor_count::FloorCount;
use crate::gain::Gain;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use warcraft_core_quantity::GrowthRate;

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct AttributeStatistic {
    point_count: u32,
    bonus_point_count: u32,
    growth: Gain,
}

impl Layer for AttributeStatistic {
    type Layer = DomainLayer;
}

impl AttributeStatistic {
    pub fn point_count(&self) -> u32 {
        self.point_count
    }

    pub fn bonus_point_count(&self) -> u32 {
        self.bonus_point_count
    }

    pub fn growth(&self) -> Gain {
        self.growth
    }
}

impl From<(u32, GrowthRate, u32)> for AttributeStatistic {
    fn from((base_point_count, growth_rate, hero_level): (u32, GrowthRate, u32)) -> Self {
        let growth = Gain::from(f32::from(growth_rate));
        let level_count = hero_level.saturating_sub(1);
        let base_figure = CountFigure::from(base_point_count);
        let level_figure = CountFigure::from(level_count);
        let point_figure = base_figure.figure() + growth.figure() * level_figure.figure();
        let floor_count = FloorCount::from(point_figure);
        let point_count = floor_count.count().max(base_point_count);
        let bonus_point_count = point_count.saturating_sub(base_point_count);
        Self {
            point_count,
            bonus_point_count,
            growth,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attribute_grows_with_every_level_beyond_the_first() {
        let growth_rate = GrowthRate::from(2700);

        let statistic = AttributeStatistic::from((23, growth_rate, 5));

        assert_eq!(statistic.point_count(), 33);
        assert_eq!(statistic.bonus_point_count(), 10);
        assert_eq!(statistic.growth(), Gain::from(2.7));
    }

    #[test]
    fn the_first_level_and_the_level_zero_have_the_base_points() {
        let growth_rate = GrowthRate::from(2700);

        let statistics = [0, 1]
            .map(|hero_level| AttributeStatistic::from((23, growth_rate, hero_level)));

        assert_eq!(
            statistics.map(|statistic| statistic.point_count()),
            [23, 23]
        );
        assert_eq!(
            statistics.map(|statistic| statistic.bonus_point_count()),
            [0, 0]
        );
    }
}
