# Bit Torrent Client

A Rust BitTorrent client prototype with bencode support, torrent metainfo helpers, and an HTTP tracker announce flow. The current command-line program reads a `.torrent` file and announces to its tracker; peer transfer is not yet implemented.

## Requirements

- Rust and Cargo

## Run

```sh
cargo run -- path/to/file.torrent
```

The program prints the tracker request URL and response. The positional argument is the path to a torrent file. The `--output` option is defined in the CLI arguments but is not currently used.

## Current behavior

When run, the CLI:

1. Checks that the supplied path is a regular file and reads its bytes.
2. Decodes the top-level bencoded dictionary and reads the `announce` URL.
3. Locates the raw encoded `info` value and calculates its SHA-1 info hash.
4. Builds an HTTP announce URL with the info hash, a generated peer ID, port `6881`, transfer counters, remaining bytes, and compact mode.
5. Sends the request with `reqwest` and prints the response body.

The parser currently does not decode the torrent's actual `info` fields. Its `name`, `length`, `piece_length`, and `pieces` values are placeholders derived from the input path and torrent file size. As a result, the `left` value sent to the tracker is not the payload size from the torrent metadata.

## Bencode and metainfo

The `Bencode` model represents integers, byte strings, lists, and dictionaries. The decoder recursively reads those types and returns the number of bytes consumed; the encoder writes them back, using `BTreeMap` ordering for dictionary keys.

`FileGenerator` contains helpers to read a file in 256 KiB chunks, compute a SHA-1 hash for each chunk, build the `info` dictionary, and encode a metainfo dictionary. Its current `generate_torrent_file` helper writes to `test.torrent` and uses a fixed announce URL (`udp://tracker.opentrackr.org:1337/announce`).

## Network modules

The tracker code currently sends HTTP announces. UDP announce support is a TODO. A TCP listener module is also present: it listens on `127.0.0.1:8080`, limits concurrent connections to two, and echoes received bytes. It is not started by the CLI. A connector source file exists but is not exported from the network module.

## Code layout

- `src/bencode/` — bencode decoding and encoding
- `src/metainfo/` — torrent parsing, tracker announces, and torrent file generation
- `src/network/` — TCP listener; connector source is not currently exported
- `src/models/` — torrent, bencode, and tracker data types
- `src/errors/` — decoding and network errors

<!-- ## First draft -->
<!-- ![First draft project diagram](first_draft.svg) -->

## Development checks

Run these commands from the repository root:

```sh
# Lint GitHub Actions workflows
go run github.com/rhysd/actionlint/cmd/actionlint@v1.7.12

# Check Rust formatting
cargo fmt --all -- --check

# Run Clippy
cargo clippy --all-targets -- -D warnings

# Run tests
cargo test --all-targets
```

GitHub Actions runs the same checks on pushes and pull requests. Dependabot checks Cargo dependencies and GitHub Actions weekly and opens update pull requests when needed.

## Notion docs

- [Project documentation](https://app.notion.com/p/p2p-file-sharing-4372d204584780a09454f8420fb7f482)
