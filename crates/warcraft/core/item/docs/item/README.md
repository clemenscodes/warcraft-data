# The definition of an item

`ItemDefinition::from((class, abilities, cooldown_group))` defines an item. `class` returns its
class, `abilities` the identities of the abilities it gives its owner, and `maybe_cooldown_group`
the ability whose cooldown it shares, where it has one.
