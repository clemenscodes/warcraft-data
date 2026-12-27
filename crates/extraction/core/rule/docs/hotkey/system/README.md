# The system hotkeys

`SystemHotkeys` are the sections of `customkeys.txt` with a class, such as `MenuCommand`, and a key code.
The comment above a section belongs to it. A modifier the game does not know is the absence of one.

```text
// End Game menu
[MEnd]
Hotkey=81
MenuCommand=1
Modifier=Alt
```

- The `Hotkey` is the decimal code of a virtual key of Windows, here 81 for Q. The sections of objects and
  commands in the same file state a letter instead.
- A key with the name of a class decides the class, and never the identity of the section: `MenuCommand`,
  `CtrlGroupCommand`, `GameCommand`, `CameraCommand`, `ObserverCommand` or `ReplayCommand`.
