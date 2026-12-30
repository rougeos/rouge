# The interface toward an installed app, and its number

**Nobody chooses the number: a tool works it out from the code.** (T427)

Installed apps share one framework ([app delivery](../../os/docs/app-delivery.md), D203). An app's
package holds its bundle (React, our renderer for it, the components) and its declaration. The shared
part holds Node, the native module, the launcher, the fonts and the word lists. This page is about
what passes between the two, and what happens when it changes.

## If the check stopped you

`yarn test` or `cargo test -p kit-core` says that the interface changed. Then:

1. **The core's list differs** (`core.json`): run
   `KIT_INTERFACE=write cargo test -p kit-core --test interface`. A hosted job hands the file back
   too, as `core.json` among its files ([remote.md](remote.md)).
2. **The rest differs**, or the version: run `node kit/packages/cli/interface/interface.mjs write`.
3. **A name has no example**: add it to `crates/core/tests/interface/examples.rs`. A variable stands
   in one of the tables of `packages/cli/interface/shared.mjs`.
4. **An app already built would no longer work.** Keep the old form working beside the new one. That
   is the ordinary way. The other two are below, "When something must go".

Commit the lists with the change. In a review, their diff is the change of the interface.

## What the interface is

| Part | What an app relies on | Listed from |
| --- | --- | --- |
| Batches | The kinds of element, the operations, the batch's own fields | `crates/core/src/protocol.rs` |
| Props | Every prop's name, type and words, styles and templates included | serde itself, and examples |
| Events | Each with its fields and their words; the `listen` bits | `protocol.rs` |
| Requests | Each with its fields | `protocol.rs`, `system_menu.rs` |
| Native functions | The members of `NativeHost`, and the forms they name | `packages/react/src/platform.ts` |
| Start line | What is written into an app's exported files: `start` with its flags, `did-not-start` | `START_LINE` |
| Declaration | The fields of `kit` in package.json | `DECLARED_FIELDS` |
| Environment | The variables the bundle reads | `ENVIRONMENT` |
| Left in the process | `__kitHost`, `workerData.shellFeed` and the like | `launch.mjs` |
| Node | Its major version | `tests/ci/setup-fedora.sh` |
| Fonts | Two roles, interface and code. An app names a role; the shared part says which files fill it | `fonts.mjs` |
| Between two copies of an app | The launch folder's form, `launch-1` | `crates/core/src/copies.rs` |

Not in it: what the launcher says to the module (they ship together), the variables of tests and
traces, the inspect interface, development mode, macOS, web content, and Rust apps, which link the
framework.

The lists are `packages/cli/interface/core.json` and `shared.json`.

## What counts as compatible

The promise goes one way: **a bundle already built keeps working on every later framework of its number.**

There are two values, written `1.4`: the **number**, which names the extension's branch, and the **step**.

| Change | Moves |
| --- | --- |
| A new operation, event, request, function, word or optional prop | the step |
| Something taken away or renamed; a type changed; a new field that must be there; a new Node major | the number |
| The same name with another meaning; an event that now waits for an answer older bundles do not give | the number, and no list can see it |

A framework `N.s` serves a bundle `N.b` when `s` is at least `b`.

The step is needed because a newer bundle on an older framework does not only miss the new thing. A
prop's value the module cannot read costs only itself (T975), but an unknown operation or kind of
element makes it refuse the whole batch.

## How it fails by itself

The lists are made from the code, and a list that would be short says so:

- **Props.** A deserializer that is given no input asks each type what it takes
  (`crates/core/tests/interface/shapes.rs`): serde hands it every field's name, every enum's words,
  and whether a field must be there.
- **Types that hide what they take.** One that reads itself by hand, or that serde reads whole first
  (`untagged`, `tag`, `flatten`, `try_from`), is named by the test and must have examples. Each word
  and field in its source must be in one.
- **Texts.** A prop that takes a text is listed with the words read there later, or as any text. A new
  one fails until it is.
- **Operations, requests, events, templates.** Each name in the source must have an example, every
  example must be read, and every key in one must change what is read.
- **Variables.** A `KIT_` variable read in a package that goes into a bundle must stand in a table. One
  that is taken away names what says it now (`REPLACED`).
- **Counts.** A list with fewer names than the one before is not written, unless
  `KIT_INTERFACE=fewer` says that is meant.

Then the lists are compared with those last published, `packages/cli/interface/published/<number>/`.
Something added moves the step, and the tool writes it. Something broken fails and is named. The
examples as published are also read again by today's code.

Until the first publication there is nothing to compare with: the version is `1.0` and a change is
only listed.

### When something must go

- `interface.mjs write --new-number "why"` makes it the next number. The reason goes into
  `version.json`, for whoever reviews it.
