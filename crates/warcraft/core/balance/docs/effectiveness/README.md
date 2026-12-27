# The effectiveness of a damage

`DamageEffectiveness` is a row of the damage matrix: the multipliers of one attack type in the order
of `DefenseType::DEFENSE_TYPES`. `resolve_multiplier(defense_type)` returns the multiplier against a
defense type. The default is the full damage against every defense type.
