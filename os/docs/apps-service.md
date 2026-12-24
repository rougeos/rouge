# The apps service

`rouge-apps` tells the App Store what is installed, what an app of a source is, and fetches a source's catalogue (task T807). Later it also installs, updates and removes apps.

**Being built.** The image has the first half, the calls below. They are settled and can be coded against.

The names and types are in the interface file, [`os/services/apps/com.rougeos.Apps.varlink`](../services/apps/com.rougeos.Apps.varlink), and the service's tests hold its code to it. This page explains them.

This first half changes nothing for an app. Its four calls:

| Call | What it answers | Uses the network |
| --- | --- | --- |
| `List()` | the apps installed, and the sources | no |
| `Look(id, source)` | one app of a source, as it would be installed now | yes |
| `Access(id)` | what an installed app gets here now, and what it asks for and is refused | no |
| `Refresh(source)` | fetches the source's catalogue, and says how far it is | yes |

## Talking to it

It runs for each person, and starts at the first call. The socket is `$XDG_RUNTIME_DIR/rouge-apps/apps`.

The messages are Varlink's, as for every service of ours: one JSON object and a zero byte, each way. One call per connection.

```
→ {"method": "com.rougeos.Apps.Look", "parameters": {"id": "org.gnome.Maps", "source": "flathub"}}
← {"parameters": { … }}
← {"error": "com.rougeos.Apps.UnknownApp", "parameters": {}}
```

From a terminal of a development image:

```
varlinkctl call "unix:$XDG_RUNTIME_DIR/rouge-apps/apps" com.rougeos.Apps.List '{}'
```

The service's first name was `io.rouge.Apps`. For now it answers that name too, with the errors under it, until every program in the image asks by the new one (T534). New code uses `com.rougeos.Apps`.

**Who may call:** programs of the person that run outside a sandbox. A sandboxed app does not see the socket, and is refused if it reaches it. The App Store as a sandboxed app gets its own line later (T516).

**Limits**

- A call is at most 4,096 bytes, without its zero byte. It must arrive whole within 10 seconds. Otherwise the connection is closed, or reset, without an answer.
- Eight connections may be open at once. One more is closed without an answer.
- An answer is at most 1 MiB. It can come in several pieces: read until the zero byte.
- `Look` answers within 30 seconds: a source that has not answered by then is `SourceDown`.

## Two rules for every answer

1. **A field that cannot be given is left out, and a field beside it says why.** `name` is there, or `name_missing` is. Never an empty text or a zero in its place.
2. **New fields may come.** Ignore a field you do not know, and show a reason you do not know as "not known".

## List()

It reads only what is on the machine, so it also answers offline.

```json
{"parameters": {
  "apps": [
    {
      "id": "org.gnome.Maps",
      "name": "Maps",
      "version": "49.2",
      "source": "flathub",
      "commit": "5c1f…64 characters…",
      "disk": 12582912,
      "place": "account",
      "in_image": false,
      "running": true,
      "update": true
    }
  ],
  "image_apps": "known",
  "shared_disk": 2469606195,
  "sources": [
    {
      "name": "flathub",
      "title": "Flathub",
      "ours": false,
      "state": "on",
      "branch": "stable",
      "catalogue": {
        "path": "/home/ana/config/flatpak/appstream/flathub/x86_64/active",
        "asked": 1798027200
      }
    }
  ]
}}
```

**An app**

| Field | |
| --- | --- |
| `name`, `version` | as the app's own files say. Missing: `not-given` |
| `source` | the name of the source it came from. It may be one that `sources` does not list, if the person added it themselves |
| `commit` | the exact build |
| `disk` | its size in bytes, without the runtime it shares with others (that is in `shared_disk`) |
| `place` | the copy that runs: `account`, or `image` for one that comes with the system |
| `in_image` | the system carries a copy, whichever copy runs. With `place: "account"`, removing the app brings that copy back |
| `running` | whether it is open now |
| `update` | whether the source has another build, **as of the last time it was asked** (`asked` below) |

`update_missing` is one of:

| | |
| --- | --- |
| `never-asked` | call `Refresh` first |
| `not-offered` | the source no longer has the app |
| `unknown-source` | the app's source is not one of `sources` |
| `source-off` | the app's source is turned off or removed in this account |
| `not-known` | the source has another build, and the service cannot tell whether it is newer |

For an app with `in_image: true`, `update` is true only when the source has something **newer** than the copy that runs. Another build is not enough. The store compares no versions itself.

