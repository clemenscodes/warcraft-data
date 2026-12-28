mod values;

use crate::Rule;
use crate::archive_path::ArchivePath;
use crate::source_file::SourceFile;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use extraction_core_record::gameplay_constants::GameplayConstants;
use extraction_core_record::gameplay_constants::bonuses::{
    AgilityBonuses, IntelligenceBonuses, StrengthBonuses,
};
use extraction_core_record::gameplay_constants::damage_matrix::DamageMatrix;
use values::ConstantValues;

const STRENGTH_ATTACK_KEY: &str = "StrAttackBonus";
const STRENGTH_HIT_POINT_KEY: &str = "StrHitPointBonus";
const STRENGTH_REGENERATION_KEY: &str = "StrRegenBonus";
const INTELLIGENCE_MANA_KEY: &str = "IntManaBonus";
const INTELLIGENCE_REGENERATION_KEY: &str = "IntRegenBonus";
const AGILITY_DEFENSE_KEY: &str = "AgiDefenseBonus";
const AGILITY_ATTACK_SPEED_KEY: &str = "AgiAttackSpeedBonus";
const MAXIMUM_HERO_LEVEL_KEY: &str = "MaxHeroLevel";
const NORMAL_ATTACK_KEY: &str = "DamageBonusNormal";
const PIERCE_ATTACK_KEY: &str = "DamageBonusPierce";
const SIEGE_ATTACK_KEY: &str = "DamageBonusSiege";
const MAGIC_ATTACK_KEY: &str = "DamageBonusMagic";
const CHAOS_ATTACK_KEY: &str = "DamageBonusChaos";
const SPELL_ATTACK_KEY: &str = "DamageBonusSpells";
const HERO_ATTACK_KEY: &str = "DamageBonusHero";

const COUNT_KEYS: [&str; 3] = [
    STRENGTH_HIT_POINT_KEY,
    INTELLIGENCE_MANA_KEY,
    MAXIMUM_HERO_LEVEL_KEY,
];