- A native function whose text changed may still serve older bundles (an argument at the end, one
  more answer). No tool can tell. `interface.mjs write --judged functions.NAME "why"` says so, and the
  step moves.

### What the lists do not see

- A changed meaning under the same name.
- What a request answers: only that it is known, with its fields.
- How the values of a declaration's field are read: only the field's name.

The older bundle's run is the net for those, for what it does and no more.

## The older bundle

Each published number keeps the bundle of one small app, `packages/cli/interface/app/`, as it was
built when the number was first published. The part `older-bundle` of the behaviour checks
(`packages/cli/test/older_bundle.py`) starts it on today's module and launcher, in a real session. It is
pressed, typed into and scrolled; it opens a menu and a dialog, takes a launch, has its window closed
and opened again, and quits. A bundle of an earlier number must be refused.

- **Only the first bundle of a number is kept**, for all its steps: the oldest asks the most of the
  framework. What a later step added is held by the lists alone.
- **It is only ever added.** `yarn test` compares each file with its sum in `older.json`, and git's history
  with both. The workflow's checkout has no history: there a file changed together with its sum passes,
  and the ordinary checkout of whoever lands it is what stops it.
- Beside it: its declaration, its source, the licenses of what is in it, and the commit and command it
  was built with. It is minified, as every app's is, and at most 480 KB (400 KB on 2026-12-28).
- **The run proves itself.** The same steps run on the app as today's code builds it, and on four copies
  spoiled on purpose, each of which must fail at its own step. So it runs before anything is published.

## The check at start

`kit-react build` writes the bundle's first line, `// kit-interface 1.4`. The launcher reads it before
the app's name is taken, before a window opens, and before any of the app's code runs. If it cannot
serve the bundle it ends with status 1 and one line:

- `… it was built for framework interface 1.4, and this is 1.2: the framework is too old, update it`
- `… it was built for framework interface 1.4, and this is 2.0: the app is too old, install its newer version`
- `… it does not say which framework interface it was built for (this is 1.2): the app is too old, build it again with kit-react build`

Development mode has no bundle and no check.

## Before the download

The line is inside the bundle, so it can only be read once the app is there. A package says the same
in its Flatpak metadata, which comes with the source's index, so the base system's apps service (T807)
can refuse an app before it downloads anything. The group is ours, `[Rouge Framework]`, and Flatpak
gives it no meaning.

| Whose metadata | Key | Written by |
| --- | --- | --- |
| The app's | `needs=1.4` | `kit-react package`, from the first line of the bundle it has just built. Its check refuses a folder where the two differ |
| The framework's extension's | `serves=1.0-1.7`, both ends included | The base system's element, with what `node kit/packages/cli/interface/serves.mjs` prints on the commit the extension is built from |

How the two are compared:

- Number and step are whole numbers: `1.10` is later than `1.9`. Both ends of `serves` have one number.
- Missing, or in another form, is refused, on either side. An app that does not declare the framework's
  extension is not asked.
- The framework that counts is the one that will be there afterwards, of the branch that the app itself
  declares. Another one that is installed too does not help.
- A transaction that changes the framework holds every installed app of that branch to its new `serves`.
- An update that is refused leaves the installed app as it is. The answer says which of the two is too old.

**Until the first publication this protects nothing**: the version is `1.0` whatever changes, so both
sides say `1.0`. The line at start is the net then, and stays it later: a plain `flatpak update` in a
terminal does not ask the service.

Seen by the service's agent in a virtual machine with two small packages (Flatpak 1.18.6, arm64): the
group is there before the first download, and a refused plan downloaded nothing. Not seen yet: a package
that went through the base system's elements.

## An app's update brings the framework's

An app that was updated must never end with "update the framework". The line at start is the last
net, not the ordinary answer.

Read in Flatpak's source by the Flatpak coordinator, not run yet:

- An app's update also updates the extension it declares, in the same transaction and **before** the
  app. That holds for `flatpak update APP`, for a full update and through the library.
- So a cut half way leaves the old app on the old or the new framework. Both work.
- **An extension that fails to update does not stop the app.** No key in the app's metadata changes
  that. The service that runs the transaction must (the base system's apps service, T807): it
  checks that the framework's update is among the operations when an app needs a later step, and
  stops the whole transaction when that one fails.
- The extension is looked for in the app's own source only. Both must come from one source.

## Publishing

`node kit/packages/cli/interface/interface.mjs publish` copies the lists to `published/<number>/` and, for
a new number, builds the bundle kept there. It is a step of publishing the framework, never of a
change, and wants a clean checkout.

A raised number leaves the old branch on people's machines for as long as one app names it, with its
own Node. How long that branch is kept and repaired is open: it is a promise to app developers, so
the owner decides it. Until then the base system builds on at least one old number beside the new
one.

A plain `flatpak update` in a terminal goes on past a failed extension. There the line at start is
what remains.
