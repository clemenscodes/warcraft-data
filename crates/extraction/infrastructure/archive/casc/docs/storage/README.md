# The storage of the tests

`tests/assets/fixtures/storage` is a small storage without any content of the game. It has every part
CascLib needs to open one:

- `.build.info` names the configuration of the build and of the servers.
- `Data/config` contains both configurations, each under the MD5 hash of its text.
- `Data/data/data.000` contains the encoded files, and `Data/data/0000000001.idx` states the offset
  of each.
- Among the encoded files are the tables of the storage: `ENCODING` with the keys of every file,
  `DOWNLOAD` with the size of the absent one, `INSTALL`, and `ROOT` with the path of every file.

Beside two readable files it lists `sound/absent.flac`, which no index contains, and
`textures/damaged.dds`, whose bytes have no header.

Every hash and every offset depends on the bytes it covers, so a file of the storage is never edited
alone.
