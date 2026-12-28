# The quantities

A quantity of the game has a fraction, and a record contains it as an integer. So two records compare
and hash exactly, and no float is in a record.

- `Armor`, `GrowthRate`, `Multiplier` and `RegenerationRate` count thousandths. An armor can be
  negative.
- `Chance` is a permille.
- `Cooldown` counts milliseconds.
