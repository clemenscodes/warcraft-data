# The image

`Image` contains four bytes for every pixel, its red, its green, its blue and its alpha, row by row
from the top left. `Image::try_from((size, color_space, pixel_bytes))` is an error where the bytes
are too few or too many for the size.
