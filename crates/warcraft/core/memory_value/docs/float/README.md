# The float

`Float` is a number of four bytes, the least significant first. Two floats are equal where their
bytes are, so a float has no order. It reads as JSON writes it: always with a decimal point or an
exponent, and as `null` where it is not finite.
