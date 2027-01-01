# web-probe: what a web page's process could reach

A trial tool (T1676): step 3 of the sandbox trial in `kit/docs/proposals/web-view-engine.md`. What it does, and what its three words mean, is at the top of `src/main.rs`.

**It belongs to no build and no image.** It is in no workspace, no element names it, and `os/tools` must not find it. Delete this folder when the trial has been read.

## Build

On Linux, from this folder, static, so that it runs in any runtime. With rustup, name the framework's toolchain first; no file here does:

```sh
export RUSTUP_TOOLCHAIN=1.99.1   # the channel in kit/rust-toolchain.toml
rustup target add "$(uname -m)-unknown-linux-musl"
cargo build --release --locked --target "$(uname -m)-unknown-linux-musl"
```

## Start

The copies' part alone, anywhere. Without a session bus its line is UNSEEN:

```sh
web-probe copies
```

The whole trial, as the signed-in person, outside Flatpak. It needs a platform with `/usr/bin/flatpak-spawn`, as the stock one has:

```sh
./pack.sh ./web-probe app x86_64 26.08
flatpak build-export repo app
flatpak install --user ./repo com.rougeos.Test.WebProbe
./web-probe trial com.rougeos.Test.WebProbe
flatpak uninstall --user --delete-data com.rougeos.Test.WebProbe
```

| It ends with | When |
| --- | --- |
| 0 | every line is a PASS |
| 1 | there is a FAIL |
| 2 | the trial could not be made; the reason is the last line |
| 3 | there is an UNSEEN and no FAIL |

It removes what it made. If it is killed itself, `web-probe-*.txt` may stay with the person's files (`~/files` on our system, else the home folder) and in the app's data, and `/tmp/web-probe-*`. No copy stays.
