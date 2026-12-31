# The list of notices

Much of what we ship asks that its license or notice goes with it. Settings will show them.
[`settings-notices.toml`](../../settings-notices.toml), at the repository's root, is the list of what belongs on that
page. It holds no license texts: it says where each lies.

The owner, 2026-12-26 (T1595): "Let's start an inventory in the repo of all the notices that will
need to go in settings and that can get updated over time. Not with the actual notices, but the
list to include."

## What goes on it

What ships and is not ours (a dependency, a font, data, a picture, copied code) gets its line in
`settings-notices.toml` in the same change.

- A `[[notice]]` line for each thing that is not a crate or a JavaScript package: fonts, icons, word
  lists, pictures, copied code, tables made from others' data, a fork or a patched project, a
  group of the base system. Its fields are explained at the top of the file.
- A `[[packages]]` line for each lock file. Crates and JavaScript packages are not written by hand: they
  are read from the lock files of what ships.
- Every license or notice file of the repository, also one for something that does not ship
  (`ships = false`).

What does not go on it: tools that only build or test (compilers, bundlers, test data that is not
in the repository).

To list every package of what ships with its license:

```sh
python3 kit/tests/ci/notices.py --list
```

It needs cargo, which fetches the crates the locks name. Run it on a hosted runner or in a build
machine, not on a person's own system.

## The check

`python3 kit/tests/ci/notices.py`, from `kit/`, in the unit job of a kit run; the desktop's portal
job runs it for the desktop's locks. It fails when:

- a license or notice file in the repository is on no line;
- a lock file is not named, or a named one is gone;
- a line names a file that is gone;
- a license is outside the set of `desktop/system/tests/spdx.py` and the line, or a
  `[[package_license]]` entry, names no decision for it;
- the border between the repository's two licenses is crossed (`border.py`, D477): something
  in `kit/` imports, links, embeds or builds from a `GPL-3.0-only` part, or a manifest names another
  license than its folder's. It says which folders of other areas are still `MIT`.

It prints, without failing, each line marked `undecided` (`NOT DECIDED`) and each line whose text
the image does not carry yet (`NOT IN IMAGE`). Another license is the owner's word each time
([D477](../../decisions/D477-gpl3-with-permissive-kit-and-cla.md)): the set is not widened to make the check green.

What it cannot see: a font, picture or piece of code that came with no license file, and what a
crate holds inside under another license than its field says. Those are on the list only because
somebody put them there; look when a fork or a vendored folder moves.

A change under `os/` alone starts neither run. Whoever adds a license file or a lock file there runs
`python3 kit/tests/ci/notices.py --files`: it needs git alone, takes a second, and checks everything
but the packages.

## The texts of what brings none

Many crates ship no license file, the renderer's among them, and some hold another project's code
or keep its text in a folder below. [`os/files/license-texts`](../../os/files/license-texts/index)
is the index of those texts, and `collect`, beside it, puts them among the image's licenses: the
elements that build a program run it. It stops the build for a compiled crate with no license text
and no line of its version, for a line about the renderer at another commit than the one built, and
for a named file that is gone. A text is what the crate or its source says: no copyright line is made up. Its format is at
the top of the index. The check below reads the index too.

The lines for a program that the base system builds apart from the repository's commit are in
`os/files/license-texts/index.d/<element>/index`, in the same form: the element takes that file in
place of the index, so a new line builds that program alone again.

The check also looks into the renderer's crates for a `THIRD_PARTY` file or a head of a source that
says its code is from elsewhere, and fails until a line of the list names the crate (`crates`).

## What Settings has to do with it

The page (T372) shows every `[[notice]]` that ships and every package of the `[[packages]]` lines
that ship, each with its license text. The image carries most texts under `/usr/share/licenses`,
put there by the elements that build each part. Where a line says `image = "not yet"`, it does not
yet (T1730, T1738). Many crates ship no license file at all, the renderer's among them: the image
has only their license field, so their texts have to be brought from elsewhere (T1738).
