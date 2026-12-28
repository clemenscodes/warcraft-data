# The document

`CatalogDocument` is the complete game data in JSON. `CatalogDocument::try_from(text)` parses a
text, a document converts into a `CatalogRecord` of `warcraft_application` and back, and `try_serialize_document(writer)`
writes the document. The same document always yields the same bytes.

Every part is required:

| Part | What it contains |
|---|---|
| `objects` | every [object](object/README.md) |
| `default_hotkeys`, `localized_hotkeys` | the [hotkeys of a section](hotkey/section/README.md) |
| `system_hotkeys` | every [system hotkey](hotkey/system/README.md) |
| `talent_variants` | every [talent variant](talent_variant/README.md) |
| `unit_tiers` | for each building, the [identities](identity/README.md) of its tiers in their order |
| `unit_swaps` | every [unit swap](unit_swap/README.md) |
| `gameplay_constants` | the [gameplay constants](gameplay_constants/README.md) |

The rules of the document:

- Every element of a part is on a line of its own.
- A field with its default value is left out, and a field that is missing has its default value.
- An unknown field is an error.
- An identity is its text and contains no escape sequence.
- A coordinate is a text such as `"0,2"`, the column before the row.
- The variant of an enum is its name in lower snake case.
- A fraction is an integer in thousandths, and a cooldown is in milliseconds.
