# The description

`Description` is the long text of an object with its markup. `TextLines::from(&description)` breaks
it at every line and every `|n`, and frees each line of its placeholders, its level markers and its
surplus spaces.
