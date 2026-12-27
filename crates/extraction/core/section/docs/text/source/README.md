# The source

`SourceText` is the text of a file. `SourceText::try_from(bytes)` is an error where the bytes are no
UTF-8. `strip_byte_order_mark()` removes the mark some files start with. Where it stays, it hides a
header in the first line, so a rule removes it exactly for the files that have it.

A line may end with a carriage return and a line feed, as in the files of the game, or with a line feed
alone.
