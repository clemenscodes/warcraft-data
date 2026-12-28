# The ability

`AbilityDocument` is the definition of an ability. Every field is left out where it has its default.

| Field | What it contains |
|---|---|
| `maximum_level`, `class` | the maximum level and the class |
| `cooldowns` | the cooldown of each level in milliseconds |
| `evasion_chances` | the chance of evasion of each level in thousandths |
| `default_button_position`, `default_research_button_position` | the coordinates of its buttons |
| `ubertip`, `research_ubertip` | the texts, with their color codes |
| `code`, `morph_unit` | the identity of its base and of the unit it turns its caster into |
| `off_state` | see [The off state](off_state/README.md) |

`cooldowns` and `evasion_chances` have an entry for every level an ability can have; a level the
ability lacks is `0`.
