# The version

A `Version` parses from a text such as `3.0.1.24371` and reads as that text. Versions compare
segment by segment, from the major version to the build.

A new version of the game changes `SUPPORTED_VERSION` and `SUPPORTED_VERSION_TEXT` together, and a
test proves that they agree.
