# The falloff of an armor

`ArmorFalloff` is what a negative armor leaves of the protection of a unit: 0.94 to the power of the
points below zero. The core builds without the standard library, which alone provides the power of a
float, so the type sums the exponential series itself and rounds the exact power to the nearest
float.
