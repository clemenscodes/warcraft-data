# The lists of the sections

`SectionLists::from((sectioned_text, key))` yields the list of paths of one key for every section, by
the identity of the section. The last assignment of a section wins, and so does the last section of
an identity. A section with an empty list is left out, and the preamble belongs to the first section.
