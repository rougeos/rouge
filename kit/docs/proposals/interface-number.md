# The interface toward an installed app, and its number

**Nobody chooses the number: a tool works it out from the code.**

A proposal (T427), agreed by the framework's coordinator; what is built is said where it is described.
Installed apps share one framework
([app delivery](../../../os/docs/app-delivery.md), D203), and the extension's branch is to be named by
the number described here.

## What the interface is

An app's package holds its bundle (React, our renderer for it, the components) and its declaration.
The shared part holds Node, the native module, the launcher, the fonts and the word lists.
What passes between them:

| Part | What an app relies on | Where it is today |
| --- | --- | --- |
| Batches | 13 kinds of element, 19 operations, the batch's own fields | `crates/core/src/protocol.rs` |
| Props | Every prop's name, type and words, styles and templates included | `props.rs`, `style.rs`, `template.rs` |
| Events | 39, each with its fields; the `listen` bits | `protocol.rs` |
| Requests | 18, each with its answer | `protocol.rs` |
| Native functions | The 31 members of `NativeHost`, 25 of them optional | `packages/react/src/platform.ts` |
| Start line | `start`, `--app`, `--bundle`, `--files`, `--open`, `--windowless`, `--from-bus`; `did-not-start ID`. They are written into an app's exported files | `service-files.mjs`, `package.mjs` |
| Declaration | The fields of `kit` in package.json | `DECLARED_FIELDS` |
| Environment the bundle reads | `KIT_ADDON`, `KIT_APP_ID`, `KIT_LAUNCHED_AT`, `KIT_RUNS_WITHOUT_WINDOW`, `KIT_SIZE_ASKED`, `KIT_WINDOWLESS`, `KIT_LANG` | `launch.mjs` sets all but the last |
| Handed in the process | `workerData.shellFeed`, `__kitHost`, `__kitShellFeed`, `__kitShellDisplay` | `launch.mjs` |
| Node | Its major version | the shared part |
| Fonts | Two roles, interface and code. An app names a role; the shared part says which files fill it (`KIT_FONT_INTERFACE`, `KIT_FONT_CODE`) | `fonts.mjs`, the start script |
| Between two copies of an app | The launch folder's form, `launch-1` | [second-start.md](second-start.md) |

Not in it: what the launcher says to the module (they ship together), the variables of tests and
traces, the inspect interface, development mode, macOS, and Rust apps, which link the framework.

## What counts as compatible

The promise goes one way: **a bundle already built keeps working on every later framework of its number.**

There are two values, written `1.4`: the **number**, which names the branch, and the **step**.

| Change | Moves |
| --- | --- |
| A new operation, event, request, function, word or optional prop | the step |
| Something taken away or renamed; a type changed; a word no longer taken; a new field that must be there; a new Node major | the number |
| The same name with another meaning; an event that now waits for an answer older bundles do not give | the number, and no list can see it |

A framework `N.s` serves a bundle `N.b` when `s` is at least `b`.

The step is needed because a newer bundle on an older framework does not only miss the new thing.
One prop value the module cannot decode makes it drop **all** the props of that element
(`Tree::decode`), so the element draws as an empty one.

## What makes it fail by itself

Nobody chooses the number. A tool works it out from two files:

- `kit/interface/current.json`, the interface as the code has it;
- `kit/interface/published/<number>.json`, the same file as it was when last published. Only publishing writes it.

The check, on every run of the `kit` workflow:

1. It makes the list again from the code. If `current.json` differs, it fails and names the command that writes it.
2. It compares the list with the published one. Something added moves the step, and the tool does that.
   Something taken away or changed **fails**, naming it. The two ways on are to keep the old form
   working, or `--new-number "why"`, which puts the reason in the file for the reviewer.

The list comes from the code, not from a second description of it:

- **Operations, events, requests.** One example of each, in a Rust test whose `match` has no
  wildcard: a new one does not compile until it has its example. The published examples must also
  still decode to the same values.
- **Props.** A small recording deserializer in a test. The derived code hands it each struct's field
  names and each enum's words. The 14 hand-written decoders get examples instead.
- **Functions.** The members of `NativeHost` as text, and each one the module really exports.
- **Start line, declaration, environment, fonts.** From the tables the code itself reads. The flags
  without a value and the variables have no such table yet: they get one. A `KIT_` variable read in
  a package and in no table fails.

Before the first publication there is no published file: the number is 1, and nothing is refused.
That matters. In the last seven days 109 landings touched six of these files, and 10 of them took
at least one name away. (A count of names in the text; some only moved to another file.)

## The check at start

- `kit-react build` writes the bundle's first line, `// kit-interface 1.4`.
- The launcher reads that line where it already opens the bundle: before the app's name is taken,
  before a window, before any of the app's code.
- If it cannot serve the bundle it ends with status 1 and one line, one of:
  - `this app needs a newer framework (it was built for 1.4, this is 1.2): update the framework`
  - `this app was built for framework interface 1, this is 2: install the app's newer version`
- A bundle without the line is refused, once the first number is published.

## An older bundle in the workflow

The second net, for what the list cannot see. A part of the conformance checks starts a bundle built
at an earlier tagged commit on today's module and launcher. It presses, types, scrolls a long
list, opens a menu, opens and closes a window, takes a launch, and quits.

The tag is `kit-interface-1.4`, made when that step is published. Until then it is one commit the
coordinator tags, and moves when it breaks. The bundle is built in the run from the tag's sources.
It covers what it does and no more: a changed meaning it does not touch goes unseen.

## What it costs

- A raised number leaves the old branch on people's machines for as long as one app names it, with
  its own Node. Somebody must then still give that branch its security fixes, or say that it ends.
- So the ordinary way is to keep the old form working. One framework that serves two numbers is
  possible later; nothing here prevents it, and it is not proposed now.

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

## Open

1. **For the base system:** how long an old number is kept and repaired.
2. A plain `flatpak update` in a terminal goes on past a failed extension. There the line at start is
   what remains.

A prop that cannot be decoded is to cost only itself, not the element's others. That is a task of
its own, after this one.
