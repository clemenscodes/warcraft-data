# The depth of the alpha

`AlphaDepth` is `Opacity` for a picture without an alpha, or one, four or eight bits for a pixel. It
counts the bytes the alphas of a picture fill, and unpacks a byte into its alphas from the lowest bit
on, each scaled to a byte.
