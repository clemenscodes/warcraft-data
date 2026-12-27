# The section

`Section` consists of the identity in its header, the last remark before that header and its
assignments. A text may repeat a section, and a section may repeat a key. Nothing is merged here:
the rule that reads the text decides whether the first or the last one wins.

```text
// Peasant
[hpea]
Name=Peasant
Tip=Train Peasant
Ubertip="Basic worker unit. Can harvest gold and lumber."
Buttonpos=0,0
```

The identity is mostly that of an object, with four characters and a case that matters: `AHbz` is an
ability, `hpea` a unit.
