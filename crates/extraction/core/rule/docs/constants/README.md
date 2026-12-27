# The constants

`ConstantsFile` reads `miscgame.txt` into the `GameplayConstants`. A constant the file does not state, or
states with a text that is no number, has its standard value.

`has_constants()` states whether a file has stated a constant with a number. The standard values alone do not
count, so a file that is empty or absent is distinct from one that states the standard. A later file replaces
an earlier one, unless it has no constants itself.
