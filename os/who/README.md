# rouge-who

Which of a person's own apps holds a folder or a disk, so that the desktop can say "Photos is using it" (D88). A library with no right of its own: the desktop's helper calls it, as the person. No service, unit, socket or permission.

**An app is never told who holds what** (D173). Only the desktop's own programs call it, and nothing of its answer goes to an app.

## The call

```rust
let answer = rouge_who::look(&rouge_who::Target::Folders(&folders), Duration::from_secs(1));
```

It blocks: call it on a thread of its own. `folders` are absolute paths as the disk service gives them; they are compared as text.

- `answer.holders`: who was seen. An app (its id, and its dev environment if linked), a program by the name it gives itself, or not known. Each with whether it writes and the units in which it was seen. One app comes once.
- **An empty list means "nothing of yours was seen", never "free".** Another person's processes and the system's are not the library's to see; for another person the disk service says `held_by`.
- `answer.not_whole`: there may be more (time, too many processes or descriptors, the document portal silent, or something that could not be read).

`rouge_who::app_of(unit)` is the one rule from a unit's name to an app. It reads nothing.

## How it looks

Every `/proc/PID` that the person can read, once: descriptors, working folder, root, mappings, and a mount of its own of the disk. A file that an app has through the document portal counts for the app; the portal and `rouge-portal`, which hold for others, are left out.

**Nothing is asked of the disk's file system,** so that a disk that does not answer cannot hang the look: the mount of each descriptor is in `fdinfo`, the devices are in the mount lists, and paths are the text of links.

The answer is a picture of one moment. A program that opens a file after its turn is not in it: the eject that follows decides.

## Taking it in

What the desktop's side does where `kit-system` starts to use the crate:

1. `desktop/system/helper/Cargo.toml` gets `rouge-who = { path = "../../../os/who" }`, and `desktop/system/Cargo.lock` the entry that follows from it (no crate is new to it). `units::app_of` and `entry::is_id` give way to `rouge_who::app_of` and `rouge_who::is_id`, the same rule with the same table.
2. `os/who/` counts as a source of `kit-system` in the workflow `kit` and in `kit/tests/ci/built.sh`, so that a change to it is checked.
3. The licence step of `os/elements/kit/system.bst` names `rouge-who` among our own crates (the commit that is on the branch `base/who-library-image`), **in the same change that moves the element's pinned commit** (with `kit/node-host.bst`'s) to one where `kit-system` uses the crate. Apart from each other, the element's build fails.

## Not yet

- A single file, and apps that were given a file and have nothing open: the form has room for both.
- A dev environment that holds something itself shows as a program, or not at all: nothing says which process is whose (T2353).

## Tests

`os/who/test` runs all of them, on a Linux machine with the person's service manager, `bwrap`, `/dev/fuse` and the document portal. The workflow `who` runs those that need none of the last two services: each kind of program, and the disks.
