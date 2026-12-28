# The object

`ObjectDocument` is one object of the game, on one line of the document. It converts into an `ObjectRecord` and
back.

| Field | What it contains |
|---|---|
| `identity` | the identity of the object, required |
| `names`, `icons` | the names of the object and the paths of its icons |
| `race` | the race, see [The race](race/README.md) |
| `default_button_position`, `default_research_button_position` | a coordinate, where the definition does not state it |
| `tip_levels`, `ubertip_levels` | the texts of every level |
| `off_tip`, `off_ubertip` | the texts while the object is active |
| `definition` | what the object is, required, see [The definition](definition/README.md) |
