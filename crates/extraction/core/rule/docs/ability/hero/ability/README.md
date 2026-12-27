# The ability of a hero

`HeroAbility` is one row of a hero. An ability with three levels is a standard one, any other is an
ultimate ability with one level. A row whose race has no heroes, or whose comment names no hero, states
no ability.

The columns `Cool1` and those after it state the cooldown of a level in seconds with decimals, such as
`0.5`. They are read as thousandths, so a cooldown below a second does not become zero.
