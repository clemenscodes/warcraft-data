# The block

`MemoryBlock<SIZE>` is made from an array of bytes or from a text, which it cuts to its size and
fills with zeros. It reads as its text up to the first zero, and a byte outside UTF-8 reads as the
replacement character, so broken memory is visible.
