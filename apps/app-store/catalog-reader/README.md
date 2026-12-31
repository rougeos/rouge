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

The test generates gzip files under `target/` (or `CARGO_TARGET_DIR` when set),
opens each for reading and runs the release binary there. The launcher passes its decimal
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

Each bundle also carries `artwork` when its desktop component declares eligible
icons. The reader keeps direct `<icon type="cached">` children that are square,
64 or 128 pixels wide and have scale one or no scale. A name must match
`^[A-Za-z0-9_-][A-Za-z0-9._-]{0,250}\.png$`. The reader passes the names to
Software without opening any files. For example, a listing can include

```json
{"artwork":[{"type":"cached","width":64,"height":64,"name":"maps.png"}]}
```

All eligible declarations stay in order, including duplicates and conflicting
claims. Software resolves them across the catalog before requesting pictures.

## FlatPort details

For a desktop component with one Flatpak bundle, the reader takes the seven
[`FlatPort::` keys](../../../specs/17-first-party-apps.md) from direct
`<value key="…">` children of its `<custom>` section. A listing can include

```json
{"flatport":{"tier":"silver","wayland":"native","sandbox":"disclosed","disclosures":"secret-service-keyring,proprietary-extra-data","testedVersion":"3.84.1","testedArch":"x86_64","testedDate":"2026-12-26"}}
```

The first three fields are required. The disclosure list is optional. The
three test fields must appear together or all be absent. They describe a
past hardware test, so even an arm64 listing can report `x86_64`.
Software checks the source, catalog, bundle, codes and date before using them.

Each value allows 256 UTF-8 bytes after decoding, or 1024 for disclosures.
Repeated sections or recognized keys, translated values, nested markup in
a value, empty values, surrounding whitespace, control characters and
oversized values suppress the entire `flatport` object. The ordinary listings
remain available within the reader's normal XML and stream limits.

## Limits and stopping

- The reader requires a regular file, up to 16 MiB compressed and 96 MiB
  expanded. It reads through the gzip trailer. Each XML event must fit below
  64 KiB, a field within 16 KiB and the document within 40 levels, 64 attributes
  per element, 8 million events and 20,000 components.
- It permits 16 Flatpak bundles and 16 eligible icons per desktop component
  and 30,000 records total. A seventeenth eligible icon fails the import so a
  competing claim can never be lost to truncation.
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
