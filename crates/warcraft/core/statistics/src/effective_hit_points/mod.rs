use crate::armor::ArmorFigure;
use crate::count_figure::CountFigure;
use crate::evasion::Evasion;
use crate::hit_points::HitPoints;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, PartialOrd, Copy, Default)]
pub struct EffectiveHitPoints {
    figure: f32,
}

impl Layer for EffectiveHitPoints {
    type Layer = DomainLayer;
}

impl EffectiveHitPoints {
    pub fn figure(&self) -> f32 {
        self.figure
    }
}

impl From<(HitPoints, ArmorFigure, Evasion)> for EffectiveHitPoints {
    fn from((hit_points, armor, evasion): (HitPoints, ArmorFigure, Evasion)) -> Self {
        let count_figure = CountFigure::from(hit_points.point_count());
        let armor_factor = armor.resolve_survival_factor();
        let evasion_factor = evasion.resolve_survival_factor();
        let figure = count_figure.figure() * armor_factor * evasion_factor;
        Self { figure }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_of_armor_adds_six_percent_to_the_hit_points() {
        let hit_points = HitPoints::from(850);
        let armor = ArmorFigure::from(3.0);
        let evasion = Evasion::default();

        let effective_hit_points = EffectiveHitPoints::from((hit_points, armor, evasion));

        assert!((effective_hit_points.figure() - 1003.0).abs() < 0.5);
    }

    #[test]
    fn an_evasion_raises_the_effective_hit_points() {
        let hit_points = HitPoints::from(1000);
        let armor = ArmorFigure::default();
        let evasion = Evasion::from(0.2);

        let effective_hit_points = EffectiveHitPoints::from((hit_points, armor, evasion));

        assert!((effective_hit_points.figure() - 1250.0).abs() < 0.5);
    }
}
