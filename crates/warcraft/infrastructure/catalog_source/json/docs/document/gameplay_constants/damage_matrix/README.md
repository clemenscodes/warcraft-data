# The damage matrix

`DamageMatrixRecord` contains a row for each type of an attack, from `normal_attack` to
`hero_attack`. A row lists the multipliers in thousandths against light, medium, heavy, fortified,
normal, hero and divine armor and against no armor, in this order. It converts into a `DamageMatrix`
and back.