Only Flatpak apps are listed. Files, Settings and the other parts of the desktop are not.

An app that someone installed for the whole computer (`flatpak install --system`) is not listed either: apps are installed for an account.

**`image_apps`** is `known`, also on a system that comes without apps, or `not-known`: the system's own apps could not be read. That is a fault of the computer, and the journal says why. The account's apps are listed all the same. While it is `not-known`:

- Apps that only the system has are not in `apps`.
- `in_image: false` means "not seen". Do not show it as "not part of the system".
- An app of which the source has another build has `update_missing: "not-known"`.
- `Look` leaves `can` out for an app that the account does not have.
- `Access` gives `Failed`, not `UnknownApp`, for one that the account does not have.

For a reader written before this field, `can` is a field that is missing with its reason beside it (rule 1), and `image_apps` is a new one (rule 2). It then takes `in_image: false` for a fact, so read `image_apps` too.

**`shared_disk`** is what the runtimes and extensions installed in this account take, all together, in bytes. Two versions of a runtime both count.

- Not in it: anything of the system's own image, an app's `disk`, and the person's data.
- It is counted as `disk` is, so the two can stand side by side: the sizes of the installed files, added up. A file that two versions share is on the disk once and counted twice, so the real use can be lower.
- Missing: `not-measured`.

**A source**

| Field | |
| --- | --- |
| `name` | what `Look` and `Refresh` take |
| `ours` | whether it is our own |
| `state` | `on`, or `off`: turned off or removed in this account. A removed one comes back at the next sign-in |
| `branch` | its default branch, as the account has it: Flatpak notes it when it installs or updates something. `Look` goes by the same. Missing: `not-given` |
| `catalogue.path` | the folder of its catalogue |
| `catalogue.asked` | when the source last answered, in seconds since 1970 |

`catalogue_missing` is `never-fetched`: this is the first run, call `Refresh`.

### The catalogue's folder

It is AppStream's: `appstream.xml.gz` with every app's texts, and PNG icons in `icons/64x64/` and `icons/128x128/`. The store reads it itself. Its texts come from strangers: show them as text, never as markup or code.

**An app can be in it more than once**, one entry for each branch. Show one of them: the one that `Look` describes and an install takes. It is that of the source's `branch`, else of `stable`, else of the first by name. An entry is of the build that its `<bundle type="flatpak">` names, `app/ID/ARCH/BRANCH`, whole. Do not go by its `<id>`: many end in `.desktop`, and a source could lend one app's name to another. `Look` goes by the same, and says `not-listed` when no entry fits.

**An icon is the file that the entry's `<icon type="cached">` names**, in the folder of its size, at scale 1. Do not make the name from the app's id: Flatpak names the file after the entry's `<id>`, so some are `ID.desktop.png`. Only the two sizes are ever there, whatever else an entry declares (48, or a scale of 2), and a declared file can be missing: show the app without it.

**Nothing says which build an icon is from.** The builds of one app that use the same file name share one file, the last in the source's own order. So an icon is a picture of the app, never a sign of a build or of its commit.

A refresh replaces the folder whole. Read it again after a `Refresh` that says `changed`, and open a file again if it vanished while you read.

## Look(id, source)

It asks the source, so that what it says is what an install would bring now.

```json
{"parameters": {
  "id": "org.gnome.Maps",
  "source": "flathub",
  "branch": "stable",
  "name": "Maps",
  "developer": "The GNOME Project",
  "version": "49.2",
  "commit": "9e02…64 characters…",
  "download": 3145728,
  "disk": 12582912,
  "brings": [
    {"id": "org.gnome.Platform", "branch": "49", "download": 398458880, "disk": 1073741824},
    {"id": "org.gnome.Platform.Locale", "branch": "49", "download": 356515840, "disk": 1181116006, "partial": true}
  ],
  "can": "yes",
  "permissions": {"gets": [ … ], "refused": [ … ]}
}}
```

`commit` is the build the source offers now. Everything below it is about that build.

