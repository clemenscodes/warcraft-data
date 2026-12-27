# The value

`Value` is the text after the equals sign without the blanks around it. The files write their values
in different forms, and each form has a method:

- `text()` is the value as it is.
- `strip_remark()` ends at `//`. Only some files have remarks after a value; in the others `//`
  belongs to it.
- `strip_quotes()` removes one pair of quotes around the value, and nothing where one of them is
  missing.
- `parse_first_text()` is the text between the first pair of quotes with its blanks. A value that
  starts without a quote ends at its first separator.
- `parse_first_path()` is the first segment with a text, with slashes alone.
- `parse_list()` is every text of the value.
