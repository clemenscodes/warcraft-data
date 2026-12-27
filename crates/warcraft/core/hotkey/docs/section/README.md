# The hotkeys of a section

`SectionHotkeys` contains the hotkeys a file of the game gives one section, as the file spells them:
the hotkeys the game ships, or the ones of a language. `section` returns the exact name of the
section. `maybe_hotkey`, `maybe_off_hotkey` and `maybe_research_hotkey` return the hotkey of the
button, of its off state and of the button that learns it. An empty text is a button the game leaves
without a hotkey, and `None` a hotkey the section does not mention.