| Field | |
| --- | --- |
| `branch` | the one that all of this is about, and that an install would take |
| `name`, `developer` | from the catalogue on this machine. Missing: `no-catalogue` (never fetched here) or `not-listed` (the catalogue does not say) |
| `version` | the newest one in that catalogue, so it can be older than `commit`. Show it, never compare it. Missing: the same two, or `not-given` (the newest one is listed without a version) |
| `download`, `disk` | bytes, for the app alone. `download` is the most it can be: files the machine has already are not fetched again |
| `brings` | what else comes with it because the machine lacks it: the runtime, translations, graphics drivers. The same two sizes for each. `partial` means that only the person's languages are fetched, so far less than the sizes say: leave it out of a sum. Empty when nothing comes |
| `can` | `yes`, or why an install would be refused. Missing: `not-known`, while the system's own apps cannot be read (`image_apps` in `List`) and the account does not have the app. Offer no install then |
| `permissions` | what the app would get here, and what it asks for and is refused: see [Permissions](#permissions). Something granted earlier to the same id counts |

The person's languages are what `LANG` says in their service manager: today `en_US.UTF-8`, the image's `/etc/locale.conf`. When Settings gets a choice of language, it must reach Flatpak too, there or as Flatpak's own `xa.languages`.

`can` is one of:

| | |
| --- | --- |
| `yes` | |
| `AlreadyInstalled` | from this source |
| `OtherSource` | installed, but from another source |
| `Reserved` | the id is one of ours, and this source is not |
| `NoRuntime` | no source here has the runtime it needs |

## Access(id)

For an app that is installed: what the copy that runs gets here now, with what was granted to it counted in. It reads only what is on the machine.

```json
{"parameters": {
  "id": "org.gnome.Maps",
  "place": "account",
  "source": "flathub",
  "branch": "stable",
  "commit": "5c1f…64 characters…",
  "access": {"gets": [ … ], "refused": [ … ]}
}}
```

`branch` and `commit` are the installed build's, and `source` is where it came from. `access` has the same form as `permissions` in `Look`.

An app that is not installed gives `UnknownApp`, or `Failed` while the system's own apps cannot be read.

## Permissions

`permissions` in `Look` and `access` in `Access` are the same type. This app asks for the network, a window and every device, and gets only the graphics card of the last:

```json
{
  "gets": [
    {"what": {"kind": "share", "name": "network"}, "from": "app", "asked": true},
    {"what": {"kind": "socket", "name": "wayland"}, "from": "app", "asked": true},
    {"what": {"kind": "device", "name": "dri"}, "from": "app", "asked": true},
    {"what": {"kind": "folder", "name": "~/user", "level": "write"}, "from": "image", "asked": false}
  ],
  "refused": [
    {"what": {"kind": "device", "name": "all"}, "part": [{"kind": "device", "name": "dri"}]}
  ]
}
```

- **`gets` is what the app has without the person being asked.** What it must ask for while it runs (a file, the camera, a notification) is not in here. An empty `gets` is "nothing without asking", never "nothing at all".
- **`from`** says why it has it: `app` (it asks for it), `image` (the system gives it to every app) or `account` (a setting of this account).
- **`asked`** is false for something the app did not ask for. The app asks for nothing at all when `refused` is empty and nothing in `gets` is asked.
- **`refused`** is each thing as the app asks for it. `part` is what it gets of it all the same, also in `gets`. An empty `part` is "nothing of it".
- `what` has a `kind`, a `name`, for some kinds a `level`, and sometimes `only_if`. The interface file lists them. Names are Flatpak's: show one you do not know as it is.

Whole examples, for tests: the `.json` files in [`os/tests/flatpak-would-get/`](../tests/flatpak-would-get/README.md). The image test holds the service to them. Whole answers of every call, its errors too, are in [`os/tests/apps-service-answers/`](../tests/apps-service-answers/README.md); the image test compares the names and types of their fields.

**When there is no answer**, `permissions_missing` or `access_missing` is one of:

| | What it means |
| --- | --- |
| `not-given` | `Look` only: the source does not say what the app asks for |
| `not-readable` | what the app says of itself cannot be read |
| `too-many` | it says more than 64 KiB of itself, or asks for more than 500 things. Of Flathub's 4,224 apps the largest says 25 KiB, and the most demanding asks for 43 |
| `rules-not-readable` | this computer's own rules are missing or broken. It is the computer's fault, not the app's: do not show it as "everything is refused" |

The lists are whole or not there, never shortened.

## Refresh(source)

The first time it takes about 20 seconds and 114 MB for Flathub (measured on the lab PC). Later ones fetch only what changed.

**To show how far it is**, add `"more": true` to the call. The answers then come one after the other, and each but the last has `"continues": true`:

```
→ {"method": "com.rougeos.Apps.Refresh", "parameters": {"source": "flathub"}, "more": true}
← {"parameters": {"step": "asking"}, "continues": true}
← {"parameters": {"step": "fetching", "percent": 12}, "continues": true}
← {"parameters": {"step": "fetching", "percent": 57}, "continues": true}
← {"parameters": {"step": "done", "changed": true}}
```

Without `more`, only the last one comes, when it is over.

- `step` is `waiting` (another source's refresh is running), `asking`, `fetching` or `done`.
- `percent` is a whole number from 0 to 100. It is always there when `step` is `fetching`, and only then. It never goes down, but it can stand still.
- **An answer comes at least every 10 seconds** while the work runs: if nothing changed, the last step is sent again as it was. Take 30 seconds of silence as a fault.
- A source that sends nothing for two minutes ends it with `SourceDown`.
- `changed` says whether the catalogue is another one than before.
- **It goes on when you close the connection.** To watch it again, call `Refresh` again: a call for a source that is being refreshed joins that one, and starts nothing.
- An error comes in place of the last answer. A whole catalogue is there all the same: the old one, or already the new one. `List` says when it was fetched.

`Refresh` is also what makes `update` in `List` true or false.

## Errors

All are `com.rougeos.Apps.<name>`, with empty parameters. The details are in the journal (`journalctl --user -u rouge-apps`).

| Error | From | What it means | What to show |
| --- | --- | --- | --- |
| `Offline` | Look, Refresh | the machine has no network | that, and the catalogue it has |
| `SourceDown` | Look, Refresh | there is a network, but the source does not answer, or not with what it should | the source's title, and "try again later" |
| `BadSignature` | Look, Refresh | the source's list is not signed as it must be. Nothing was taken | that the source cannot be trusted now |
| `UnknownSource` | Look, Refresh | not one of `List`'s `sources` | |
| `SourceOff` | Look, Refresh | turned off or removed in this account | |
| `UnknownApp` | Look, Access | Look: the source has no such app for this kind of machine. Access: the app is not installed | |
| `InImage` | Look | the system carries the app, whichever copy runs. It is never installed anew: a newer build is an update, and `List` says if there is one | |
| `NoCatalogue` | Refresh | the source answers, but publishes no catalogue. `Look` still works for its apps, without a name | |
| `NoRoom` | Refresh | the disk is full | |
| `BadRequest` | all | the call is not written as above, or `id` is not an app's id | a fault of the caller |
| `NotAllowed` | all | the caller is not the person's own program | |
| `Failed` | all | anything else | "something went wrong" |

For `Look`, `Offline`, `SourceDown` and `BadSignature` can also be about another source: the app's own has no runtime for it, and the others had to be asked. The journal says which.

Two errors are Varlink's own. A method that does not exist gives `org.varlink.service.MethodNotFound`. A call to another interface gives `org.varlink.service.InterfaceNotFound`, with the name asked for in `interface`.

## An example, on Node

```ts
import { createConnection } from "node:net";

type Reply = { parameters: Record<string, unknown>; continues?: true; error?: string };

/** Calls the service, and gives each answer as it comes. */
export async function* callApps(method: string, parameters: object, more = false): AsyncGenerator<Reply["parameters"]> {
  const socket = createConnection(`${process.env.XDG_RUNTIME_DIR}/rouge-apps/apps`);
  socket.write(JSON.stringify({ method: `com.rougeos.Apps.${method}`, parameters, ...(more && { more }) }) + "\0");
  let rest = Buffer.alloc(0);
  for await (const piece of socket) {
    rest = Buffer.concat([rest, piece]);
    for (let end = rest.indexOf(0); end >= 0; end = rest.indexOf(0)) {
      const reply: Reply = JSON.parse(rest.toString("utf8", 0, end));
      rest = rest.subarray(end + 1);
      if (reply.error) throw new Error(reply.error);
      yield reply.parameters;
      if (!reply.continues) return;
    }
  }
  throw new Error("closed without an answer");
}

for await (const now of callApps("Refresh", { source: "flathub" }, true)) {
  console.log(now.step, now.percent ?? "");
}
```

## What comes next

- `Install`, `Update`, `UpdateAll`, `Remove`, `Cancel`, and `Watch` for all work under way, in the same form as `Refresh` with `more`. `can` already uses the names of `Install`'s errors.
- The App Store as a sandboxed app, with the same calls and the desktop asking the person (T516).
