# The skills of a unit

`ButtonAbilities` are the abilities of a unit that a player sees as buttons. The tables list more than the
game shows, because every overlay only adds. These rules remove the rest, one after another:

1. The engine adds abilities no table lists.
2. A unit with an ability that turns it into its upgraded form drops the abilities with a requirement.
3. [A transformation](transformation/README.md) drops the abilities of its source.
4. An ability replaces the ability it is based on at the same position.
5. The last variant of an ability remains, except for the icons of passives.
6. The last ability in a slot remains.

A hero has the forms of its abilities for items in addition, and only the last rule applies to them.
