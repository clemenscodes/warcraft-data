# The class of an item

`ItemClass` is the class the game sorts an item into. `ItemClass::try_from(text)` accepts the exact
spelling of the table of the items, and a class reads as that spelling. `ItemClass::from(index)`
makes the class of the index the game stores, and a foreign index makes the default, the purchasable
item.
