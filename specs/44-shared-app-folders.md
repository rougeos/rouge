# 44. A folder that the apps of one maker share

**Status: a proposal (T2667, 2026-12-29). Nothing here is decided. The owner's choice is Q404.**

Each app has a folder of its own that no other app sees (`~/apps/<id>/`, [the folders of an app](../os/docs/apps.md#the-folders-of-an-app)). Some makers sell a suite: a writer, a spreadsheet and a presentation app that keep one set of settings, templates and add-ons between them. In separate sandboxes each of them starts with its own. Today the ways out are a hole into the person's files, or one large app that holds all of them.

The owner asked for something like Apple's App Groups: a private folder that belongs to the suite.

## 1. What others do

- **Apple.** An app names its groups in its signed rights. On the Mac a group's name starts with the maker's team number, which Apple gives out and which is in the app's signature. Since macOS 15 a program from outside the group is stopped and the person is asked.
- **Flatpak.** There is no such thing. An app can ask for a folder of another app by its path, but nothing checks that they belong together. We found no proposal for it either.

Apple can do this because every app carries its maker's signature. A Flatpak does not: the source signs, not the maker. Flathub signs all its apps with one key. So who made an app has to come from somewhere else.

## 2. The choices

### 2.1 Who says that two apps belong together

| | Way | For | Against |
| --- | --- | --- | --- |
| A | **The source's word on the maker.** Two apps belong together when they come from the same source and it confirmed the same maker | We already read it for the first dialog: Flathub gives the website or account it checked. Its word is signed with the catalogue, and an app cannot write it itself. No list to keep | On Flathub, suites whose maker never confirmed them are left out |
| B | The beginning of the id (`com.example.*`) | Simple | An id proves nothing by itself. Many apps under a company's name are packaged by somebody else, and a source that a person adds can use any name |
| C | A signature of the maker's own | The strongest | No maker signs Flatpaks today, and Flathub has no place for it |
| D | A list in the system image | We look at each suite | Each suite waits for us and for a system update |

**Proposed: A.** Only sources that the image itself confirms count (Rouge's, Flatport, Flathub; [D459](../decisions/D459-three-sources-of-apps-in-one-order.md)).

- **Flathub:** both apps are confirmed by the same website, or the same account.
- **Flatport and Rouge's own source:** the people who package there say which apps are a suite, in the catalogue that the source signs. This also covers suites whose maker does not publish on Linux.
- **Any other source, a file from the web, an app that nobody confirmed:** no shared folder. The app runs as it does today.

### 2.2 How the apps find the folder

| | Way | For | Against |
| --- | --- | --- | --- |
| A | **Put in place by the package.** The package says which folder of the app is the shared one, say `config/example-core`. The app finds it where it always looked | Works with apps as they are | The packager must know which folder, and that the apps bear to share it |
| B | Only by name: a variable gives the path, as Apple's call does | Nothing is guessed | No existing app uses it. Each needs a change by its maker |
| C | One data folder for the whole suite | Nothing to say | Apps overwrite each other's files, and one app's removal or restore touches all |

**Proposed: A, with B beside it** for apps that are written for it.

### 2.3 What the person sees

**Proposed:** no question of its own. Software and Settings say "Shares a folder with Example Sheets and Example Slides", before the install too, and the first dialog has the same line. A switch in Settings takes an app out.

The line matters. **Apps that share a folder are, for privacy, one app:** what one of them may read, it can hand to another that may use the network. That is no worse than one large app with all their permissions, which is the other way to ship a suite.

## 3. The design, if 2 is accepted

### 3.1 The folder

- `~/apps/.groups/<group>/`, with `data/` (in history and backups) and `cache/` (in neither), as an app has. It is in the person's encrypted folder, one for each account.
- `<group>` is made from the source, the confirmed maker and a short name that the package gives. An app cannot name another maker's group: the first two parts are not its to write. The same suite from two sources has two folders.
- An app is in one group at most.
- The package asks in its own metadata, in a section that Flatpak elsewhere passes over, as it does for the reasons it gives (`[X-Sandbox-Permissions]`):

```ini
[X-Rouge-Group]
name=suite
folders=config/example-core;data/example-templates
```

### 3.2 At a start

- The apps service writes down the group when it installs or updates the app, from the signed catalogue. The start reads that record and never asks the network.
- Our Flatpak mounts `data/config/example-core` of the group over `config/example-core` of the app. The rest of the group's folder is at a fixed place, whose path is in `ROUGE_GROUP_DIR`.
- **Folders only, not single files.** Programs save by writing a new file and renaming it over the old one, which does not work on a file that is mounted by itself.
- **Files only.** The apps cannot see each other's windows, memory or processes, or send each other messages through this.
- **What the app already had there.** Into an empty group the first app's files move. A later app's own files are kept beside, under `<name>.set-aside`, as with other folders that we mount.
- **A copy started shut off** (`--sandbox`) does not get the folder.

### 3.3 When things change

| Case | What happens |
| --- | --- |
| One app of the suite is removed | The folder stays |
| The last one is removed | The folder stays, as an app's own data does now. "Delete its data" in Settings then offers it as well, and only then |
| The maker's confirmation goes, or changes to another maker | At its next update the app no longer gets the folder, and the person is told. The files stay |
| An app is restored to an earlier day | Its own folder only. The shared one is offered as a step of its own, with the names of the apps it touches |
| Before an update of one of them | The snapshot takes the shared folder in |
| Room | No limit, as an app has none. Settings shows it as a line of its own under the suite |

### 3.4 What it does not protect from

- **A fault in one app of the suite** can damage the shared files of all of them. History brings them back.
- **Apps that were never meant to share.** Two that write the same settings file at once can lose changes. The package's maker has to try it; we try each suite that Flatport ships.
- **A maker whose website or account is taken over** can publish an app that joins the group. The person still has to install it, and Flathub's confirmation is then wrong for every use of it.

### 3.5 The first suite

Flatport's coordinator looked at the first one it would ship, four office apps with one set of settings (2026-12-29). Two whole folders are shared, `config/helion-core` and `data/helion-core`, and each app's other folders stay its own. Every file is saved by writing a new one and renaming it, inside the shared folder, which works there. There is no database and no lock file. Not tried yet: two of the apps that change the same settings file at the same time, where the later one can undo the earlier one's change.

Flatport's catalogue can say which apps are a suite in a value that only Flatport writes (`FlatPort::suite`), since it takes such values out of what an app brings.

## 4. Order of building

1. The record in the apps service: the group of an app, from the catalogue. With tests for a stranger that uses the name, an app that is not confirmed, and a confirmation that goes.
2. The mount in our Flatpak, and its place in the permission ceiling. Two outside reviews before it lands, since this is a border between apps.
3. Removal, history, backup and restore.
4. The lines in Software, Settings and the first dialog (Apps and Kit).
5. Flatport's catalogue says which apps are a suite, and the first suite is tried whole.
