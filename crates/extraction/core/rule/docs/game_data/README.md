# The game data

`GameData` contains the result of every rule in a field of its own and is a rule itself. It recognizes a
path as soon as one of its rules does, and `append_file()` passes the file to each of them, because
several rules can read one file.

A new rule is a field of `GameData`. The compiler then demands its line in `append_file()`, in
`merge_file()` and in `recognizes_path()`, which destructures every field, so no rule loses its files.

## The files and their rules

`units` is the directory of the base and `enus` that of the English language. `*` is the
[group of objects](../object/group/README.md).

| File | Fields it fills |
|---|---|
| `units/abilitydata.slk` | `hero_abilities`, `ability_mechanics`, `object_cells` |
| `units/unitbalance.slk` | `unit_balances`, `object_cells` |
| `units/unitabilities.slk` | `unit_skills`, `object_cells` |
| `units/unitui.slk` | `unit_visibilities` |
| `units/unitdata.slk`, `units/unitweapons.slk`, `units/abilitybuffdata.slk` | `object_cells` |
| `units/itemdata.slk` | `item_properties`, `object_cells` |
| `units/upgradedata.slk` | `unit_swaps`, `object_cells` |
| `units/*abilityfunc.txt` | `ability_buttons` |
| `units/*unitfunc.txt` | `unit_productions`, `button_positions` |
| `units/*upgradefunc.txt` | `upgrade_icons`, `button_positions` |
| `units/itemfunc.txt` | `item_icons`, `button_positions` |
| `units/commandfunc.txt` | `command_buttons` |
| `units/abilityskin.txt`, `units/unitskin.txt` | `ability_icons`, `unit_icons` |
| `units/miscgame.txt` | `constants_file` |
| `enus/*abilitystrings.txt` | `ability_texts`, `object_texts`, `localized_hotkeys` |
| `enus/*unitstrings.txt`, `enus/itemstrings.txt` | `unit_texts`, `object_texts`, `localized_hotkeys` |
| `enus/*upgradestrings.txt` | `upgrade_names`, `object_texts`, `localized_hotkeys` |
| `enus/commandstrings.txt` | `command_buttons`, `object_texts`, `localized_hotkeys` |
| every other `enus/*strings.txt` | `localized_hotkeys` |
| `customkeys.txt` | `default_hotkeys`, `system_hotkeys` |

The attributes, the damage, the armor and the cooldown of an attack have no field of their own. The
aggregation reads them from `object_cells` by the name of their column, so a column the game renames
is not found there, and no error says so.
