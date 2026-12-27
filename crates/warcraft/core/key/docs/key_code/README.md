# The key code

`KeyCode::try_from(code)` is the key of a code, `u32::from(key_code)` is its code again, and a key
reads as its label, such as `Esc`. Each kind of key converts into a `KeyCode` through `From`.
