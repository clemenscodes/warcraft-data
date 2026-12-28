# The modifier

`HotkeyModifier` is the key that is pressed together with a hotkey. `HotkeyModifier::try_from(text)`
accepts the text of the file of the custom keys in any case, and `maybe_file_text` returns that
text. A modifier reads as the start of a hotkey, such as `Ctrl +`.
