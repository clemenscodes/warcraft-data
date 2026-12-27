# The extractor

`Extractor::from((archive, image_decoder, image_encoder, file_destination))` is the application
service that extracts files. It reads each file once, however many targets it has, and creates the
files one after another, so an archive larger than the memory is no obstacle.

An image that cannot be decoded does not end an extraction: the report names it. Every other error
ends it at once.
