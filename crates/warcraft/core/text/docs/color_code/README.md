# The color code

A color of the game starts with `|c` and eight hexadecimal digits and ends with `|r`, each in either
case. `ColorlessText::from(text)` removes both. A `|` before any other character stays as it is, so
the line marker `|n` survives.
