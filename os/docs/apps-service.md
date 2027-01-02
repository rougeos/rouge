# The apps service

`rouge-apps` tells the App Store what is installed and what an app of a source is, and fetches a source's catalogue (task T807). It installs, updates and removes apps, and keeps them up to date by itself (task T516).

The names and types are in the interface file, [`os/services/apps/com.rougeos.Apps.varlink`](../services/apps/com.rougeos.Apps.varlink), and the service's tests hold its code to it. This page explains them.

These calls change nothing for an app:

| Call | What it answers | Uses the network |
| --- | --- | --- |
| `List()` | the apps installed, and the sources | no |
| `Read(id)` | one of them, or one removed with its data kept | no |
| `Look(id, source)` | one app of a source, as it would be installed now | yes |
| `Access(id)` | what an installed app gets here now, and what it asks for and is refused | no |
| `About(id)` | who an installed app is from: what the question at its first start says of it | no |
| `Links(scheme)` | which installed apps declare a kind of link of their own | no |
| `Refresh(source)` | fetches the source's catalogue, and says how far it is | yes |
| `SettingsPages()` | what our apps say of their settings ([below](#settings-of-our-own-apps)) | no |

The others change one, or are about those that do. They are in [Installing, updating, removing](#installing-updating-removing) and [Updates by themselves](#updates-by-themselves):

| Call | What it does | What it answers |
| --- | --- | --- |
| `Install(id, source, commit)` | installs an app, the build that `Look` showed, with what it needs | a job |
| `Update(id, installations?)` | puts the source's newest build in place, for every branch that is installed | a job |
| `UpdateAll()` | asks the sources that something here came from, then updates everything that has something to fetch | a job |
| `Remove(id, installations)` | removes the app from the account, every branch of it, and never its data | a job |
| `Cancel(job)` | stops a job | nothing more |
| `Watch()` | every job, as it changes | the list, again and again |
| `Settings()`, `SetUpdates(on)` | whether the service makes updates by itself | the setting |
| `Text(source, marks)` | the text of a source's catalogue, for who cannot open its folder | the file, in parts |
| `Art(size, …)` | pictures of a catalogue or of installed apps | an answer for each picture |

## Talking to it

It runs for each person, from the sign-in on. The socket is `$XDG_RUNTIME_DIR/rouge-apps/apps`.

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

**Who may call:** programs of the person that run outside a sandbox. A sandboxed app does not see the socket, and is refused if it reaches it. One is not refused: Software ([below](#software-in-its-sandbox)).

**Limits**

- A call is at most 4,096 bytes, without its zero byte. It must arrive whole within 10 seconds. Otherwise the connection is closed, or reset, without an answer.
- Sixteen connections may be open at once. One more is closed without an answer. At most eight of them may be a `Watch`: the ninth gets `Busy`. Software has limits of its own, below these.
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
      "update": true,
      "date": 1797940800,
      "installation": "1a2f-18c3d5e7a9b04c10",
      "installed": 1796000000,
      "others": [],
      "open": [
        {"commit": "77e1…64 characters…", "version": "49.1", "date": 1795334400, "count": 1}
      ],
      "restart": true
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
        "path": "/home/ana/config/flatpak/appstream/flathub/x86_64/8c1e47…64 characters…",
        "asked": 1798027200,
        "mark": "4c1f…32 characters…"
      },
      "mark": "a07b…32 characters…"
    }
  ],
  "open_mark": "91d2…",
  "sources_mark": "5e88…32 characters…"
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
| `update` | whether the source has something to fetch for the app, **as of the last time it was asked** (`asked` below): another build, a newer build of an extension that the app declares, or a language of the person's that is not here yet |
| `date` | when the installed build was made, in seconds since 1970. Missing: `not-given`, or `not-known` for a copy that comes with the system |
| `installation` | tells this install from any other: see below. Missing: `not-recorded`, for a copy that comes with the system |
| `installed` | when it was installed. Missing: `not-recorded` |
| `others` | the app's other branches in this account, each with its `branch`, `source` and `installation`. The entry itself is the one that starts. They all use the same data. Empty for nearly every app |
| `open` | the builds that are open, the newest first: `commit`, `version`, `date`, and in `count` how many times. Each of the first three can be missing with `not-known`. Empty when `running` is false |
| `restart` | an open one does not run what a next start would: a build in `open` is not the installed one, or it started with another build of an extension that the app declares (the web engine, say): "the new version is used at the next start". Missing: `not-known` |

`update_missing` is one of:

| | |
| --- | --- |
| `never-asked` | call `Refresh` first |
| `not-offered` | the source no longer has the app |
| `unknown-source` | the app's source is not one of `sources` |
| `source-off` | the app's source is turned off or removed in this account |
| `not-known` | the source has another build, and the service cannot tell whether it is newer; or the person's languages cannot be read, and the app has a translation |

For an app with `in_image: true`, `update` is true only when the source has something **newer** than the copy that runs. Another build is not enough. The store compares no versions itself.

**`open_mark`** is a mark of the builds that are open: see [When an open app ends or starts](#when-an-open-app-ends-or-starts).

**An app counts as open** once Flatpak has written the process id of its start, the last thing it writes before the app runs.

**`version`, `commit` and `date` are the installed build's**, the one that the next start uses. An app that was open during an update goes on with the build it was started with, and that one is in `open`. To see whether two builds are the same, compare `commit`, never `version`.

**`installation`** is made at the install, stays through updates, and is another one after a reinstall. An app that was installed from a terminal has one too. Give it back to `Update` and `Remove` as it is, and do not keep it: it can change without a reinstall when an account is restored or copied to another disk, and changes once when the record of an app that was there before records is made. The answer is then `Changed`: read `List` again. It is in the app's record, `~/apps/<id>/app.toml`.

**`kept`** beside `apps` has the apps that were removed and whose data is kept: `id`, `name`, `icon` (the path of the file kept in the app's folder), `removed`, `has_data`, `running` (a build of it is still open; `false` counts only with `open_mark`), and `branches`, each with its `branch`, `source` and `installation` as they were. An app that is installed again is in `apps` and not here. An app that was uninstalled without the service (the `flatpak` command) comes into the list at the service's next start. At most 200 are given; `kept_left_out` says how many more there are, and `Read` answers about each.

**`has_data`**, of an installed and of a kept app, is about its folder `~/apps/<id>` alone:

- `yes`: something is in it besides the record, the kept picture, `cache`, `tmp`, folders with no file beneath them, and the empty folders `apps`, `config` and `files` in the app's home. An empty folder of its own in that home counts.
- `no`: nothing of that, or there is no folder.
- `not-known`: it could not be read, the folder is a link, the walk came to its end (2,000 entries an app, 32 folders deep, 2 seconds for one answer), or `rouge-apps-place` was busy putting an app in place. Never take it for `no`.

No link is followed. The service does not see `~/apps`; it asks `rouge-apps-place`, which reads names and kinds only.

**`Read(id)`** reads one app now: `app`, as in `List`, when it is installed, or `kept` when it was removed and its data is kept. `UnknownApp` when it is neither, also once a kept app's folder is deleted. It says how whole its reading was with `List`'s own words: `image_apps`, `kept_apps`, and `open_mark` (or `open_mark_missing`: `running` false then says nothing). With `image_apps` or `kept_apps` `not-known`, an app in neither gives `Failed`, not `UnknownApp`.

**`kept_apps`**, of `List` and `Read`, is `not-known` when the index of the records could not be read or is not one: `kept` is then empty, and an `installation` may differ from the record's. A new account, which has none yet, is `known`. A wrong index is made again from the records at the service's next start; one that could not be read is left as it is, and no record is written meanwhile.

Only Flatpak apps are listed. Files, Settings and the other parts of the desktop are not.

An app that someone installed for the whole computer (`flatpak install --system`) is not listed either: apps are installed for an account.

**`image_apps`** is `known`, also on a system that comes without apps, or `not-known`: the system's own apps could not be read. That is a fault of the computer, and the journal says why. The account's apps are listed all the same. While it is `not-known`:

- Apps that only the system has are not in `apps`.
- `in_image: false` means "not seen". Do not show it as "not part of the system".
- An app of which the source has another build has `update_missing: "not-known"`.
- `Look` leaves `can` out for an app that the account does not have, and `Install` gives `Failed` for it.
- `Access` and `About` give `Failed`, not `UnknownApp`, for one that the account does not have.

For a reader written before this field, `can` is a field that is missing with its reason beside it (rule 1), and `image_apps` is a new one (rule 2). It then takes `in_image: false` for a fact, so read `image_apps` too.

**`shared_disk`** is what the runtimes and extensions installed in this account take, all together, in bytes. Two versions of a runtime both count.

- Not in it: anything of the system's own image, an app's `disk`, and the person's data.
- It is counted as `disk` is, so the two can stand side by side: the sizes of the installed files, added up. A file that two versions share is on the disk once and counted twice, so the real use can be lower.
- Missing: `not-measured`.

**The sources come in an order: the one to prefer first** (D459). Where several have an app that is not installed, offer the first one's that is on. The image says the order ([os/files/flatpak/order](../files/flatpak/order)), and nothing else does: go by the list and keep none of your own. The first result of a search is not it.

**Pass over a source that is off, and no other.** One that is on, and whose `mark` or `catalogue` is missing, may have the app as well: say that it is not known.

An app that is installed stays with its own source, wherever that is in the list. `Look` and `Install` take any of them, so the other copies can still be offered.

**A source**

| Field | |
| --- | --- |
| `name` | what `Look` and `Refresh` take |
| `ours` | whether it is our own |
| `state` | `on`, or `off`: turned off or removed in this account. A removed one comes back at the next sign-in |
| `branch` | its default branch, as the account has it: Flatpak notes it when it installs or updates something. `Look` goes by the same. Missing: `not-given` |
| `catalogue.path` | the folder of its catalogue: of this one alone, and gone once another is there. With `catalogue.mark` missing it may be the link that leads to the one that is there |
| `catalogue.asked` | when the source last answered, in seconds since 1970 |
| `catalogue.mark` | which catalogue it is: see [Results that are kept](#results-that-are-kept). Missing: `not-known` |
| `catalogue.source_mark` | the `mark` of the source that supplied it. The catalogue is this source's only if this is there and equals `mark`. Missing: `not-known` |
| `mark` | which source this is, under this name. Missing: `not-known`, also for one whose keys the image changed, until the sign-in has put that right |

`catalogue_missing` is `never-fetched`: there is no catalogue here yet.

### A catalogue is fetched without being asked for

Nobody has to call `Refresh` for a catalogue to come. When `List` is called and a source that is on has none that is its own, or one older than a day, the service starts a fetch of it and answers at once with what is there. The same is looked at every ten minutes while the service runs and the updates are on. With the updates off nothing is fetched behind the person's back: a catalogue comes when they open a program that calls `List`. `Watch` says another `sources_mark` when the word below changes, and when the catalogue is there.

`catalogue_fetch` says why a catalogue is missing or old, and is there only while there is something to say:

| `catalogue_fetch` | | Say |
| --- | --- | --- |
| `fetching` | it is being fetched now, or waits for its turn | that it is loading |
| `offline` | the computer has no network, or the fetch found none | that, and show what is there |
| `failed` | the last fetch did not work. It is left alone for five minutes, then the next `List` tries again | "try again later" |
| `metered` | the connection costs, so nothing is fetched unasked. `Refresh` fetches it all the same | that, with a button that calls `Refresh` |

With no `catalogue_fetch` and `catalogue_missing`, call `List` again. Nothing is tried again within five minutes of the last attempt, however that ended, unless a program of the person's calls `Refresh`: from Software, a `Refresh` in that time is answered `done` with `changed: false` after one that worked, and with the failure after one that did not, `Offline` too. A fetch of the service's own that waited for its turn looks at the network again before it asks.

**Call `Refresh` only when the person asks for it**, with a button. One that nobody pressed can fetch over a connection that costs, as `Refresh` counts as the person's word. `List` starts every fetch that costs nothing by itself, and says `metered` where one would cost. A catalogue that is missing or another source's can come with no `catalogue_fetch`: for up to five minutes after a fetch that worked, when the source was changed since. Then call `List` again: at the next word of `Watch`, when your window comes to the front, and once after five minutes.

### Results that are kept

A store that keeps what it read, from one start to the next, has to know without the network whether it still holds. Three marks say it. Each is compared and never read, and stays the same after a restart of the service or the computer and on a new system image, for as long as what it is of does.

| Mark | Another one when |
| --- | --- |
| a source's `mark` | the name leads elsewhere: another address or collection, another key of the account's, or its checks turned on or off. Not another key of the image's for a source that the image keeps: a system update can bring that for the same source. Until the sign-in has given it to the account, the mark is `not-known`. For Flathub, whose key file is part of the mark, a new key changes the mark once; its catalogue goes with it. A source removed and added again as it was has the mark it had. On and off do not change it |
| its `catalogue.mark` | the catalogue on this machine is another one. A `Refresh` that finds nothing new leaves it, though `asked` moves |
| `sources_mark`, in `List` and `Watch` | a new `List` says something else of the sources: their order, one turned on or off, removed or added back, its `mark`, its `catalogue.mark`, its `catalogue.source_mark`, its default `branch` or its `title` |

**When the image changes the keys of a source, its `mark` stays and its catalogue goes**, until the next `Refresh`. So show a copy of your own only while `List` names a catalogue with the `mark` that your copy is of. That its `source_mark` was this source's is not enough.

**Is the catalogue this source's?** Only when `catalogue.source_mark` is there and equals the source's `mark`. Else show nothing from it, and call `List` again (above): after an address was changed, what is there is still the old address's until a fetch works.

- The service notes the source at each `Refresh` that works, also one that finds nothing new, and only if the source's `mark` was the same before and after the fetch. A `Refresh` that fails changes nothing.
- It is `not-known` for a catalogue that something else fetched (the `flatpak` command), one from before the service noted this, and when its note cannot be read. The next `Refresh` that works puts it right.

**Keep a source's results** while its `state` is `on` and its `mark`, `catalogue.mark` and `branch` are the ones they were read under. When one is another, read that source again; the others' results stay. **Where a mark is missing, hold that source's results back** until you have read it again: whether they hold cannot be told.

- A mark is missing when the account does not have the source, or its settings or keys cannot be read. `catalogue.mark` is also missing where the catalogue does not say which it is.
- `sources_mark_missing`: it cannot be told of all sources together. Go by each source's own.
- A change while `List` reads is not lost: its `sources_mark` is from before the reading, so `Watch` says another.
- Compare the two `sources_mark` as the two `open_mark`: at each word of `watch` and when a `list` comes back, holding back only where your `list` had no mark, and never let an older `list` replace a newer one. Nothing is told of what changed while nobody listened, and nothing needs to be: the next `List` or `Watch` has the mark of then.
- You read the catalogue's files yourself, all under one `path`. Note the folder's inode before you read, and look again after: if it is gone or another, `List` again and read that. Do not keep a `path` beyond the next `List`; `sources_mark` says when to make one.
- A source's `mark` says nothing of who signs in at its address or what follows `?` in it: those are left out before it is made, so that nothing private is in it or can be tried against it. So a change of them alone is no change.

```ts
type Saved = { mark: string; catalogue: string; branch: string };
const word = (g: Given<string, string>) => (g.kind === "value" ? g.value : undefined);

function mayShow(saved: Saved, now: AppSource): "show" | "read again" | "hold back" {
  if (!now.isOn || now.mark.kind === "missing") return "hold back";
  if (now.catalogue.kind === "missing" || now.catalogue.value.mark.kind === "missing") return "hold back";
  const from = now.catalogue.value.sourceMark;
  if (from.kind === "missing" || from.value !== now.mark.value) return "hold back";
  const same = saved.mark === now.mark.value && saved.catalogue === now.catalogue.value.mark.value && saved.branch === (word(now.branch) ?? "");
  return same ? "show" : "read again";
}
```

### The catalogue's folder

It is AppStream's: `appstream.xml.gz` with every app's texts, and PNG icons in `icons/64x64/` and `icons/128x128/`. The store reads it itself. Its texts come from strangers: show them as text, never as markup or code.

**An app can be in it more than once**, one entry for each branch. Show one of them: the one that `Look` describes and an install takes. It is that of the source's `branch`, else of `stable`, else of the first by name. An entry is of the build that its `<bundle type="flatpak">` names, `app/ID/ARCH/BRANCH`, whole. Do not go by its `<id>`: many end in `.desktop`, and a source could lend one app's name to another. `Look` goes by the same, and says `not-listed` when no entry fits.

**An icon is the file that the entry's `<icon type="cached">` names**, in the folder of its size, at scale 1. Do not make the name from the app's id: Flatpak names the file after the entry's `<id>`, so some are `ID.desktop.png`. Only the two sizes are ever there, whatever else an entry declares (48, or a scale of 2), and a declared file can be missing: show the app without it.

**Nothing says which build an icon is from.** The builds of one app that use the same file name share one file, the last in the source's own order. So an icon is a picture of the app, never a sign of a build or of its commit.

A refresh replaces the folder whole. Read it again after a `Refresh` that says `changed`, and open a file again if it vanished while you read.

## Software in its sandbox

Software is an app of this image and runs in a sandbox as every app does (T516). It reaches this one socket. The system asks the person nothing at an install, an update or a removal: what is asked is that the request comes from the image's own Software (D410).

| Software may call | and not |
| --- | --- |
| `List`, `Watch`, `Text`, `Art` | `Read`, `About`: it does not use them |
| `Look`, `Access`, `Refresh` | `Links`: it judges no link |
| `Install`, `Update`, `UpdateAll`, `Remove`, `Cancel` | `Settings`, `SetUpdates`: it has no such switch (`Watch` says `updates`), and one taken over could turn updates off |

A call that it may not make gives it `NotAllowed`, as every call does to every other sandboxed app.

**What it gets less of than the person's programs**

- **`Access` says nothing of the person's answers.** `access` is what the app gets before any of them, and `first_start` is missing with `not-for-you`: what belongs to a word in `asks` stands in `refused` whether or not the person has allowed it. So a taken-over Software does not learn what the person allowed their other apps. Its `folders` carry no `missing`, so it does not learn which folders the person has either.
- **`Cancel` is for jobs that it asked for**, and the parts of its `UpdateAll`. A job of the person's other programs, or of the service's own, is `NotAllowed`, also when Software's call joined it. A job of Software's that a program of the person's asks for too becomes the person's: Software cancels it no more, and what is bounded here no longer holds for it.
- **The person's own programs go first.** Their waiting jobs run before Software's, and Software's before the service's own updates. An update of the service's own that is downloading is put aside for a job of Software's, since a person pressed the button, but the same one only once in ten minutes.
- **Ten of its jobs** may not have ended at once: `Busy`. The rest of the line is for the person's programs.
- **Its installs and updates leave 2 GiB free** on the account's disk: beside that, what is to be fetched has to fit. Else the job fails with `NoRoom`, at its start or as soon as it shows while it downloads, and what was fetched for it is cleaned up as after a cancel. A removal needs no room.

**What a Software taken over can do**, and this is accepted (D410): install apps of the image's sources, update and remove apps, without a question. A removal keeps the app's data, and an app that is opened for the first time asks as every app does. Each job is a line in the journal, with who asked: `rouge-apps: job …: install org.example.App from flathub, asked by Software`.

- **Which app that is** stands in the image: the id in `/usr/share/rouge/flatpak/software`. It has to be one of the ids that are [kept for the image's own apps](apps.md), so that no app from a source can have it. When either file cannot be read, no sandboxed app is answered.
- **The app asks for the socket** in its metadata, `xdg-run/rouge-apps/apps:ro`, and the image grants it to that id and gives it in an override of the app's own, without which the override for every app would take it away. That override gives it nothing of the person's folder ([flatpak-ceiling.md](flatpak-ceiling.md)).
- **It is judged when it connects**, for as long as that connection lasts. All of these hold, or it is `NotAllowed`:
  - its account is the one whose service this is;
  - its scope and its mounts both say sandbox, and the scope has Software's id (`rouge_peer`);
  - the id is the one in the image's file, and is kept for the image's apps, so that Flatpak starts it from the image alone;
  - what is mounted at and under `/app` and `/usr` in its sandbox is the files of that app, of a runtime or of an extension in the image's own installation, but for what Flatpak itself puts there: the computer's time zones and the empty folder for the graphics drivers. So a developer's build under this name, and a copy from any other place, are refused even where Flatpak's rule did not stop them. The image is signed, and with it what is in that installation.
- **It has eight calls at once at most**, of which two may be a `Watch`, one a `Text` and three an `Art`, and one more an `Art` for a single picture. One too many gets `Busy`. The person's own programs have places of their own for each of these. The limit of it: the service takes one of its sixteen connections before it knows who calls, so a Software that connects without end could make the others wait, or be refused, for moments; its eight are held apart from theirs once it is known. A caller that stops reading a `Watch` keeps its own place, and only that one. One program of the person's can take all sixteen: it is the person.
- `List` gives it the same as anyone. The `path` in it leads to a folder that it cannot open: it uses `Text` and `Art`.

## Text(source, source_mark, catalogue_mark)

The catalogue's `appstream.xml.gz` as it is, in parts. It reads only what is on the machine, also of a source that is off, and needs `more`.

```
→ {"method": "com.rougeos.Apps.Text", "parameters": {"source": "flathub", "source_mark": "a07b…", "catalogue_mark": "4c1f…"}, "more": true}
← {"parameters": {"size": 7340032, "bytes": "H4sI…"}, "continues": true}
← …
← {"parameters": {"end": "done"}}
```

- **The marks** are the `mark` of the source and that of its catalogue, from one `List`. The catalogue's `source_mark` has to equal the first. While one of the three is missing there is nothing to ask for: call `List` again, which starts the fetch or says why there is none.
- **A part** is at most 512 KiB of the file, in base64. The whole is at most 16 MiB, and `size` says how long it is.
- **Only `end: done` makes it a text.** It says that all of the file came and that the catalogue was this one from the first part to the last.

| How it ends | What it means | What to do |
| --- | --- | --- |
| `end: done` | the parts are the file | use it, and keep it under its marks |
| `end: changed` | another catalogue is there, or another source, before the answer or during it | let go of the parts, and call `List` again |
| an error, also after some parts | `Failed`: the file is not there, is empty, too large or not a plain file. Asking again for the same marks does not help. `Busy`: ask again when another `Text` has ended | let go of the parts |
| closed without either | the service stopped, or the caller took more than 5 seconds for a part or a minute for all | let go of the parts, and ask again |

**To cancel, close the connection.** The next part is only read when the last one is taken.

## Art(size, catalogue or installed)

Up to 24 pictures of a catalogue, or up to 16 of installed apps, an answer for each. It needs `more`.

```
→ {"method": "com.rougeos.Apps.Art", "parameters": {"size": 64, "catalogue":
     {"source": "flathub", "source_mark": "a07b…", "catalogue_mark": "4c1f…", "names": ["org.gnome.Maps.png", "org.example.Gone.png"]}}, "more": true}
← {"parameters": {"picture": {"item": 0, "kind": "png", "bytes": "iVBO…"}}, "continues": true}
← {"parameters": {"picture": {"item": 1, "bytes_missing": "unavailable"}}, "continues": true}
← {"parameters": {"end": "done"}}
```

- **`size`** is 64 or 128, one for the whole call. A picture is only looked for under that size; ask again for the other. The service does not open the file, so what is really in it is for the reader to see.
- **Of a catalogue**, `names` are the files' names as the entries' `<icon type="cached">` give them.
- **Of installed apps**, `installed` has the `id`, `place` and `commit` of each, from `List`. This is the only way to a picture of an app that comes with the image. The icon is taken out of that very build: the PNG of this size that it has for its catalogue, else the one for the desktop, else its SVG, which is good for any size.
- **`item`** is the picture's place in the list of the call. Do not count on any order.
- **`unavailable` is about one picture**, whatever the reason: no such file, one over 512 KiB, a link, an app that was updated or removed. Show that app without it, and do not call `List` for it.
- It ends as `Text` does, in half a minute at most. `end: changed` comes only with `catalogue`, and makes the pictures that came before it void too.

What Kit and Apps test their readers with is in `os/services/apps/examples.jsonl`: whole exchanges, one a line, which this service's own tests hold to its code.

**How it reads them.** The service runs as the person, and so it can read nothing that they cannot. It keeps the catalogue's folder open from the first part to the last, compares the marks before and after, and opens a name only under that folder, never by a link. It hands the bytes on without looking into them. Strangers wrote them: decode them in a sandbox.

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
  "permissions": {"gets": [ … ], "refused": [ … ]},
  "asks": ["files"]
}}
```

`commit` is the build the source offers now. Everything below it is about that build.

| Field | |
| --- | --- |
| `branch` | the one that all of this is about, and that an install would take |
| `name`, `developer` | from the catalogue on this machine, if this source supplied it (see [Results that are kept](#results-that-are-kept)). Missing: `no-catalogue` (never fetched here, or not known to be this source's) or `not-listed` (the catalogue does not say) |
| `version` | the newest one in that catalogue, so it can be older than `commit`. Show it, never compare it. Missing: the same two, or `not-given` (the newest one is listed without a version) |
| `download`, `disk` | bytes, for the app alone. `download` is the most it can be: files the machine has already are not fetched again |
| `brings` | what else comes with it because the machine lacks it: the runtime, translations, graphics drivers. The same two sizes for each. `partial` means that only the person's languages are fetched, so far less than the sizes say: leave it out of a sum. Empty when nothing comes |
| `can` | `yes`, or why an install would be refused. Missing: `not-known`, while the system's own apps cannot be read (`image_apps` in `List`) and the account does not have the app. Offer no install then |
| `permissions` | what the app would get here, and what it asks for and is refused: see [Permissions](#permissions). Something granted earlier to the same id counts |
| `asks` | what the person will be asked when they open the app for the first time: the words that this build declares, of those that this image asks about, in the order of [the image's list](../services/answers/words). Empty: none, and always on an image that asks about nothing. `asks` in [Access](#accessid) has them there too, beside a `first_start` that is false. Missing: `not-given` or `not-readable`. A service from before this field has neither of the two |

The person's languages are what `LANG` says in their service manager: their own language, else the computer's, else the image's `en_US.UTF-8` ([computer-answers.md](computer-answers.md), "A person's own"). It holds from the next sign-in.

**A language that is added comes with the next update, also when nothing has a new build** (T1250).

- `List` says `update: true` for each app whose own translation lacks it.
- `Update` fetches it for the app and for the runtime it uses. `UpdateAll` and the service's own updates fetch it for every app and for all that apps share.
- `List` does not say when only a runtime lacks it.
- A language that a translation was never made in counts as fetched after that.

**A language that the person adds in their account is fetched at once, before the next sign-in** (T2089, T172): their own, each other one that they read, and the one of their formats. Without its files an app can lose all its words in the new session, not only the new ones.

- The service watches the person's own row in the accounts' list (`/run/rouge/accounts-list/<uid>.json`), from two minutes after its start. Nobody calls it for this.
- It adds the languages to Flatpak's own setting `extra-languages`, for the account, and takes out those it had added before that are no longer there. An app that is installed later has them all from the start. What the person set there themselves stays, and so do the files of the old language.
- With a language that was not there before, the daily round is due at once, by the rules of [Updates by themselves](#updates-by-themselves): what the person asked for goes first; it waits for a network and for one that does not cost; it does nothing while updates are off. What waits is not lost when the service ends.
- One language less, or another order, fetches nothing.
- Nothing is fetched before the person has signed in: the service is theirs, and runs only while they are.
- `List` says `update: true` meanwhile, and `Watch` shows the round as it does each day's.
- An open app gets the files as it gets an update: when it is closed, or when nobody uses the computer.
- The computer's language, for someone who has chosen none of their own, comes with the daily updates after the next sign-in.

What it costs, measured on 2026-12-27 in a virtual machine (4 processors, aarch64) with ten apps of Flathub's and their runtimes, 6.2 GB in all: Calculator, Text Editor, Calendar, Maps, Firefox, LibreOffice, GIMP, Inkscape, Okular and VLC.

| Added to English | Time | Downloaded | On the disk |
| --- | --- | --- | --- |
| French | 18 s | 9 MB | 27 MB |
| then Chinese, too | 16 s | 14 MB | 43 MB |

Each further language, and a language that only the formats have, costs about as much again.

`can` is one of:

| | |
| --- | --- |
| `yes` | |
| `AlreadyInstalled` | from this source |
| `OtherSource` | installed, but from another source |
| `Reserved` | the id is kept for the system's own apps, which come with the image and from no source |
| `NoRuntime` | no source here has the runtime it needs |

## Access(id)

For an app that is installed: what the copy that runs gets here now, with what was granted to it and what the person allowed counted in. It reads only what is on the machine.

```json
{"parameters": {
  "id": "org.gnome.Maps",
  "place": "account",
  "source": "flathub",
  "branch": "stable",
  "commit": "5c1f…64 characters…",
  "access": {"gets": [ … ], "refused": [ … ]},
  "first_start": false,
  "asks": ["notifications", "files"]
}}
```

`branch` and `commit` are the installed build's, and `source` is where it came from. `access` has the same form as `permissions` in `Look`.

**`first_start`** is true while the person was not asked about this install of the app. When it is opened next, it asks for every word that the app declares, whatever was said before. A program that shows switches says that in their place.

- An app that was removed and installed again is another install, with its old data or without.
- It is false once they were asked, or once the app was opened with nothing to ask. On an image that asks about nothing it is always false.
- It does not say whether the app declares any of the words: `asks` does. One that declares none has no switches to replace.
- When the answers cannot be read, `first_start_missing` is `answers-not-readable`. It does not depend on `access`: either can be there without the other. For Software it is `not-for-you`: it is not told ([below](#software-in-its-sandbox)).

**`asks`** has the words of the image's list ([os/services/answers/words](../services/answers/words)) that the app declares, in the list's order: what its first question is about, and what has a switch.

- Present and empty: there is nothing to ask.
- It is the same whether this image asks or not, and whatever the person said. What the app gets is `access`.
- When what the app says of itself cannot be read, `asks_missing` is `not-readable`. A service from before this field has neither of the two.

An app that is not installed gives `UnknownApp`, or `Failed` while the system's own apps cannot be read.

## About(id)

Who an installed app is from. `rouge-permissions` asks it for the question at a first start ([os/services/permissions](../services/permissions/README.md)). It reads only what is on the machine, but for an app that is not ours the source's whole catalogue: up to 20 seconds.

```json
{"parameters": {
  "id": "org.gnome.Maps",
  "name": "Maps",
  "name_from": "source",
  "source": "flathub",
  "title": "Flathub",
  "maker": "confirmed",
  "publisher": "gitlab.gnome.org/World",
  "running": false
}}
```

- **`name_from`** is `source` for the name in the source's signed catalogue, `app` for the one that the app gives itself. An app can call itself anything.
- **`maker`** is `ours` for an app of our own source and for one that comes with the image, `confirmed` when the source's signed catalogue says that it checked who publishes the app, else `not_confirmed`. No catalogue here, or one that cannot be read, is `not_confirmed` too.
  - **The image can confirm all the apps of a source**, by the source's name in its [order](app-delivery.md#the-order-of-the-sources): Flatport's (D443). It does so only while the account has that source as the image does.
- **`publisher`** is what the source confirmed them by, a website or an account, as an address. It is left out when the source does not say it, or says it in a form that is not one. An app that is confirmed by the image has none, except with `is_packaged_by_source` false.
- **`is_packaged_by_source`** is there only for an app of a source that the image confirms as a whole, whose list was read and names this very build. `false`: the list says that the app's maker verified it, and `publisher` then comes with its address. `true`: it does not, the source made the package. It is left out for every other app, also one that the image confirms by a line of its own. `maker` is `confirmed` either way.
- **What an app says of itself never counts.** Flathub's words are read where only Flathub writes them: it takes every `flathub::` key out of an app's own `<custom>` when it publishes the app. In `<metadata>` it leaves them, so nothing is read there.
- **`title_missing`** is `unknown-source` for a source that the image does not have, and for an app that comes with the image: it is from no source.
- **The TEST image confirms the tests' own apps itself:** `/usr/share/rouge/flatpak/confirmed`, a line for each app or family of them. `title` is then the source's name, if the image does not have the source. A product image with that file is refused (`os/files/product-absent`).

### `reasons`

Why the app wants what it wants, in its own words (D450): the section `[X-Sandbox-Permissions]` of its package's metadata, which Flatpak elsewhere passes over.

```ini
[X-Sandbox-Permissions]
microphone=To join calls
microphone[fr]=Pour participer aux appels
```

```json
{"reasons": [{"word": "microphone", "text": "Pour participer aux appels"}]}
```

- **The words** are `files`, `notifications`, `microphone`, `camera` and `location`. Another one is passed over.
- **Left out** when the package gives none, or when it cannot be read.
- **The language** is the first of the person's that the package has, the closest spelling first (`sr_RS@latin`, `sr@latin`, `sr_RS`, `sr`). English has its place in their order, and is the line without a language. That line also serves when there is none of theirs. The person's languages are read from their account's row.
- **A line** is at most 120 characters. Control characters, those that turn the direction of writing and those that are not seen are taken out first. A line that is still too long, or has nothing left, is passed over and never cut; the next one that would serve is taken.
- **It says nothing of what the app asks for:** a word that is not here may still be asked about. `asks` in `Access` has those.
- **Nobody has checked it.** Never show it as the system's words.

## Links(scheme)

An app can have a kind of link of its own, such as `example://` ([D473](../../decisions/D473-a-browser-may-lead-back-into-an-app.md)). `Links` says which installed apps declare one. It reads only the machine.

```
→ {"method": "com.rougeos.Apps.Links", "parameters": {"scheme": "example"}}
```

`scheme` is in small letters, without the colon: a letter, then letters, digits, `+`, `-` or `.`, 2 to 255 in all. Anything else is `BadRequest`.

| Field | What it is |
| --- | --- |
| `scheme` | as asked |
| `kind` | `app`, or `system`: the kind is the system's own, and `apps` is empty whatever an app declares |
| `apps` | each installed app that declares it, once; the account's copy before the system's. By `id`, at most 50: a 51st is not named |

Of each app:

| Field | What it is |
| --- | --- |
| `id`, `name`, `source`, `place` | as in `List`; `name_missing` is `not-given` |
| `installation` | as in `List`: this install, so that a kept choice does not pass to another one; `installation_missing` is `not-recorded`, always so for a copy that comes with the system |
| `entries` | the app's desktop entries that declare the kind, without `.desktop`: the one named as the app first, the others in order |

An app declares a kind with `MimeType=x-scheme-handler/SCHEME` in an application's desktop entry, not `Hidden`, that its installed build exports and that is named for the app. What an app says while it runs counts for nothing.

**An entry is named only when a search by its name ends at this app's own file.** The portal's front end starts an entry by its name alone, and two apps whose ids begin alike (`org.example.Chat`, `org.example.Chat.Wallet`) can export one name: the one installed or updated last has it, and the account's exports come before the system's. So an app whose entry another would be started for is not named for it, and an app with no entry left is not in the answer. The search is GLib's, through the applications folders of the session's `XDG_DATA_DIRS`. The person's own `applications` folder, which GLib searches before them, is not looked at: it is no installed app's, and no sandboxed app can write there (integrity F16).

No app can make the answer too long for the others: of one app at most 1024 names are looked at and 64 entries read, each the name of a file (letters, digits, `.`, `_` and `-`, at most 247 of them with `.desktop` taken off); `name` is at most 200 characters, `id` and `source` at most 255; and with 50 apps at their largest the answer is under the 1 MiB that every answer keeps to. Where an installed app or an entry cannot be read, but for one that is not there, the whole call is `Failed`: an app that declares the kind is never left out silently.

The system's own kinds are the web's (`http`, `https`); mail, telephone and the other common kinds, which are not decided (D473); files, a page's own content and parts of the system (`file`, `javascript`, `data`, `blob`, `about` and the like); `rouge`, and every name that starts with `rouge-`, `rouge+`, `rouge.` or `com.rougeos.`. The whole list is in [`links.rs`](../services/apps/src/links.rs), and the portal's front end refuses the same ones.

Three answers, as the service writes them:

```jsonl
{"request":{"method":"com.rougeos.Apps.Links","parameters":{"scheme":"example"}},"answer":{"parameters":{"scheme":"example","kind":"app","apps":[{"id":"org.example.Chat","name":"Chat","source":"flathub","place":"account","installation":"1f-2","entries":["org.example.Chat"]}]}}}
{"request":{"method":"com.rougeos.Apps.Links","parameters":{"scheme":"example"}},"answer":{"parameters":{"scheme":"example","kind":"app","apps":[{"id":"org.example.Chat","name":"Chat","source":"flathub","place":"account","installation":"1f-2","entries":["org.example.Chat"]},{"id":"org.example.Other","name":"Other","source":"flathub","place":"image","installation_missing":"not-recorded","entries":["org.example.Other.links"]}]}}}
{"request":{"method":"com.rougeos.Apps.Links","parameters":{"scheme":"mailto"}},"answer":{"parameters":{"scheme":"mailto","kind":"system","apps":[]}}}
```

### For the desktop's half

The portal's front end (our patch, `os/patches/xdg-desktop-portal`) takes a link of a sandboxed app that is a web link or of an app's own kind, and asks the desktop's backend each time, before anything starts. Every other kind, a file and a folder are `NotAllowed` at once. A link that is found wrong once the request exists (an address that is none) ends it with response `2`.

- **The call:** `org.freedesktop.impl.portal.AppChooser.ChooseApplication(handle, app_id, parent_window, choices, options)`. `app_id` is who asks. `options.content_type` is `x-scheme-handler/SCHEME`, `options.uri` the link. `choices` are desktop entries without `.desktop`.
- **The answer:** `(0, {choice, activation_token})` starts `choice` with the link. `(1, {})` ends the request and nothing opens. That is what the desktop answers for an app's own kind until T2596 is built.
- **`0` to the asker means handed to the start**, not that the app runs.

For a link of an app's own kind the desktop does this, in this order, and hands over nothing on `kind: system` (not an app's link at all), on any error and on no answer. A web link never goes to `Links`.

1. **The content type** is `x-scheme-handler/` and the scheme of `options.uri`.
2. **The asker is a browser** (D473): the system's own, or an app the person chose for web links. The image has no browser of its own today (nothing in it declares `http` or `https`), so there is no `app_id` to know one by, and only a chosen app counts. An empty `app_id` is a program in no sandbox, which can start any app by itself.
3. **The person pressed just now** (D473).
4. **Ask `Links`**, anew for each request. Only an entry in the `entries` of an app that it names may get the link: the one named as the app, else the first. `choices` says nothing about that: it is what GLib finds, the person's own files included, and an entry of `Links` that is missing from a crowded `choices` is answered all the same, since the front end starts any entry it can find. Ignore `options.last_choice` and `UpdateChoices` too.
5. **The choice:** with two apps or more, hand over nothing before the person has chosen one. A choice is kept by kind, with the app's `id`, `source` and `installation`; for a copy that comes with the system, with `place` `image` in place of an installation. It is the same for every browser, and an app that comes later does not change it (D473). Use it only where `Links` names an app with all of these; else ask, "Open Example?". The answers service keeps the choice (`SaveLink`, `ReadLink`, `ForgetLink` and `ListLinks` of [com.rougeos.Answers.varlink](../services/answers/com.rougeos.Answers.varlink)).
6. **Right before the answer, ask `Links` again**, since the question can stand for long, and hand over only if it still names the entry, with the same `id`, `source` and `installation`.

`SchemeSupported` of the portal says yes for `http` and `https` alone, and for them when something is there to open the web.

## Settings of our own apps

Settings draws a page for each of our apps that describes one ([spec 18](../../specs/18-settings.md#settings-of-our-own-apps), D578, T3108). **Ours** is an app that the system carries, or a copy from a source of ours that is still checked as the image has it. The copy is the one that an ordinary start would take, as in `List`.

### The description

One file in the app's package, `/app/share/rouge/settings.json`: UTF-8, at most 256 KiB.

```json
{
  "version": 1,
  "groups": [
    { "id": "text", "title": { "en": "Text", "fr": "Texte" },
      "rows": [
        { "id": "text-size", "kind": "choice",
          "label": { "en": "Text size", "fr": "Taille du texte" },
          "keywords": { "en": ["font size", "zoom"] } } ] } ]
}
```

- `id`: `[a-z][a-z0-9-]{0,63}`. A row's is there once in the whole file, and so is a group's. It lasts: links and search use it.
- `kind`: `switch`, `choice`, `status` or `button`. It holds the row's place before the page answers.
- `label` is needed; `detail` (the quiet second line), a group's `title` and `keywords` may be left out.
- Texts are by language tag, `en` always there, plain text, not empty, with no control characters: at most 120 characters, a `detail` 200. At most 8 keywords a language.
- At most 16 groups, 64 rows in all, 64 languages for a text.
- No value, no default and no range: those are the page's to say. It names no command: every app's page has the same one.
- **The build of the image is strict:** a key or a kind of row that it does not know stops it (`rouge-apps --check-settings`, in `os/elements/delivery/core.bst`). **The computer is lenient:** it passes over such a key, leaves out such a row (and a group that is left with none) and keeps the rest, as an older image meets a newer app. Limits and ids are strict everywhere, and so are the texts of a row whose kind is known (and of a group). A group with no row, and a file with no group, stop the build; the computer leaves them out. `version` goes up only when an old reader could not read the file at all.

### SettingsPages()

`SettingsPages() -> (pages: []SettingsPage)`, all in one call, with no app started. Each has `id`, `commit`, `place`, and either `description` or `unusable`: `too_large`, `broken`, `version` or `failed`. The journal says more of an unusable one. An app with no description is not in the list. Name and picture come from `List` and `Art`. Ask again when `List`'s answer is another one. The file is read in the call's own process, its size looked at before anything of it is read, and no link is followed. One call gives at most 900 KiB of descriptions; one that no longer fits is `too_large`.

### The page

`/usr/libexec/rouge-apps/settings-page APP-ID COMMIT`, started by Settings with both pipes.

- **stdin and stdout** are the command's, `/app/bin/settings-page`, as they are. The starter reads and writes nothing on them.
- **stderr** goes to the journal under the app's id, whatever the caller gave. Only when the journal cannot be reached does it stay the caller's.
- **The command** is a file of the app's package that can be run, not a link.
- **The sandbox** is `flatpak run --sandbox` with one folder handed back: the app's `~/apps/<id>/data`, at the path that the app itself sees, as `XDG_DATA_HOME`. No network, no bus, no devices beyond a sandbox's own `/dev`, no window, no dev environments, nothing of `config`, `cache` or the person's folders. Its one socket is Flatpak's, which every sandbox has: the list of trusted certificates, to read. An app keeps no setting outside `data`.
- **The folder** is opened from `~/apps` down with no link followed and no mount crossed, and must be the person's. For an app that never ran, Flatpak makes it first, by a start of the runtime's `/usr/bin/true`, which has 10 seconds and asks the person nothing.
- **It ends** when the page ends. When the starter is killed, every process of the sandbox ends; the last of them may still be ending while a new page starts.
- **One page of an app at a time.** The lock is the kernel's and goes with its holder.
- **An update meanwhile:** a page that runs goes on with its build.

| Exit status before the page runs | |
| --- | --- |
| 64 | wrong words |
| 65 | a start now would take another build: ask `SettingsPages()` again |
| 66 | no description that can be used, or not an app of ours |
| 67 | a page of this app is still open |
| 69 | it could not be started |

A start that fails with 66 or 69 is 65 instead when the build that a start takes changed meanwhile.

Any other status is the page's own, 128 and the signal's number when a signal ended it. A page does not itself end with 64 to 69. When Flatpak has named the sandbox and it then cannot be made, or the command cannot be started, the status is Flatpak's own (1, 126 or 127), not 69.

While a page is open, it is one of the app's open instances to Flatpak, so `List` says that the app is running.

## Kinds of file that apps bring

An app may bring kinds of file of its own, such as a project file, in `export/share/mime/packages`. Nothing compiles them into the computer's database: the image has no `update-mime-database` ([desktop-entries.md](desktop-entries.md)). The service reads them instead, and the desktop and Files ask for them when the system's table does not know a file's name (T3138).

`FileKinds(languages: []string) -> (kinds: []FileKind)`. Each `FileKind` has `app`, `kind`, `extensions` (without the dot) and, where the app gives one, `name`: by language tag, `en` (the comment with no language, or one that says `en` where there is none) and each of `languages` that the app has, under the tag as it was asked. `pt-BR` finds the file's `pt_BR`, and `sr-Latn` its `sr@latin`; no other tag is tried in its place. At most 8 language tags. By app id, then kind. Only the person's own programs may call it. No app is started. Ask again when `List`'s answer is another one.

**Which files.** Of each installed app, the copy that an ordinary start takes (the account's before the image's): `<app id>.xml` and `<app id>.<more>.xml`, the first 8 by name among the first 1,024 names of the folder that are looked at, each a regular file of at most 64 KiB, the folder and each file opened beneath the build's folder with no link followed. Not through the folder of all exports.

**What is read.** `mime-type type=…`, its `glob pattern="*.ext"` and its `comment`. Nothing else: no magic, alias, parent, weight, case flag, icon or `glob-deleteall`. No parent is handed out. A DOCTYPE is passed over; no entity is known but XML's five and numbers. Strangers wrote these files, so they are parsed only by `rouge-apps-names`, which can only read its input and write its output; the service holds what comes back to every rule again. The reader takes at most 512 kinds of a file, and 64 patterns and 128 comments of a kind, and has 2 seconds a file. The entries are looked at first: where they name no kind, nothing is read.

**What is refused**, one kind or one extension at a time, and the rest stays:

1. an extension that a `*.ext` of the system's `/usr/share/mime/globs2` has, in any case of letters. The system's patterns with brackets (`*.[0-9]`) are not among them; that does no harm, as the desktop asks the system's table first;
2. a kind that the system knows as a type or an alias, in any case; `x-scheme-handler/*`, `inode/*`, `multipart/*`, `x-content/*`; a kind that the image's list of defaults gives to no app's entry, as no app opens it by a click; a name that is no media type;
3. a kind that the app's own exported entries do not name in `MimeType=` (entries that are `Hidden`, or no application, name none).

Then: an extension is 1 to 24 of `a-z 0-9 _ - +`, at most 8 a kind; a kind with none left is not given; at most 32 kinds an app; a name is plain text of at most 120 characters. Two apps with one extension or one kind are both given.

A file that cannot be read, or at which the reader fails or takes too long, gives nothing, changes nothing for the others, and is one line in the journal. A link in the place of the folder, or a folder that may not be read, brings nothing of that app. What was read is kept in the service's memory by the build's folder, which names the commit: a build is read once while it is installed (at most 4 MiB and 512 apps are kept; beyond that an app is read again). The list of installed apps is made anew at each call, so an install, update or removal by hand counts at once. Only a reader that could not be started, or a reading that failed in a way that can pass, is tried again at the next call. The whole answer holds at most 900 KiB of kinds: every kind has its place before any has its name, and in a full answer names and then kinds are left out.

## Permissions

`permissions` in `Look` and `access` in `Access` are the same type. This app asks for the network, a window and every device, and gets only the graphics card of the last:

```json
{
  "gets": [
    {"what": {"kind": "share", "name": "network"}, "from": "app", "asked": true},
    {"what": {"kind": "socket", "name": "wayland"}, "from": "app", "asked": true},
    {"what": {"kind": "device", "name": "dri"}, "from": "app", "asked": true},
    {"what": {"kind": "folder", "name": "~/files", "level": "write"}, "from": "image", "asked": false}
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
  - It is what the app has now. While its first start is still to come, what belongs to a word in `asks` is in here too: for `files` that is `home`, `host`, `~/files` and the person's other folders. Do not show that as refused, but as what the person will be asked. A disk that an app names is refused whatever the person answers, and a build that names nothing else of theirs has no `files` in `asks`.
- `what` has a `kind`, a `name`, for some kinds a `level`, and sometimes `only_if`. The interface file lists them. Names are Flatpak's: show one you do not know as it is.

Whole examples, for tests: the `.json` files in [`os/tests/flatpak-would-get/`](../tests/flatpak-would-get/README.md). The image test holds the service to them. Whole answers of every call, its errors too, are in [`os/tests/apps-service-answers/`](../tests/apps-service-answers/README.md); the image test compares the names and types of their fields.

**When there is no answer**, `permissions_missing` or `access_missing` is one of:

| | What it means |
| --- | --- |
| `not-given` | `Look` only: the source does not say what the app asks for |
| `not-readable` | what the app says of itself cannot be read |
| `too-many` | it says more than 64 KiB of itself, or asks for more than 500 things. Of Flathub's 4,224 apps the largest says 25 KiB, and the most demanding asks for 43 |
| `rules-not-readable` | this computer's own rules are missing or broken. It is the computer's fault, not the app's: do not show it as "everything is refused" |
| `answers-not-readable` | `Access` only: what the person allowed this app cannot be read. It is the computer's fault too. Until it can be read, the app starts without what it was allowed |

The lists are whole or not there, never shortened.

**Which folders.** Where the word `files` is about some of the person's folders and not all of them, `Look` and `Access` have `folders`: the list that the first start asks and a yes gives, worked out by the same function of Flatpak's (patch 0023), never by this service. Left out: all of them, or it cannot be told. In `Access` for a program of the person's, a folder that is not there for a start to give says `missing`; `Look` never looks.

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

## Installing, updating, removing

**The system asks no question.** The app is installed when the person presses Install in the store. New permissions are asked when the app starts.

### Jobs

A call that changes something answers at once with a job, `{"job": "18c3d5e7a9b04c10-4"}`. The job goes on when the caller leaves. One runs at a time, in the order they were asked for, the service's own updates after the person's. Up to 20 wait.

- **A person's job does not wait for a download of the service's own.** That one goes back to `waiting`, and begins again after it. Only one that is `installing` goes on to its end.

- **After an answer that was lost, make the same call again.** While its job waits or runs, the answer is that job. Afterwards it is a new job, or an error that says how things are (`AlreadyInstalled`).
- Another call for an app that has a job gives `Busy`: cancel the first one.
- A job's id never comes back, also after a restart.

`Watch()` with `"more": true` answers with the **whole list** each time: at once, at each change, and at least every 10 seconds. An answer that was missed loses nothing. Without `more` it answers once.

```json
{"parameters": {"jobs": [
  {"job": "18c3d5e7a9b04c10-4", "kind": "install", "id": "org.gnome.Maps", "source": "flathub", "by": "person", "step": "downloading", "percent": 41},
  {"job": "18c3d5e7a9b04c10-3", "kind": "update", "id": "org.gimp.GIMP", "source": "flathub", "by": "itself", "step": "done", "changed": true, "restart": true}
], "updates": "on"}, "continues": true}
```

| Field | |
| --- | --- |
| `kind` | `install`, `update`, `update_all` or `remove` |
| `id` | the app. Missing: `many` for `UpdateAll`, `shared` for an update of what several apps need |
| `source` | there exactly when `id` is |
| `by` | who asked: `person`, or `itself` for the service's own updates. More values may come: read one you do not know as `person` |
| `step` | `waiting`, `preparing` (asks the source what is needed), `downloading` (with `percent`, which never goes down unless the job waited again in between), `installing`, `removing`, then `done`, `failed` or `cancelled` |
| `waits_for` | with `preparing`, while another source is asked: its name. Only when the app needs a runtime that is not here, and it is any source but the app's own ([where it comes from](#where-the-runtime-comes-from)). Say that the job waits for that source: one that is silent is passed over for another after five seconds, but when no other has the runtime it holds the job for up to five minutes. `Cancel` ends it at once |
| `changed` | with `done`: whether anything is different now |
| `restart` | with `done`: the app is open with the build from before, its own or that of an extension it declares |
| `error` | with `failed`: one of the [errors](#errors), by its name alone |

- An ended job stays in the list for ten minutes. A part of an `UpdateAll` stays as long as that one runs.
- `Cancel` works until `installing` or `removing`, which are short and need no network. After that: `TooLate`. What a cancelled or failed job had downloaded goes.
- **After a crash or a power cut** an app is the old build or the new one, never half of one. The job is in the list as `failed`, `Interrupted`. When its download was whole, the same call goes on from there, for a day.

### When an open app ends or starts

`Watch` also carries `open_mark`, beside `jobs`: a mark of what is open, of all apps of the account. `List` carries the same, of what its `apps` say. **If `Watch`'s is another one than your `List`'s, call `List` again.** Compare it and never read it: its form is not promised.

- It is of the content, not a counter. So a build that was open for a moment, seen by your `List` and gone again before the service looked, is still told apart. It is the same after a restart of the service. It also tells which builds of the app's own extensions each start took, so that the same build of an app opened again after its web engine was replaced is another mark.
- The service looks once a second, for all watchers together, and only while someone watches. So a change is heard within two seconds, and at most one a second comes of it.
- An app that ends and is started again with the same build changes nothing that `List` says, and may change no mark. The same number of copies of another build does change it.
- `open_mark_missing: "not-known"`: what is open cannot be told. It does not mean that nothing is. Keep what you have.
- While `List` says `open_mark_missing`, its `running: false` and empty `open` mean "not seen", and each app's `restart` is missing as `not-known`.
- What is open is what Flatpak noted of each start. It cannot be told when those notes cannot be read or understood, are not plain files, are longer than 256 KiB, or are of more than 512 starts.
- `restart` also depends on what is installed, and no mark tells of that. A job of the service's own does; an update made with `flatpak` in a terminal is seen at your next `List`.
- A `List` that fails changes nothing either: show what you had as old, never as closed. Call again when `Watch` says another mark, when a new `Watch` begins, or when the person asks.
- A service older than the field leaves out both.

In the framework's reader each mark is a `Given`, a new object with each answer: compare the values, never the objects.

```ts
// now: `openMark` of the last `watch`; seen: of your last `list`.
function isStale(now: Given<string, never>, seen: Given<string, never>): boolean {
  // What is open cannot be told now: keep what you have.
  if (now.kind === "missing") return false;
  // Your `list` had no mark, or has another one.
  return seen.kind === "missing" || seen.value !== now.value;
}
```

Compare the two marks at each word of `watch` and when a `list` comes back, holding back only where your `list` had no mark (then read again only when `watch` says another), and never let an older `list` replace a newer one.

A job's `restart` is what was true when the job ended, and stays. What is true now is `List`'s.

### Install and Update

- **`Install` needs the `commit` that `Look` answered.** If the source has another build by then, nothing is installed and the job ends with `Changed`: look again, and show the person the new one.
- `Update` takes the newest build and names no commit. With nothing newer it ends `done` with `changed: false`. With `installations` it is held to them, as `Remove` is.
- `UpdateAll` makes a job for each app that has something to fetch, and one for what several apps share. Its own row is `downloading` with the share of them that ended, and ends when they have. One that fails has its own row and does not stop the others. To cancel it cancels them.
  - It ends `done` when at least one of them did. When none did and one or more failed, it is `failed` too: with the first of their errors, or with `Offline` if that is one of them.
- An app, its runtime and its extensions come together, what is needed before the app that needs it. If the app, its runtime or its framework fails, nothing is changed after it. Another extension that fails, a translation for one, does not stop the app: the journal names it, and the next update tries again.
- **A first install writes a few settings** into the app's own `config` folder (D446), after the app is in place: the lines of `os/files/flatpak/settings` for this computer's graphics card. Only a file that is not there is written, so a person's own file, and one kept from before a removal, stay as they are. An update writes nothing. A write that fails is a line in the journal.
- **Our apps and the framework** (T427). An app names the step of the framework it was built for, and the framework the steps it serves. They are compared before anything is downloaded, also for the installed apps when an update brings another framework. If they do not fit, the job ends with `NoFramework`, and `too_old` says which has to be made anew: `app`, or `framework` (a later try can help). One that does not say its step yet is not checked.

### Where the runtime comes from

A runtime that an app needs and that is not here comes from **the first source in the [image's order](app-delivery.md#the-order-of-the-sources) that has it**, whatever source the app is from (T3093). So Flatport's is taken before Flathub's, also for an app from Flathub, and Flathub gives what Flatport lacks. What comes with the runtime comes from the same source.

- The sources are asked in that order, the app's own at its place in it: it has answered already. The next is asked when the one before has answered, or after five seconds. So a source that answers within that time is never passed over for a later one.
- A source that is later than that still counts when it answers. **The first that answers with the runtime is taken,** so a slow source can lose to one later in the order. Nobody waits for a silent source when another has the runtime (T1987).
- The app itself comes from the source that was asked for, and so does a part that only it brings. A part that comes with the runtime and that the app declares too, as Blender the graphics part, comes with the runtime: Flatpak alone would take it from the app's source. An installed app or runtime stays with its own source, and is updated from it. There is one copy of a runtime, whatever apps use it.
- While none that answered has it, the call waits for the rest. `NoRuntime` says that all of them answered without it. A silent one ends a `Look` after 28 seconds and a job after five minutes, with `SourceDown` or `Offline`.
- The `flatpak` command takes the same one: the sign-in gives our own source the highest priority in the account and Flatport the next (`xa.prio`).

### Remove

- **It never erases the app's data.** What goes: the program, the runtimes that no other app needs, its permissions, its menu entry, its place among the default apps, and its `cache` and `tmp` folders. What stays: `data`, `config` and state.
- **It takes the whole app, and only as you showed it.** An app can be installed in several branches, stable and beta, and they share one folder of data. `installations` is the complete set: the app's `installation` and that of each of its `others`. If the set that is installed is another one when the job runs, the answer is `Changed` and nothing is removed: read `List`, and ask the person again.
- A call without `installations`, or with an empty list, is `BadRequest`.
- The same call again is safe: for ten minutes it ends `done` with `changed: false`, and after that it gives `NotInstalled`.
- An app that is open goes on until it is closed, with its runtime. It is no longer in `List`. Its `cache` and `tmp` then stay.
- With `in_image: true` the system's copy is back. It uses the same folders and permissions: those stay with it.
- A runtime that the person installed by its name in a terminal stays.

## Video decoding in the store's apps

The settings that a first install writes (D446) are about video. The list is [`os/files/flatpak/settings`](../files/flatpak/settings).

**What a person sees**

- mpv decodes on the graphics card where it knows that to be safe (`hwdec=auto-safe`), on every computer.
- On an Nvidia card, Chromium, Chrome and Brave decode H.264, VP9 and HEVC films on the card. AV1 films are decoded by the processor.
- AV1 is left to the processor because an AV1 film beside one of another format can end the browser's graphics process on these cards. With AV1 left to the processor it did not happen in any try.
- Tried on an Nvidia card with Chromium only. Chrome and Brave were not played: only Chromium's source was read.

**How their own line wins**

- The file is written only where there is none, and never again while it is there: an edit stays, through updates and through a removal and a new install.
- mpv: a later line in `mpv.conf` wins over an earlier one, and the command line wins over the file.
- The browsers: removing a line takes back what it did. `features-=VaapiOnNvidiaGPUs`, or "Hardware video decode: disabled" in `chrome://flags`, puts all video on the processor.
- A person who deletes the whole file gets it again only by removing the app and installing it anew.

**When a browser's version moves**

A newer browser can drop either line without a word. Nothing in the build sees it: the image has no browser and the test machines have no Nvidia card. So it is looked at by hand, once a week with the weekly review, on a computer with an Nvidia card, in each of the three browsers installed from the store:

1. `chrome://gpu`, "Driver Bug Workarounds": `disable_accelerated_av1_decode` is listed.
2. `chrome://gpu`, "Video Acceleration Information": H.264, VP9 and HEVC are among the decode profiles, and no AV1 is.
3. Play an AV1 film and an H.264 film, and look in `chrome://media-internals`: the AV1 film's decoder is `Dav1dVideoDecoder`, the other's is `VaapiVideoDecoder`.

These three were read in Chromium's source; the trial itself asked the browser which decoder it used, and did not open these pages.

## Updates by themselves

They are on unless the person turns them off. The service asks the sources once a day and updates what has something to fetch, also while the App Store is closed, and not over a connection that is known to cost. The jobs have `by: "itself"`.

**They stay out of the way** (D540). An app that is not open is updated at once. One that is open waits until it is closed, or until nobody uses the computer: the login service's `IdleHint` of the person's sessions says so. What apps share waits the same way while an open app uses a part of it.

- The service looks once a minute while something waits, so an app's update begins within a minute of its closing. The wait outlives the service: it goes on after the next sign-in.
- There is no time after which an app is updated regardless. **Until the desktop reports that nobody is there, an app that is never closed is updated when it is closed or at the person's own request.**
- `Update` and `UpdateAll` that the person asks for are made at once, open or not.
- An app that waits has no job and no word of its own: `List` says of it, as of any, that it has `update` and is `running`.
- An app that is opened while its update downloads is updated all the same, and goes on with its old build until it is started again.

**Sleep waits for them, on the charger.** The computer sleeps two minutes after nobody uses it (D430), and that is when an open app's update begins. While a job with `by: "itself"` runs, the service holds off the idle sleep, so long as the computer is not on battery.

- For five minutes at most, and once each time nobody is there.
- Never after a wake until somebody has been there: the computer then sleeps two minutes after it, always. After a start of the service, the same.
- Only the sleep that comes by itself waits. The lid, the power button and Suspend do as ever.
- A service that dies leaves no hold.

**One that was cut runs again.** A job with `by: "itself"` that fails because there is no network, or because the computer slept meanwhile, waits like one of an open app, and runs again when it is free, ten minutes of being awake later at the earliest. Any other failure leaves it to the next day's round.

```
→ {"method": "com.rougeos.Apps.SetUpdates", "parameters": {"on": false}}
← {"parameters": {"updates": "off"}}
```

For whoever draws the switch, there are three states:

| | How you know | What to show |
| --- | --- | --- |
| **asked for** | `SetUpdates` has not answered | the switch as pressed, marked as not settled |
| **holds now** | an answer has `updates`: `on` or `off` | that value, **not the one that was pressed**. It was saved, then read back |
| **not known** | `updates_missing` is there | no value, and the reason |

- `updates_missing` is `not-readable`: what was saved cannot be read. No updates are made until it is set again, because the person may have turned them off. The store shows it too, with the switch's place in Settings.
- Turning them off cancels the jobs that are the service's own, `by: "itself"`: those that wait and the one that downloads. One that is being put in place goes on to its end. A job that the person asked for as well is theirs, `by: "person"`, and is not touched.
- `SetUpdates` that fails gives an error, and the old value holds. If no answer came within 30 seconds, it is not known which one holds.
- **To be sure after that, open a new `Watch` and believe its first answer.** It is the state at that moment, read under the same lock as every write. No write is begun for a caller that has left.
- `Watch` has the same field beside `jobs`, so that a second window sees a change.

## Errors

All are `com.rougeos.Apps.<name>`, with empty parameters. The details are in the journal (`journalctl --user -u rouge-apps`).

| Error | From | What it means | What to show |
| --- | --- | --- | --- |
| `Offline` | Look, Refresh, a job | the machine has no network | that, and the catalogue it has |
| `SourceDown` | Look, Refresh, a job | there is a network, but a source does not answer, or not with what it should | "try again later"; after a `Refresh` also the source's title |
| `BadSignature` | Look, Refresh, a job | the source's list is not signed as it must be. Nothing was taken | that the source cannot be trusted now |
| `UnknownSource` | Look, Refresh, Install, Update, Text, Art | not one of `List`'s `sources` | |
| `SourceOff` | Look, Refresh, Install, Update | turned off or removed in this account | |
| `UnknownApp` | Look, Access, About, an install's job | Look, Install: the source has no such app for this kind of machine. Access, About: the app is not installed | |
| `InImage` | Look, Install, Update, Remove | the system carries the app, whichever copy runs. It is never installed anew: a newer build is an update, and `List` says if there is one. Update, Remove: the account has no copy of its own | |
| `NoCatalogue` | Refresh | the source answers, but publishes no catalogue. `Look` still works for its apps, without a name | |
| `NoRoom` | Refresh, SetUpdates, a job | the disk is full | |
| `Reserved` | Install, a job | the id is kept for the system's own apps; from a job, also that of a part the app would bring | |
| `AlreadyInstalled` | Install | from this source | |
| `OtherSource` | Install | installed from another source | "remove it first" |
| `NotInstalled` | Update, Remove | the account does not have the app | |
| `Changed` | Install, Update, Remove | Install: the source has another build now. Update, Remove: what is installed is not what `installations` says | the new state, and ask again |
| `Busy` | what makes a job, Watch, Text, Art; all, for Software | another job is there for this app, or too many wait. The others: as many are open as may be | |
| `UnknownJob`, `TooLate` | Cancel | no such job; it is over, or puts the app in place | |
| `NoRuntime` | an install's job | no source here has the runtime it needs | |
| `NoFramework` | a job | the app and the framework do not fit | what `too_old` says |
| `Interrupted` | a job | the service or the computer stopped before it was done | "try again" |
| `BadRequest` | all | the call is not written as above, or `id` is not an app's id | a fault of the caller |
| `NotAllowed` | all | the caller is neither the person's own program nor Software, or Software may not make this call | |
| `Failed` | all | anything else | "something went wrong" |

For `Look` and for a job, `Offline`, `SourceDown` and `BadSignature` can also be about another source than the app's own. Both ask other sources only when the app needs a runtime that is not here. The error does not say which source it was; the journal does, and a job says while it lasts which one it `waits_for`. So after a `Look` or a job, do not name the app's source in what you show.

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

- Erasing the data that a removed app left, and a list of such data (T516, stage D).
- A download that is checked again when it is taken over (T1241): [the plan](apps-download.md).
