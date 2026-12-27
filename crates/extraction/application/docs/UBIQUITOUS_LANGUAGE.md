# The ubiquitous language

| Word | What it means |
|---|---|
| Aggregator | The service that extracts the catalog of an archive. |
| Aggregator Composition | The adapters of the ports an aggregator drives. |
| Aggregator Error | The error that ends the extraction of a catalog. |
| Append Image | Add an undecoded image to a report. |
| Append Path | Add the destination of an extracted file to a report. |
| Archive | The driven port of the files of the game: it lists their paths and reads one of them. |
| Archive Error | The error of the adapter of the archive. |
| Archive File | The error of a file the archive does not yield. |
| Archive Index | The application service that lists the paths of an archive, and the error of an archive that lists none. |
| Archive Path | The path of a file in the archive, with slashes alone. |
| Archive Paths | The paths of the files of an archive, in its order. |
| Archive Type | The type of the adapter that fills the port of the archive. |
| Blizzard Picture Extension | The extension of the files in the format BLP. |
| Catalog Destination | The driven port that receives the extracted game data. |
| Catalog Destination Error | The error of the adapter of the destination of the catalog. |
| Catalog Extraction | The command that extracts the catalog. |
| Composition | The list of the adapters a program composes for the extractor. |
| Content | The content of a file, and the module of it. |
| Decode Error | The error of a file that is no image. |
| Decoder | The module of the image decoder. |
| Destination Path | The path a file has at its destination. |
| Destination Paths | The paths of the files an extraction created, in their order. |
| Encoder | The module of the image encoder. |
| Extension | The extension of a path, without the dot. |
| Extraction | The way of files from the archive to their destination. |
| Extraction Application | The crate extraction_application, the use cases of the extraction. |
| Extraction Error | The error that ends an extraction, with the path it concerns. |
| Extraction Outcome | The report of an extraction or its error. |
| Extraction Report | What an extraction created and which images it left out. |
| Extractor | The application service that extracts files and images from an archive. |
| Extractor Composition | The adapters of the four ports an extractor drives. |
| File Content | The bytes of a file. |
| File Destination | The driven port that creates the extracted files. |
| File Destination Error | The error of the adapter of the destination of the files. |
| File Extension | The extension of the files an encoder yields, without the dot. |
| File Extraction | The command that extracts one file of the archive to its targets. |
| File Name | The last segment of a path. |
| Foreign Format | Every format of an image that a library decodes. |
| Format | The module of the format of an image. |
| Has Image | Whether a path names an image. |
| Has Target | Whether a pattern selects a file. |
| Image Content | The bytes of an encoded image. |
| Image Decoder | The driven port that decodes the images of a foreign format. |
| Image Decoder Error | The error of the adapter of the image decoder. |
| Image Encoder | The driven port that encodes an image for its destination. |
| Image Encoder Error | The error of the adapter of the image encoder. |
| Image Extension | The extension of a file that contains an image. |
| Image Format | Whether an image is a picture of Blizzard or has a foreign format, as the extension of its path states. |
| Image Pattern | The part of a path every image of a selection contains. |
| Index | The module of the archive index. |
| Path | The path of a file, and the module of it. |
| Path Pattern | A text that a path contains, in any case; the empty one selects every path. |
| Path Query | The query for the paths of an archive that contain a pattern. |
| Path Text | The text of a path. |
| Paths | The module of the paths of an archive. |
| Pattern | The module of the pattern of a path. |
| Replace Extension | Yield the path with another extension. |
| Report | The report of an extraction, and the module of it. |
| Representation | Whether a target receives the content of a file as it is or as an encoded image. |
| Select Target | Yield the targets of a path. |
| Selection | The rule that states the targets of each path of an archive. A path without a target is not extracted. |
| Selection Extraction | The command that extracts every file of an archive that a selection has targets for. |
| Selection Type | The type of the selection of a command. |
| Target | The destination of a file together with its representation there. |
| Target Count | How many targets a path has. |
| Targets | The targets of one path. |
| Try Append File | Read a file of the archive and add what it states to the game data. |
| Try Decode Image | Decode an image from the content of a file, or fail where it is no image of the format. |
| Try Encode Image | Encode an image as the content of a file. |
| Try Extract File | Read a file of the archive and create it at each of its targets. |
| Try Extract Image | Decode an image, encode it and create it at its target, or report it where it cannot be decoded. |
| Try List Path | List the paths of every file of an archive. |
| Try Read File | Read the content of a file of an archive. |
| Try Write Catalog | Write the record of the game data to its destination, or fail and leave the earlier one. |
| Try Write File | Create a file at its destination, with every directory it needs. |
| Undecoded Image | A file a selection wants as an image, although it is none that can be decoded, together with the error. |
| Undecoded Images | The undecoded images of an extraction, in their order. |