const MULTIPLIER_KEYS: [&str; 12] = [
    STRENGTH_ATTACK_KEY,
    STRENGTH_REGENERATION_KEY,
    INTELLIGENCE_REGENERATION_KEY,
    AGILITY_DEFENSE_KEY,
    AGILITY_ATTACK_SPEED_KEY,
    NORMAL_ATTACK_KEY,
    PIERCE_ATTACK_KEY,
    SIEGE_ATTACK_KEY,
    MAGIC_ATTACK_KEY,
    CHAOS_ATTACK_KEY,
    SPELL_ATTACK_KEY,
    HERO_ATTACK_KEY,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ConstantsFile {
    constants: Option<GameplayConstants>,
}

impl Layer for ConstantsFile {
    type Layer = DomainLayer;
}

impl ValueObject for ConstantsFile {}

impl ConstantsFile {
    pub fn constants(&self) -> GameplayConstants {
        self.constants.unwrap_or_default()
    }

    pub fn has_constants(&self) -> bool {
        self.constants.is_some()
    }

    fn resolve_strength(&self, values: &ConstantValues) -> StrengthBonuses {
        let bonuses = self.constants().strength_bonuses;
        let attack_bonus = values.maybe_multiplier(STRENGTH_ATTACK_KEY);
        let hit_point_bonus = values.maybe_count(STRENGTH_HIT_POINT_KEY);
        let regeneration_bonus = values.maybe_multiplier(STRENGTH_REGENERATION_KEY);
        StrengthBonuses {
            attack_bonus: attack_bonus.unwrap_or(bonuses.attack_bonus),
            hit_point_bonus: hit_point_bonus.unwrap_or(bonuses.hit_point_bonus),
            regeneration_bonus: regeneration_bonus.unwrap_or(bonuses.regeneration_bonus),
        }
    }

    fn resolve_intelligence(&self, values: &ConstantValues) -> IntelligenceBonuses {
        let bonuses = self.constants().intelligence_bonuses;
        let mana_bonus = values.maybe_count(INTELLIGENCE_MANA_KEY);
        let regeneration_bonus = values.maybe_multiplier(INTELLIGENCE_REGENERATION_KEY);
        IntelligenceBonuses {
            mana_bonus: mana_bonus.unwrap_or(bonuses.mana_bonus),
            regeneration_bonus: regeneration_bonus.unwrap_or(bonuses.regeneration_bonus),
        }
    }

    fn resolve_agility(&self, values: &ConstantValues) -> AgilityBonuses {
        let bonuses = self.constants().agility_bonuses;
        let defense_bonus = values.maybe_multiplier(AGILITY_DEFENSE_KEY);
        let attack_speed_bonus = values.maybe_multiplier(AGILITY_ATTACK_SPEED_KEY);
        AgilityBonuses {
            defense_bonus: defense_bonus.unwrap_or(bonuses.defense_bonus),
            attack_speed_bonus: attack_speed_bonus.unwrap_or(bonuses.attack_speed_bonus),
        }
    }

    fn resolve_matrix(&self, values: &ConstantValues) -> DamageMatrix {
        let matrix = self.constants().damage_matrix;
        let resolve_attack = |key_text: &str, standard_effectiveness| {
            values
                .maybe_effectiveness(key_text)
                .unwrap_or(standard_effectiveness)
        };
        DamageMatrix {
            normal_attack: resolve_attack(NORMAL_ATTACK_KEY, matrix.normal_attack),
            pierce_attack: resolve_attack(PIERCE_ATTACK_KEY, matrix.pierce_attack),
            siege_attack: resolve_attack(SIEGE_ATTACK_KEY, matrix.siege_attack),
            magic_attack: resolve_attack(MAGIC_ATTACK_KEY, matrix.magic_attack),
            chaos_attack: resolve_attack(CHAOS_ATTACK_KEY, matrix.chaos_attack),
            spell_attack: resolve_attack(SPELL_ATTACK_KEY, matrix.spell_attack),
            hero_attack: resolve_attack(HERO_ATTACK_KEY, matrix.hero_attack),
        }
    }
}

impl Rule for ConstantsFile {
    fn recognizes_path(path: &ArchivePath) -> bool {
        let lowercase_name = path.file_name().to_ascii_lowercase();
        lowercase_name == "miscgame.txt" && path.text().contains("war3.w3mod:units")
    }

    fn parse_file(source_file: &SourceFile) -> Self {
        let standard = Self::default();
        let values = ConstantValues::from(source_file.text());
        let has_constants = COUNT_KEYS
            .into_iter()
            .any(|key_text| values.maybe_count(key_text).is_some())
            || MULTIPLIER_KEYS
                .into_iter()
                .any(|key_text| values.has_multiplier(key_text));
        let maximum_hero_level = values.maybe_count(MAXIMUM_HERO_LEVEL_KEY);
        let constants = GameplayConstants {
            strength_bonuses: standard.resolve_strength(&values),
            intelligence_bonuses: standard.resolve_intelligence(&values),
            agility_bonuses: standard.resolve_agility(&values),
            maximum_hero_level: maximum_hero_level
                .unwrap_or(standard.constants().maximum_hero_level),
            damage_matrix: standard.resolve_matrix(&values),
        };
        Self {
            constants: has_constants.then_some(constants),
        }
    }

    fn merge_file(self, supplement: Self) -> Self {
        Self {
            constants: supplement.constants.or(self.constants),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_file::tests::fixture::source_file_factory;
    use alloc::format;
    use extraction_core_record::gameplay_constants::damage_matrix::DamageEffectiveness;
    use extraction_core_record::quantity::Multiplier;

    mod fixture {
        use super::*;

        pub(super) const PATH: &str = "war3.w3mod:units/MiscGame.txt";

        pub(super) fn constants_factory(text: &str) -> GameplayConstants {
            let source_file = source_file_factory(PATH, text);
            let constants_file = ConstantsFile::default().append_file(&source_file);
            constants_file.constants()
        }

        pub(super) fn effectiveness_factory(thousandths: [u32; 8]) -> DamageEffectiveness {
            DamageEffectiveness {
                multipliers: thousandths.map(Multiplier::from),
            }
        }
    }

    #[test]
    fn the_base_file_alone_states_the_constants() {
        let paths = [
            fixture::PATH,
            "war3.w3mod:units/miscdata.txt",
            "war3.w3mod:_balance/custom_v1.w3mod:units/miscgame.txt",
        ]
        .map(ArchivePath::from);

        let flags = paths.each_ref().map(ConstantsFile::recognizes_path);

        assert_eq!(flags, [true, false, false]);
    }

    #[test]
    fn a_file_with_a_number_for_a_key_has_constants() {
        let texts = [
            "",
            "[Misc]\nCycloneStasis=0\n",
            "strattackbonus=2\nStrAttackBonus=x\nMaxHeroLevel=1.5\nDamageBonusHero=\nDamageBonusSiege=x,y\n",
            "MaxHeroLevel=10\n",
            "AgiDefenseBonus=0.3\n",
            "DamageBonusHero=x,1.0\n",
        ];

        let flags = texts.map(|text| {
            let source_file = source_file_factory(fixture::PATH, text);
            ConstantsFile::parse_file(&source_file).has_constants()
        });

        assert_eq!(flags, [false, false, false, true, true, true]);
        assert!(!ConstantsFile::default().has_constants());
    }

    #[test]
    fn every_key_alone_states_a_constant() {
        let key_texts = [
            "StrAttackBonus",
            "StrHitPointBonus",
            "StrRegenBonus",
            "IntManaBonus",
            "IntRegenBonus",
            "AgiDefenseBonus",
            "AgiAttackSpeedBonus",
            "MaxHeroLevel",
            "DamageBonusNormal",
            "DamageBonusPierce",
            "DamageBonusSiege",
            "DamageBonusMagic",
            "DamageBonusChaos",
            "DamageBonusSpells",
            "DamageBonusHero",
        ];

        let flags = key_texts.map(|key_text| {
            let source_file = source_file_factory(fixture::PATH, &format!("{key_text}=1\n"));
            ConstantsFile::parse_file(&source_file).has_constants()
        });

        assert_eq!(flags, [true; 15]);
    }

    #[test]
    fn a_later_file_replaces_an_earlier_one_where_it_has_constants() {
        let texts = ["MaxHeroLevel=12\n", "MaxHeroLevel=15\n", ""];
        let [base_file, constants_file, empty_file] = texts
            .map(|text| ConstantsFile::parse_file(&source_file_factory(fixture::PATH, text)));

        let result_file = base_file.merge_file(constants_file).merge_file(empty_file);

        assert!(result_file.has_constants());
        assert_eq!(result_file.constants().maximum_hero_level, 15);
    }

    #[test]
    fn a_file_without_constants_yields_the_standard() {
        let text = "[Misc]\nstrattackbonus=2\nStrAttackBonus=x\nMaxHeroLevel=ten\n";

        let constants = fixture::constants_factory(text);

        assert_eq!(constants, GameplayConstants::default());
    }

    #[test]
    fn the_last_number_of_a_key_wins() {
        let text = "MaxHeroLevel=12\n[Misc]\nStrAttackBonus=2 // remark\nStrAttackBonus=x\n\
                    StrHitPointBonus=30\nStrRegenBonus=0.1\nIntManaBonus=16\nIntRegenBonus=0.2\n\
                    AgiDefenseBonus=0.4\nAgiAttackSpeedBonus=0.03\n";

        let constants = fixture::constants_factory(text);

        let multipliers = [2000, 100, 200, 400, 30].map(Multiplier::from);
        let [
            attack_bonus,
            regeneration_bonus,
            mana_regeneration_bonus,
            defense_bonus,
            attack_speed_bonus,
        ] = multipliers;
        let expectation = GameplayConstants {
            strength_bonuses: StrengthBonuses {
                attack_bonus,
                hit_point_bonus: 30,
                regeneration_bonus,
            },
            intelligence_bonuses: IntelligenceBonuses {
                mana_bonus: 16,
                regeneration_bonus: mana_regeneration_bonus,
            },
            agility_bonuses: AgilityBonuses {
                defense_bonus,
                attack_speed_bonus,
            },
            maximum_hero_level: 12,
            damage_matrix: GameplayConstants::default().damage_matrix,
        };
        assert_eq!(constants, expectation);
    }

    #[test]
    fn an_attack_has_the_standard_multiplier_where_its_list_has_none() {
        let text = "DamageBonusNormal=1,2,3,4,5,6,7,8,9\nDamageBonusPierce=2.00, x, 0.5\n\
                    DamageBonusSiege=\nDamageBonusMagic=4\nDamageBonusChaos=5\n\
                    DamageBonusSpells=6\nDamageBonusHero=7\nDamageBonusHero=8\n";

        let constants = fixture::constants_factory(text);

        let expectation = DamageMatrix {
            normal_attack: fixture::effectiveness_factory([
                1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000,
            ]),
            pierce_attack: fixture::effectiveness_factory([
                2000, 1000, 500, 1000, 1000, 1000, 1000, 1000,
            ]),
            siege_attack: fixture::effectiveness_factory([1000; 8]),
            magic_attack: fixture::effectiveness_factory([
                4000, 1000, 1000, 1000, 1000, 1000, 1000, 1000,
            ]),
            chaos_attack: fixture::effectiveness_factory([
                5000, 1000, 1000, 1000, 1000, 1000, 1000, 1000,
            ]),
            spell_attack: fixture::effectiveness_factory([
                6000, 1000, 1000, 1000, 1000, 1000, 1000, 1000,
            ]),
            hero_attack: fixture::effectiveness_factory([
                8000, 1000, 1000, 1000, 1000, 1000, 1000, 1000,
            ]),
        };
        assert_eq!(constants.damage_matrix, expectation);
    }
}
