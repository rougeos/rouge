# Delivering our apps

How an app of ours reaches a machine apart from the OS image (task T245; decisions D402 and D406). Nothing is published yet, and no real key exists: this describes what is built and tested, and what a first publication still needs.

In short:

- An app runs on the **stock Freedesktop Platform**. It carries its own bundle and nothing else.
- The app framework is **one Flatpak extension**, which every app declares and which is on the machine once.
- Both come from **our own source**, in Flatpak's native format (an ostree repository), as plain files.
- The keys a machine trusts are **in the OS image only** (`/usr/share/ostree/trusted.gpg.d`), never in an account. So changing a key is an OS update.

## The image's own installation

Apps that come with the system, sandboxed (D191, task T515). In the TEST/dev image only, as long as the framework is.

- **Where:** `/usr/share/rouge/flatpak/core`, which `/etc/flatpak/installations.d/rouge.conf` names "rouge" (`flatpak list` shows it in its column "installation"). Read-only with the rest of `/usr`, verified with it, and replaced by an update of the OS. A person cannot remove an app from it.
- **What:** freedesktop-sdk's Platform, its translations and graphics drivers, built from our own pin, our framework's extension, Software (`com.rougeos.Store`, [below](#software)), Notes (`com.rougeos.Notes`, [below](#notes)), Terminal (`com.rougeos.Terminal`, [below](#terminal)), Preview (`com.rougeos.Preview`, [below](#preview)), Cosmos (`com.rougeos.Cosmos`, [below](#cosmos)) with the web engine's extension, and `com.rougeos.TestSample`. Its one source is switched off: nothing in it asks the network.
- **How:** `os/elements/delivery/core.bst` installs them with the image's Flatpak, offline, from a repository it makes (`os/files/delivery/core/make-installation`). It is a script element, so that the installation can be made at its own path in the sandbox: our Flatpak puts an app under one of our ids there and nowhere else, and refuses everything without the list of those ids (`rouge/flatpak-config.bst`). The repository's second copy of the file contents is left out; apps start from the deployed files.
- **Once on disk and once in the download:** the image step makes each of its files that is identical to one elsewhere in `/usr` a hard link to it (`os/files/oci/link-identical.py --only`), and gives its folders the time 0, as Flatpak does, so that the caches in the Platform hold.
- **Rights:** an app is in it only when each line of its metadata is in its list under `os/files/delivery/core/rights`, under the same group. A new line, or a new app, stops the build; the element tries that itself with one line added. A new right is a change to that list, to be read as one. Our own sections are listed word by word too, also where one gives no right (`[X-Rouge] follows-shortcut-key`): an unknown word there stops the build.
- **Tests:** G34 (the installation is there and the app starts from it), G7 (Software opens from the launcher and shows a catalogue; Notes opens from it, and words typed into a note are there when it is opened again; Terminal shows that there is no environment, then opens a shell in one that is made for the test, and another app does not get its socket; Preview draws a picture and a PDF and cannot change them), U1 (still there after an update). DL1 to DL5 install from their own source with a stand-in Platform, and hide this installation from Flatpak meanwhile.

## What a build makes

Five elements in `os/elements/delivery/`. No image depends on them, and `os/files/product-absent` makes the build fail if a product image ever did.

| Element | What it holds |
| --- | --- |
| `framework.bst` | the extension `com.rougeos.Platform.Kit`: Node, libcares, the native module, its fonts and word lists, the framework's launcher, the picture helper with its decoders, their licences, and a small start script |
| `test-app.bst` | a TEST app, `com.rougeos.TestSample`: what the framework's `create` command makes from its template, with the catalog reader as its helper (T2068) |
| `files-trial.bst` | Files of the same commit under a trial's id, `org.example.FilesTrial`, as `kit-react package --id` makes it for anyone. For test DL5 only |
| `app-store.bst` | Software, `com.rougeos.Store`, built as the TEST app is (T2397): [below](#software) |
| `app-store-catalog-reader.bst` | Software's catalog reader, the one compiled program its app's package carries (T2068): [below](#an-apps-own-compiled-program) |
| `repo.bst` | the framework, Software and the TEST app in one repository, `/repo`, and the trial in another, `/tests`, so that it is never in what is published. **Not signed**: signing is never part of a build |

The framework's files are the image's own, copied from the same artifacts and compared after the copy. libcares is there because Node links it and the stock Platform does not have it. Every other library Node, the module and the picture helper link must be in the list `os/files/delivery/platform-libraries`, or be linked by one that is: a new one stops the build, since an app would not start.

**Pictures and PDF pages** (T1017, T2647). The helper is at `/app/lib/kit/libexec/rouge/picture-helper` as an app sees it, with `picture-decoders/` and `poppler/` beside it. The framework's one call for pictures starts it there, in a sandbox that Flatpak's portal makes for the one file ([picture-helper.md](picture-helper.md)). The helper with the decoders of pictures adds 1,850,496 bytes to the extension on x86_64 and 1,872,136 on arm64 (the build of base run 51810335045), of an extension whose files are 139.6 MB and 131.3 MB.

**PDF** needs Poppler, which the stock Platform does not have. `delivery/poppler.bst` puts freedesktop-sdk's own `pdfinfo`, `pdftoppm` and `libpoppler` into `files/libexec/rouge/poppler/` (`bin`, `lib`, `licenses`, `NOTICE`); with `page` they add 5,709,374 bytes installed (2,180,226 compressed) on arm64, measured the same way on the two elements' files, and 6,133,222 (2,378,742) on x86_64 (the files' sizes summed, and the compressed objects of a Flatpak repository). The other libraries they link are in the Platform (`os/files/delivery/poppler-libraries`, checked at each build). Poppler is GPL-2.0 or GPL-3.0 and the framework is not: the two are programs of their own that `page` starts with a library path of their own, nothing else may link `libpoppler` (the build fails), and publishing the extension means offering Poppler's source with it: the NOTICE names the version and the address.

`framework.json`, beside the extension, holds the names an app's packaging needs: `extension`, `branch`, `platform`, `directory`, `libraries`, `start`, `app_branch`. They are written there once.

### The extension's branch

`<first 12 digits of the framework's commit>-<platform's branch>`, for example `aaa818afd4dc-26.08`. The elements read both from the framework they are built with.

**This is only good until the framework's interface has a number of its own (T427), and that number is a condition of the first real publication.** With the commit in the name, every change of the framework is another branch, so every app has to be built again to use it, and a machine keeps one framework for each branch its apps name. That is not what D402 is for: one framework, updated once for all apps. With a number, a framework release that keeps the interface updates the branch in place.

### The steps of the interface

The framework's metadata ends with a group of ours, which Flatpak gives no meaning (T1183):

```
[Rouge Framework]
serves=1.0-1.0
```

It is what the framework's own command prints on the commit the extension is built from, so `framework.bst` has that source too. An app's metadata says in the same group which step it `needs`; `kit-react package` writes it. Both come with the source's list of contents, so an installer can compare them before it downloads anything (`kit/docs/interface-number.md`, "Before the download"). DL1 reads them so, and fails while an app in the source declares the framework and does not say what it needs: only when none is left may the apps service refuse such an app.

### When they are built

In the image job of a base run, with the image. When all three are built they take 33 s of build time on x86_64 and 21 s on aarch64 (base run 51271050809), and checking the repository out and packing it takes 3 to 4 s in every run. The repository is kept in the cache of our elements, so a run that changes neither the framework's pin nor these files does not build them again.

## The source in an account

The image will describe our source in `/usr/share/rouge/flatpak/sources/<name>.source`, two lines and no key:

```
url=https://…
title=…
```

The folder is empty today: the source has no address. At each sign-in, `rouge-flatpak-remotes` reads it and makes sure the account's source is:

- checked, with `gpg-verify` and `gpg-verify-summary` both on;
- at the image's address, which a list of contents cannot move (`url-is-set`);
- without a key file of its own in the account, and without a `gpgkeypath`. A key file there would be used **instead of** the image's folder.

Anything else is put right in one replacement of the configuration file. If it still cannot be read as checked, the source is removed: better no source than one that is not checked. A source the person disabled stays disabled.

It is written with `ostree remote add --force` and not with `flatpak remote-add`, for two reasons found in Flatpak's source:

- a `.flatpakrepo` file with no `GPGKey` is added with the checks **off**;
- from an address, Flatpak writes the address first and the checks after. A crash between the two leaves a source that is not checked.

Of Flathub only the key is kept: [below](#the-key-of-a-source-that-the-image-does-not-keep). A `.flatpakrepo` file with no key is now refused. Flatport is one that the image keeps: [below](#someone-elses-source-that-the-image-keeps).

**What this does not do.** The configuration is the account's own file. A program that runs as the person, outside a sandbox, can turn the checks off until the next sign-in.

## The order of the sources

A new computer knows three sources: ours, Flatport, Flathub, preferred in that order where several have the same app (D459). The order is written once, in `/usr/share/rouge/flatpak/order` ([os/files/flatpak/order](../files/flatpak/order)): one name a line, the first is the one to prefer. `rouge-apps` gives them so in `List`, and no program keeps an order of its own.

- A line may say `confirmed`: every app of that source counts as confirmed (D443). It holds for the source and is never read from an app.
- A line may say `apps-only`: such a source gives its own apps and what belongs to them. It gives no app the runtime that it runs on, and nothing that another source's apps would use. Flatport is one; the runtimes of its apps come from Flathub. `rouge-apps` holds to it at every install and update ([apps-service.md](apps-service.md#a-source-that-gives-apps-only)). The sign-in switches the source off for runtimes in Flatpak itself (`xa.nodeps`), so the `flatpak` command does not look for an app's runtime there either.
- A source without a line comes after the others. Ours is in the list already, though it has no address yet.
- **With a fault in the file no source of someone else's is used**: when it is not there or cannot be read, has another first line, a word that is neither of the two, or a name twice. What it says of the others is then not known. `rouge-apps` names none of them, and the sign-in adds and changes none. The build refuses such a file.
- An installed app stays with its source, at every update. The order is for an install.
- None of them can offer an app under our own ids ([apps.md](apps.md)).

## Someone else's source that the image keeps

A source of someone else's whose keys the image also has as a file, `/usr/share/rouge/flatpak/keys/<name>.gpg`, is the image's in every account, as ours is: its address and its keys (T1600). Flatport is one. The build makes that file from the `GPGKey` line of the source's own `.flatpakrepo`, so its keys are written in one place.

At each sign-in `rouge-flatpak-remotes` compares the account's entry and key file with the image's. When something differs:

1. the list and the catalogue that came under the old entry are put away, and are asked for anew;
2. the account's key file is replaced by the image's, whole, never added to;
3. the entry is written anew, whole; a source that the person switched off stays off.

**A collection name.** When the source's `.flatpakrepo` has a `CollectionID=` line, the account's entry has that name too (`collection-id`), and an account from before gets it at the sign-in like any other field; `rouge-apps` compares it before each use. Flatpak then takes only builds that were published under the name: each app, runtime and part of one says in its signed commit which collection it was made for, and one made for none or for another is refused (`BadSignature` from the apps' service). Both signatures, the builds' and the list's, are required as before. Flatport is `org.flatport.Stable` (T3073).

- An installed app keeps its source and updates as soon as the source offers a newer build, which is published under the name.
- A build that was installed before the account had the name cannot get more of itself (a language, say) until it has been updated.
- The image before leaves the name in the account's entry, as it does not look at it. So after a way back, builds are still held to it.

A sign-in that is cut in between is made good by the next one. If the keys cannot be written, the entry stays as it was, and `rouge-apps` makes no use of the source.

**A name that the image gives to such a source is the image's.** If an account has a source of the person's own under it, that entry becomes the image's at the next sign-in. Think of it when you choose the name of the next one.

So **a system update replaces or withdraws any of its keys, also all of them at once**, in accounts that exist already: also one that nobody was signed in to during the update, and one that has the source switched off. `rouge-apps` compares the key file too, before each use. Between the start of the new image and the sign-in's step it makes no use of the source.

**Its keys are never ours, and ours never its.**

- Ours are the image's folder `/usr/share/ostree/trusted.gpg.d`. Its keys are not put there, so they sign nothing of ours.
- ostree leaves that folder out for a source that has a key file of its own in the account. That is why the keys are a file there, and not a path in the entry (`gpgkeypath`): beside a path, the folder counts as well, and our keys would be good for its list.

**Changing its keys.** The maker signs the list and the newest commit of everything it publishes with the new keys, and with the old ones for as long as computers may still have the image from before. A computer with the old image refuses what only a new key has signed, and one with the new image what only an old one has. An empty `GPGKey` withdraws them all: the image then no longer has this source. `rouge-apps` does not name it in `List`, nothing of it is taken any more, and what is installed stays.

## The key of a source that the image does not keep

Flathub is the person's to set: its entry is written once, when the account gets the source, and never again. Its key is the image's (T2343). At each sign-in `rouge-flatpak-remotes` compares the keys of the account's `flathub.trustedkeys.gpg` with the `GPGKey` line of the image's `flathub.flatpakrepo`: each key, whether it is revoked or ended, until when, and what it may do. When they differ, the list and the catalogue of the source are put away and the key file is replaced, whole.

- **So a system update replaces, extends or withdraws Flathub's key** in accounts that exist. An empty `GPGKey` line withdraws it: the source then accepts nothing, and what is installed stays.
- **A mirror stays.** The address, a filter, a subset, the priority and the switch are not looked at. The key is put right at a mirror's address too: a true mirror serves Flathub's own signatures, so it needs that key, and a key that is withdrawn must not stay trusted there.
- A mirror that signs with a key of its own belongs under another name. Under `flathub` its key is replaced at each sign-in.
- A file that is missing or damaged is written again. An image file that cannot be read changes nothing.
- An account whose key is the image's is left as it is, though the bytes differ: ostree adds notes of its own to a key that it writes.
- Changing the address of Flathub in the image reaches new accounts only.

**When to act.** A build fails 60 days before the image's key ends, and every build prints the last day for the new one (`os/tools/key-days`). Flathub's present key ends on 2027-06-14, so the new one has to be in an image before 2027-04-15 (T1172). A computer that has not taken that image by 2027-06-14 gets nothing new from Flathub until it does.

## What our apps see of the person's folder

Every sandboxed app gets `~/files`, by an override for all apps in the image (`os/elements/rouge/flatpak-config.bst`; D26). An app of ours that needs none does not: its id is a line of `os/files/flatpak/no-folders.list`, and the image then carries an override of its own for it, which takes the folder away (T701). It keeps [its own six folders](apps.md#the-folders-of-an-installed-app) in `~/apps/<id>/` (T756), and reads the documents it is given.

- Flatpak applies the system's override for one app after the one for all, and the person's own after both. So the person can still give the app a folder.
- A file opened through the app's menu entry comes through the document portal: the app reads that file and sees nothing beside it. It may also **write** to it: Flatpak asks for both when an entry forwards a file, except for an app whose package carries the tag `opens-read-only`, which gets reading alone (D239; our patch 0025, T3003).
- The list holds the TEST app. `com.rougeos.Preview` joins it with its first package.

## Publishing a version

`os/tools/app-publish` does it, into folders on the machine it runs on. No workflow calls it.

You need three things: the built repository, **the whole published repository as the last publication left it** (the state), and the two signing keys. The state is needed because clients update from what it holds, and its list of contents replaces the one before: starting from an empty folder would drop every other app.

```sh
app-publish sign BUILT STATE --key FINGERPRINT --key FINGERPRINT \
    --release com.rougeos.Name=1.2.0                               # --new for the very first
app-publish upload STATE SERVED
app-publish clean STATE SERVED                                      # later: see 6
```

1. **One at a time.** Each command holds a lock on the state, and fails if another has it. The lock is a file, so it only holds on one machine: publications from a workflow need that workflow's own (one concurrency group, never cancelled).
2. **The state is checked first**: every object against its name, and the list and the commits against our keys. A damaged one, or one we did not sign, stops the publication. So does a list that carries a key or another address (`gpg-keys`, `redirect-url`): Flatpak would take them into every account, in the place of the image's (D406). `upload` checks that too.
3. **Each app gets its catalogue entry** ([below](#what-a-store-reads)). One app that cannot have one stops the publication before anything is added.
4. **Signed twice.** Each app and extension is committed again on top of its last version, with the time of now, and signed with both keys. The newest commit of everything already published gets the signatures it lacks too: a new key must also cover an app that has not changed for months. Then come deltas, the list of contents, and pruning (the newest commit and the three before it stay). At the end the result is read as a machine that trusts only one of the keys would, once for each key.
5. **Uploaded with the list last.** Objects, deltas and signatures first, then the list, and `summary.idx` last of all: it is the one file that turns clients to the new version. Until then they see the version before, whole.
6. **Cleaned later.** `upload` deletes nothing, for the machines in the middle of a download. `clean` removes what the state no longer holds; run it once those downloads are over, for example just before the next publication.

If `sign` is interrupted, run it again: nothing has been uploaded.

### Rolling back

Publish the older build again: `sign` with the older `BUILT`, then `upload`, with `--release` naming its version. It becomes a new commit with the older files and the time of now. Putting the older commit back would not do, because Flatpak refuses an update older than what is installed.

With branches named by commit, an app's older build may name an older framework: that branch must still be in the state. `app-publish` never removes a branch.

### Changing a key

1. An OS update brings the new public key; both are trusted.
2. Publications are signed with both, or with the new one and the next.
3. An OS update removes the old key. From then on, something signed only with it is refused.

A refused signature is quiet: `flatpak update` says there is nothing to do and exits 0. A machine that has not taken the OS update of step 1 sees no updates once the old key is no longer used, so leave time between the steps.

## What a store reads

Flatpak makes a source's catalogue (`appstream2/ARCH`) from two things in each app's commit, under `files/share/app-info`: a compressed entry, `xmls/<id>.xml.gz`, and PNG icons of 64 and 128 pixels, `icons/flatpak/<size>/<id>.png`. A client fetches it with `flatpak update --appstream`. `os/tools/app-catalogue` writes both when the app is built, and publishing adds the release:

- **When the app is built** (`app-catalogue pack`, in the app's element, after `kit-react package`): the icons, which follow from the app's SVG alone, and the entry, from its metainfo, with the two icons' names and no release. The renderer is `rsvg-convert`, from freedesktop-sdk's `librsvg`, so its version is pinned with everything else. Our elements add it to no image; the image already has it, as part of that same `librsvg`. Flatpak takes an installed app's name from this entry, so the apps in the image's own installation have their names too; its build stops at an app without one (`files/delivery/core/check-rights.py`, task T2851). They have no version there: a release is said at publishing.
- **When it is published** (`app-catalogue entry`, run by `app-publish`). A build has no date and no release, so that the same source gives the same files. Publishing writes the same entry again, with one `<release>` added: `--release`'s version and the day it was first published. Without `--release` the version published last stands, with its day. The same input gives the same bytes, so an app that did not change gets no new commit.

**Publishing refuses**, each in one sentence: an app with no metainfo or no icon; an icon that is not square, or a PNG not of its size; an icon that names a file or an address outside itself, or declares a document type; a metainfo whose `<id>` is not the app's; an app new to the source with no `--release`.

**An SVG is untrusted input** once the app is another author's. Who reads it:

- `rsvg-convert`, at build time, in BuildStream's sandbox (no network, only the build's inputs). It is given the drawing on its standard input, with no folder, so it loads no file. Another author's app must be built in such a sandbox too.
- Publishing reads it as XML only (Python's parser, document types refused) and draws nothing. Of the PNGs it reads the size, and decodes nothing. Both are decoded later, on people's machines.
- Flatpak's export, in `repo.bst`, checks that the SVG loads, in the build's sandbox.

**For whoever writes the store:**

- An app id that begins another author's id (`com.x.App`, `com.x.App.Extra`) may own bus names under it: refuse one unless both are the same author's (T661).
- When a source's list is signed only with a withdrawn key, `flatpak update` warns, says "Nothing to update" and ends with 0: check that the list was accepted, and say "could not check for updates", not "up to date". The updater too.

## The tests

DL1 to DL5, in the integrity group `memory` (`os/tests/integrity.py`, `os/tests/app-delivery-guest.py`). CI runs them on x86_64; on arm64 they run on a Mac, with `os/tools/mac-vm test-delivery` ([mac-vm.md](mac-vm.md)). The image is not changed for them: the two empty folders are stood in for with bind mounts, and the keys are made in the machine.

| Test | What it shows |
| --- | --- |
| DL1 | sign-in adds the source, checked and with no key; its list says which steps the framework serves and that each app needs one of them; the TEST app, the framework and the platform install from it; the app's window opens in the session; from inside it, the framework's picture helper is found, reads a JPEG and a PNG, and refuses when it is started without a sandbox of its own; started to show the framework's terminal control, what the keyboard types reaches a real program in its sandbox and the program's answer fills the screen red (T2811; `os/files/delivery/terminal-check.tsx`); started to show the framework's terminal control, what the keyboard types reaches a real program in its sandbox and the program's answer fills the screen red (T2811; `os/files/delivery/terminal-check.tsx`); its command started again while it is open ends well, and its one window stays; the image's Flatpak fetches the source's catalogue and finds the app's name, description, release and both icons |
| DL2 | an update signed with a new key is taken while both are trusted; one signed with a withdrawn key is refused; a rollback is taken; the same build published again is the same commit; `app-publish` refuses a metainfo with another app's id, a second publication at the same time, a single signature, and a list with a key or another address in it |
| DL3 | seven ways the source can be wrong are each put right; the script killed at 24 moments, spread over its own measured run, never leaves it unchecked; the account holds no key but Flathub's |
| DL4 | the TEST app does not see `~/files` and keeps its own six folders; an ordinary app has the same six and still reads and writes `~/files`; a file opened through the TEST app's entry is readable, its neighbour is not there |
| DL5 | Files under a trial's id installs beside the image's Files; both show the person's folder; as a window of each is opened, closed and, after both were ended, opened again, only that app's own saved windows change, in its own folder |

The platform in these tests is a **stand-in** made from the machine's own libraries, under the stock platform's name. It proves the delivery, not that the stock platform has everything an app needs. The program that asks the portal for the picture helper, `flatpak-spawn`, is the stock platform's own, as the image does not have it.

### On the stock Platform

`--stock-platform` runs the same tests with the stock Freedesktop Platform from Flathub in place of the stand-in, installed for the account from the source the image has, its signature checked. It is a download of several hundred MB, so CI never uses it. It adds the checks of `os/tests/stock-platform.py` to DL1, and to DL5 a look at Files' trial with a picture.

```sh
os/tools/mac-vm test-delivery RUN_ID --stock-platform   # arm64, in a VM of its own
lab/stock-platform.sh RUN_ID                            # a machine with our image, over SSH (DL1 and the trial)
```

The second is for the x86_64 test PC. Its header says what it does to the machine: it leaves nothing there.

Seen on arm64 on 2026-12-25, with the image and app repository of base run 51810335045, Platform 26.08 (freedesktop-sdk-26.08.6, Flathub's commit `c7ee145b703a`, 770.7 MB installed). DL1 to DL5 all pass on it in a VM, and the second command's checks pass against a running VM:

- the TEST app installs from our source and the Platform from Flathub with it, and its window opens. With the Platform come its graphics drivers (`GL.default`, twice 461 MB as listed), its translations and `codecs-extra`; the account's Flatpak folder then takes 1.4 GB;
- every library that Node, the module, the picture helper, its decoders and the Platform's picture loaders link is in the Platform, but libcares, which the extension carries. So is every library the running app has loaded;
- the framework's own call reads a JPEG, a PNG and an AVIF from inside the app, a broken file is `damaged`, and in a sub-sandbox with a network or in the app's own sandbox the helper gives no pixels;
- a probe in the place of the JPEG decoder, of the library's program and of the Platform's picture loader reaches nothing of the account, no bus and no network;
- Files' trial shows the person's folder, and the framework's call reads a picture there from the trial's sandbox with the permissions it has. **Files draws no thumbnail in its own window yet**, so that was not seen.

Seen on x86_64 the same day, on the test PC with its Nvidia card (image and app repository of the same run, Platform 26.08 at Flathub's commit `55c0997eecae`, 724.5 MB installed): all 32 checks of the second command pass, the machine was left as it was, and a picture of the screen shows Files' trial with the person's folder. With the Platform come `GL.default` (twice 470 MB as listed) and Flathub's Nvidia driver (1.0 GB). **The account's Flatpak folder then takes 2.4 GB for its first app**, and each account has its own.

## An app's own compiled program

An app's package may carry one program of its own, its helper ([the framework's page](../../kit/docs/app-helper.md)). The base system builds it; `kit-react package` copies it. Software's is the catalog reader (`app-store-catalog-reader.bst`): built from its own `Cargo.lock`, without network, natively on each architecture.

The element's artifact holds `/catalog-reader`, for `--helper`, and `/licenses/`, for `--helper-licenses`. The app's element takes it with `config: location:`.

The build refuses a program the stock Platform could not start (`os/files/delivery/check-helper`): one that links a library outside `platform-libraries`, or needs a glibc newer than the Platform's (`platform-glibc` in `os/include/delivery.yml`). It does not see a library the program would load by name while it runs.

The image job of a base run builds the element by name, since no image depends on it.

## Software

Software (`com.rougeos.Store`, `apps/app-store`) is the first real app packaged this way (T2397): `delivery/app-store.bst`, in the TEST/dev image's own installation only. The element's steps are `os/files/delivery/package-app APPFOLDER APPID ARCH`, so that the next app's element (Terminal's, T2723) is a copy of it with its folder, id and options. The new app's metadata is listed, line for line, in `os/files/delivery/core/rights/<id>`; `delivery/repo.bst` takes it; `own-elements`, `product-absent` and `app-date-check` name the element.

Its rights are a window, the graphics card and the apps service's socket, read only, which the image grants to its id alone (`rouge/flatpak-config.bst`). Its helper is the catalog reader, built natively for each processor.

It only reads (`List`, `Watch`, `Text`, `Art`). **Nothing on a computer asks a source for its catalogue yet**, so a person's Software shows none until something calls `Refresh`; G7 stands in a source of its own and calls it (`os/tests/software-guest.py`).

## Notes

Notes (`com.rougeos.Notes`, `apps/notes`, T2853): `delivery/notes.bst`, built as Software is, in the TEST/dev image's own installation only. It is not in `delivery/repo.bst`: publishing it is not asked for. `delivery/core.bst` exports and installs it.

Its rights are a window and the graphics card, with the framework's extension: no network, no sound, no service's socket. It is in `no-folders.list`, so its sandbox has no folder of the person's and none of the two style files that the override for all apps gives. Its library is `notes.sqlite` in its own data folder, `~/apps/com.rougeos.Notes/data`; without that folder it opens a window with an error, which is why G7 types into a note and reads it back after a new start.

## Terminal

Terminal (`com.rougeos.Terminal`, `apps/terminal`, T2866): `delivery/terminal.bst`, built as Notes is, in the TEST/dev image's own installation only, and not in `delivery/repo.bst`.

Its rights are a window, the graphics card and the sessions' socket of the dev environments, read only, with the framework's extension. The base's side of that socket is [os/services/environments](../services/environments/README.md), "The Terminal in its sandbox": the image names the app (`os/files/flatpak/terminal`), grants it the socket (`terminal-grant`) and gives it in an override of its own, which takes the person's folders away (`rouge/flatpak-config.bst`). So it is not in `no-folders.list`. It runs no shell on the computer. G7 opens it with no environment, then with one made by `rouge-env create` from an image built from the machine's own programs, and reads a shell's answer from the screen (`os/tests/integrity_play.py`, `g7_terminal`).

## Preview

Preview (`com.rougeos.Preview`, `apps/preview`, T2995): `delivery/preview.bst`, built as Notes is, in the TEST/dev image's own installation only, and not in `delivery/repo.bst`. It is the system's viewer of pictures and PDFs (D168, D510).

Its rights are a window and the graphics card, with the framework's extension: no network, no sound, no service's socket, and it is in `no-folders.list`. It sees the documents the person opens with it. Its package says that it only shows files (`tags=opens-read-only`), so Files and the Open dialog give it each one for reading only ([D239](../../decisions/D239-a-file-given-to-an-app.md)).

The image's list of defaults names it for JPEG, PNG and PDF ([desktop-entries.md](desktop-entries.md)); the person's own choice comes first. G7 opens a picture and a PDF as Files does (`os/tests/preview-guest.py`).

## Cosmos

Cosmos (`com.rougeos.Cosmos`, `apps/cosmos`), our browser, is packaged as Software is (T2731): `delivery/cosmos.bst`, in the TEST/dev image's own installation only. It is not in `delivery/repo.bst`, since an app is not published without the extensions it names, and the web engine may not be published yet ([web-engine-delivery.md](web-engine-delivery.md)). `delivery/core.bst` exports it and the engine itself and installs both.

Its rights are a window, the graphics card, sound and the network, with the framework's extension and the web engine's. The sound server's socket carries recording too; the microphone stays shut until the person says yes (T2299). It is in `no-folders.list`, so its sandbox has no folder of the person's and none of the two style files that the override for all apps gives. **Its pages are not shut in**: see [the engine's page](web-engine-delivery.md#a-product-may-not-take-it). Until the protection of pages is in (T2732), Cosmos is for test images and local pages only.

What it adds on x86_64, measured from the engine's repository: the extension is 388 MB on disk and 165 MB compressed, once (the installation keeps no second copy in its repository). Of that, `libcef.so` is 285 MB with no debug symbols, the 220 locale files are 52 MB, of which the person uses few, and the resources are 26 MB. arm64 is not measured.

## What a real app's element changes

`app-store.bst` is the example. Against `test-app.bst`:

- its sources are the app's folder in our repository, at the framework's commit, instead of `create`;
- its id is `com.rougeos.<Name>`, exactly three parts: Flatpak lets an app own the bus names under its id, and refuses an id of fewer than three parts, so no other app's id can be the beginning of ours (T661);
- its line in `no-folders.list`, if it needs none of the person's folders (Software has an override of its own from its grant);
- any permission beyond a window and the graphics card is declared by the app and has to pass the ceiling ([flatpak-ceiling.md](flatpak-ceiling.md)).

## Known

- **A second start of an open app reaches the one that is open** (T661): it ends with 0, no second window opens, and DL1 checks both. Whether the open window then comes to the front has not been seen with a person's press.
- **`flatpak enter` does not work on an app that has the network**: such an app is in the person's network (T2143), which the command joins too late. On a development image, run a shell in the app's own sandbox instead: `flatpak run --command=sh APP`.

## Not built

- **The address, the storage and the real keys**, with who holds the second one: the owner's choices, asked when a publication is near.
- **A workflow that publishes**, with its own lock and its copy of the state.
- **The interface number** (T427), a condition of the first publication as said above.
- **The platform in our own source** (D402). `app-publish` takes it like any other built repository; nothing makes that repository yet.
- **The framework's helper for system values** (`kit-system`): left out of the extension, as it needs the system bus and programs of the image, which a sandboxed app does not have.
