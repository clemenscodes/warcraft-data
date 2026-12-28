# The index of a list

`ElementIndex` looks an element up by its text. It sorts the positions of the elements by their
texts and searches them by halves, so a lookup neither allocates nor scans. The case of ASCII
letters does not matter. Where two elements share a text, the last one wins.
