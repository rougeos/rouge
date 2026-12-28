---
id: T656
title: Apps: kit-app package, from an app's folder to what its package is built from
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-27T21:33Z
---

## Goal

The packaging step of an app on the framework, planned in the app skeleton's proposal (T244) and not built: `kit-app package`.

The base system's delivery work (T245) needs it next: the framework ships as one shared extension over the stock platform (D402), in the native format from our own source (D406), and a first app is needed to prove the path.

It turns an app's folder into what the package is built from: the manifest, the desktop entry, the metadata, the icon and the catalogs, all from the app's one declaration, so that nothing is written twice.

## Done when

- [x] The form of what the step writes is agreed with the base system's coordinator, in the proposal, before it is built `kit-app package` writes it for the template app and for one real app, and a check compares it with the declaration The base system's side builds a package from it with a test key, installs it on the image, and the app opens

## Log

- 2026-12-23T06:39Z started
- 2026-12-23T06:42Z Stage 1: read the proposal, the decisions, the command's code and the base system's draft; a form is proposed to the base system's coordinator.
  - one folder in the layout flatpak build-export reads (metadata, files, export, branch), no second manifest
  - the extension's name, branch and mount come from one file the base system's element writes
  - permissions: the window and the graphics card, nothing else
  - found by reading, not run: Flatpak drops SystemdService from an exported bus service, so an installed app cannot use our unit
  - found by reading, not run: a second start of a sandboxed app while it is open would be refused by the framework's own check of the name's owner
  - waiting for the base system's answer
- 2026-12-23T06:44Z Stage 1: the form is agreed with the base system's coordinator and written in the proposal, section 4, on the work branch.
  - one folder in the layout flatpak build-export reads, no second manifest
  - the extension's names come from a file the base system's element writes
  - permissions: the window and the graphics card, nothing else
  - to be run by the base system's agent: a second start while the app is open, and the icon check on an SVG
  - waiting for the coordinator's word before any code
- 2026-12-23T06:49Z The second start of an installed app: a second cause found by reading, not run.
  - the framework refuses a sandboxed owner and a sandboxed caller by rule, so reading the process another way is not enough by itself
  - told to both coordinators; it is a task of its own, outside this one
- 2026-12-23T06:54Z Stage 2 started on the coordinator's word: the command is `kit-react package`.
- 2026-12-23T07:00Z `kit-react package` is built, with its check, tests and docs, on the work branch.
  - the template and Files are both packaged; the same input gives the same bytes on this Mac, and only metadata differs between the architectures
  - the command's test suite passes here (51 tests), and the type check
  - a remote job compares the bytes on Linux and gives the folders to Fedora's flatpak build-export
  - the base system's agent is asked to do the same with the image's own Flatpak
- 2026-12-23T07:02Z The image's own flatpak build-export takes the folder unchanged, and its icon check reads our SVG (run by the base system's agent).
  - it refuses an icon that is not square: our step now refuses one too, with a test
  - found by that agent: a source's catalogue has no entry for the app, so a store would show no name or icon; proposed as a task of its own, at publishing
  - still to come: the app opened from its package, the second start, and the same bytes on Linux
- 2026-12-23T07:05Z The app's description is declared and required: `kit.description`, asked for by the base system's side, which composes a store's entry from this folder when an app is published (T669).
  - the metainfo file had no description before; the template and Files now have one
  - the command's tests pass here (51), Files' too (39), and the type check
  - the queued remote job is replaced by one for the new head, which also validates the metainfo files
- 2026-12-23T07:18Z An app opens from the package the command wrote (run by the base system's agent, in a VM of the aarch64 test image).
  - exported, signed with a test key, installed, and started with its desktop entry's command: one window, looked at in a picture
  - its second start while open is refused with one line and exit 1; the open window does not come to the front (T661)
  - not the final parts: the framework was older than the bundle, and the platform a stand-in; both are run again with the current framework
  - still to come: the remote job, for the same bytes on Linux and the metainfo check
- 2026-12-23T07:21Z The remote job ran: the bytes on Linux were NOT the same as on the Mac. Found and fixed.
  - cause: the style compiler named each compiled style by a hash of its module's whole path, so a bundle changed with the folder the sources are in
  - fix: a production bundle names them by the path from the app; a test packages one app in two folders, and fails without the fix
  - the same commit gives the same bytes from two folders on the Mac; Linux is run again
  - Fedora's flatpak build-export takes all four folders, and reads the SVG icon
  - appstreamcli finds no error in the metainfo files, and still fails them for a warning: no home page is named
- 2026-12-23T07:23Z The base system's side allows the one metainfo warning (no home page) by name when it publishes (T669), until there is a public site.
- 2026-12-23T07:43Z The same bytes on Linux and on the Mac, for the template and Files, both architectures (run at the code of the current head).
  - the remote job: 51 tests pass, Fedora's flatpak build-export takes all four folders, the SVG icon passes
  - the metainfo files have no error, and the one warning publishing allows
  - ready for the coordinator's review; the framework's own workflow has not been run on the branch
- 2026-12-23T07:43Z main is merged into the work branch: one conflict, in the changes list, both entries kept. The command's, the style compiler's and Files' tests and the type check pass on the merged tree.
- 2026-12-23T07:46Z The packager is read whole and accepted (5f624092b). Linux and the Mac give the same bytes; Fedora's Flatpak takes the folders.
  - Its hosted run goes together with the canvas zoom fix, then it lands.
- 2026-12-23T07:46Z Reviewed whole by the coordinator and accepted, no change asked. It lands after a run on both architectures, with other work.
  - for later, not the packaging step's: an SVG icon from an app that is not ours can hold scripts and links to other files, so the store's side must clean or refuse it before anything of the desktop draws it (T669, or the store's review)
- 2026-12-23T08:02Z Asked by the base system's side: refuse to package an id of ours that does not have exactly three parts, so that no other app's id can begin it.
  - in the packaging step only: tests, prototypes and development ids have four parts and must keep starting
  - proposed as a small change of its own after this lands; the base system's test sample would need a shorter id
- 2026-12-23T09:06Z On main as 96fd350e, 2026-12-23: kit-react package writes the folder an app's Flatpak is made from, for the template app and for Files.
  - Run 51285102852 read. Left for this task: the base system's side builds a package from it with a test key, installs it on the image, and the app opens. It has been told.
- 2026-12-23T09:06Z Landed on main at 96fd350e4 by the coordinator. The follow-up, our own ids held to three parts by the packaging step, is begun.
- 2026-12-23T09:07Z Our own ids are held to three parts by the packaging step, on the task's branch at 1e916a4d4.
  - Another author's longer id is packaged. The new test fails without the rule.
- 2026-12-23T10:47Z blocked: The base system's side builds its sample app with this step in place of its stand-in, after the next pin of the desktop's elements (T245), and opens it on the image. Everything on the framework's side is on main, the three-part rule for our own ids included.
- 2026-12-27T21:33Z checked: The form of what the step writes is agreed with the base system's coordinator, in the proposal, before it is built `kit-app package` writes it for the template app and for one real app, and a check compares it with the declaration The base system's side builds a package from it with a test key, installs it on the image, and the app opens
- 2026-12-27T21:33Z done

## Result

An app's folder becomes what its package is built from with one command, `kit-react package` (96fd350e4). The base builds our sample app with it, signs it with a test key, installs it on the image and opens it. On the image: base run 52153791241 on main, read in its log. DL1 to DL5 pass.
