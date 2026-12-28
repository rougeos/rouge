# Software catalog reader trial

T2070 exercises the native program and the T2067 launch rules in a checkout.
It needs neither a display nor an installed catalog. It does not update
Software's index, choose translations, load artwork or start an installed app.
Kit supplies discovery and packaging separately. T2068 and T2069 cover the
installed binary and the two target architectures.

## Run offline

Use Rust with the locked crates cached and Node 24 or later. From the checkout root run

```sh
cd apps/app-store/catalog-reader
cargo build --release --locked --offline
node --test test/reader.test.mjs
```

The test generates gzip files under `target/`, opens each for reading and runs
`target/release/catalog-reader` directly. The launcher passes its decimal
`process.pid` as the only argument, maps the open file at offset zero to
descriptor 3 and reads stdout. It ignores stdin and stderr, sets the working
directory to `/` and uses an empty environment and no shell.

The sample in [the test](test/reader.test.mjs) has one desktop component with
two Flatpak bundles and one generic component. Its expected UTF-8 JSON lines are

```jsonl
{"bundle":"app/org.example.Maps/x86_64/stable","name":"Maps & Hikes","summary":"Plan a trip"}
{"bundle":"app/org.example.Maps/x86_64/beta","name":"Maps & Hikes","summary":"Plan a trip"}
{"components":2,"records":2}
```

Only explicit desktop types contribute listings. This subset takes an
untranslated name and summary when present. The architecture is test data.
Listings are provisional until the last line ends with a newline, its record
count agrees, the pipe closes and the child exits with status zero. Discard all
output on any error, interruption or limit. The trial checks structure and
selected fields, without full XML or AppStream validation.

## Limits and stopping

- The reader requires a regular file, up to 16 MiB compressed and 96 MiB
  expanded. It reads through the gzip trailer. Each XML event must fit below
  64 KiB, a field within 16 KiB and the document within 40 levels, 64 attributes
  per element, 8 million events and 20,000 components.
- It permits 16 Flatpak bundles per component and 30,000 records total.
  Both ends cap the stream at 24 MiB including the final line.
- Before reading, Linux sets a parent death signal of `SIGKILL`, immediately
  checks the parent PID and requires a 64 MiB address-space limit. macOS has
  no parent death signal and rejects that address-space limit with `EINVAL`.
  Both check the PID and require a five-second CPU limit. The helper shares
  the caller's permissions.
- To exercise cancellation and elapsed time alone, run
  `node --test --test-name-pattern=cancel test/reader.test.mjs`. The test
  aborts on the first chunk, then stops draining the pipe so the 500 ms
  timeout fires. Both must end with `SIGKILL` and no accepted listings.

## Crate licenses

The release build uses the following 13 crates. The OS element collects their
license texts alongside the binary. Check the list with
`cargo tree --locked --offline -e normal,build --prefix none --format '{p}|{l}'`.

| Crates | Declared license |
| --- | --- |
| cfg-if, crc32fast, flate2, itoa, libc, serde_core, serde_json | MIT OR Apache-2.0 |
| quick-xml, simd-adler32, zmij | MIT |
| adler2 | 0BSD OR MIT OR Apache-2.0 |
| memchr | Unlicense OR MIT |
| miniz_oxide | MIT OR Zlib OR Apache-2.0 |

The lock also includes proc-macro2, quote, serde, serde_derive and syn
(MIT OR Apache-2.0) and unicode-ident ((MIT OR Apache-2.0) AND Unicode-3.0).
Cargo did not build these six in the trial.
