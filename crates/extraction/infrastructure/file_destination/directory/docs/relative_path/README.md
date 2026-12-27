# The relative path

`RelativePath` is a path that stays below its directory by its text alone. A slash and a backslash
both separate its segments, on every system. An empty segment and the segment `.` are left out.

`RelativePathError` states why a path is none:

| Variant | What the path is |
|---|---|
| `Encoding` | a text that is not UTF-8 |
| `AbsolutePath` | a path that starts with a separator |
| `ParentDirectory` | a path with the segment `..` |
| `DrivePrefix` | a path with a segment that starts with the letter of a drive, such as `C:` |
| `FileName` | a path that names no file |
