# An app's own compiled program

An app may carry one compiled program, its helper, for work that JavaScript does badly (T2067). The first is
the catalog reader of Software (T1003, T2070). One is the limit. An app that seems to need a second says so
in a task of area `kit`.

A helper is **not a barrier**. It runs in the app's sandbox and may do all that the app may. What must be read
behind a barrier goes the way pictures go ([its page](../../os/docs/picture-helper.md)).

## Declaring it

In the app's `package.json`:

```json
"kit": { "helper": { "name": "catalog-reader", "purpose": "Reads the catalog of apps" } }
```

- `name`: small letters, digits and single hyphens, at most 32.
- `purpose`: one line for whoever reviews the app. Nobody else is shown it.
- Its source is the folder of that name in the app's folder: a Cargo workspace of its own, with its own
  `Cargo.lock`, and not a member of kit's.

## Finding it

`appHelper()` of `@rouge-kit/system` gives its path, or `undefined`. **The app must work without it.**

| Start | The path |
| --- | --- |
| An installed app | `/app/lib/app/bin/<name>`, read-only, never on PATH |
| `kit-react start` or `dev` in a checkout, on Linux and macOS | `<app>/<name>/target/release/<name>`, if it was built before the start |
| The canvas | none: a fake stands in for the controller that uses it |

The launcher finds it at each start and passes it in `KIT_APP_HELPER`. It sets or clears that variable itself,
so a value from outside is never used. An app of the image cannot carry a helper yet: `service-files` refuses it.

## Starting it

This is a rule and not a call, since there is one user. A second helper of this kind is the reason to make it one.

```ts
const child = spawn(path, [String(process.pid)], {
  cwd: "/", env: {}, stdio: ["ignore", "pipe", "ignore", file.fd],
  timeout: 10_000, killSignal: "SIGKILL", signal,
});
```

- **No shell and an empty environment.** The helper gets no path: the open file is its descriptor 3.
- **A cancel (`signal`) and the time limit both kill it.** Ending a worker with `terminate()` kills nothing by
  itself. On Linux the parent signal below does it, since it follows the thread that started the helper.
- **The app caps what it reads back**, and believes none of it before it is checked.
- **Start it from a thread that outlives the work**: the app's own, or a worker that stays. That thread waits for
  the child's end and collects it. An end that nobody waits for leaves an entry in the process table until the
  app quits, and a worker that goes before its child cannot say how it ended.

The helper does this first, before it reads a byte:

| | Linux | macOS |
| --- | --- | --- |
| A limit of processor time, `RLIMIT_CPU` | yes | yes |
| A limit of memory, `RLIMIT_AS` | yes | no: the system refuses it |
| `PR_SET_PDEATHSIG` with `SIGKILL`: it ends with the app | yes | no such call: the processor limit ends it |
| Then compare `getppid()` with the first argument, and end if they differ: the app may have gone before the line above | yes | yes |

It ends if one of them fails. It writes with `writeln!` and handles the error, never with `println!` or
`eprintln!`: these panic when the app has closed the pipe, and with `panic = "abort"` that is a core (T1988).
Its release profile is that of `desktop/system`.

A helper left running matters more in a sandbox: Flatpak keeps the old sandbox as long as anything in it runs.

## Packaging it

```sh
yarn kit-react package --framework framework.json --arch x86_64 --out DIR --helper FILE --helper-licenses DIR
```

The command compiles nothing. The base system's element builds the program for each architecture, offline from
its lock file, and gathers the license texts of what it is built from. The command copies both as they are:
the program to `lib/app/bin/<name>`, mode 755, the licenses to `share/licenses/<app id>/<name>/`.

It refuses:

- a helper that the app does not declare, or a declared one that is not given;
- anything that is not a program for `--arch`: a script, a library, a program for the other architecture, or one
  with another loader than the platform's;
- a helper with no licenses, and one named like a package in the app's bundle;
- any other file, as before.

Whether the platform has every library the program needs is checked by the base system, in the app's element.
