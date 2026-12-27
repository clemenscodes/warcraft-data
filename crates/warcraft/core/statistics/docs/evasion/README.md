# The evasion

`Evasion` contains the chance of a unit to evade an attack, from 0 to 1. `percent` returns it in
percent, and `is_zero` states whether the unit never evades. `resolve_survival_factor` returns the
factor by which it raises the effective hit points, with a chance of at most 95 percent, so the
factor is finite.
