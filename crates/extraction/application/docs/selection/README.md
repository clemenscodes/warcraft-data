# The selection

`Selection` is the rule that states the targets of each path of an archive. A path without a target
is not extracted, and a path may have several. A program with rules of its own implements this
trait; a program with several rules returns the targets of all of them.
