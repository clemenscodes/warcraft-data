# The mechanic of an ability

`AbilityMechanic` is what a row of `abilitydata.slk` states about the way an ability works. The code
names the mechanic, whatever the identity of the ability is.

- The columns `UnitID1`, `DataA1` and `DataB1` have several meanings. A cell counts as a unit only if it has
  four letters or digits.
- The chance to evade an attack is in `DataA` for the code `AEev` and in `DataD` for `ANdb`. The columns
  past the last level contain filler and are ignored.
- The units an ability summons are tiers if there are two or more of them.
- A talent is the ability of a hero whose comment contains `talent` or a tier such as `T1`.
