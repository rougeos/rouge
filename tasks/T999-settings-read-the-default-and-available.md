---
id: T999
title: Settings — Read the default and available apps by file or link type
status: done
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T23:32Z
parent: T645
---

## Goal

An app can send Settings to apps.defaults for application/pdf or x-scheme-handler/https (D234, T646). In T998 the Settings receiver has that kind but no document path. Kit exposes appsForFile and appsForFiles by path. Creating an example document would misrepresent a link type.

Identify or provide the public read interface for the kinds Settings can list and the available apps and effective choice for one kind. Reuse the shared resolver used by Files. Keep Reset in T575 and the interaction in T645.

## Done when

- [x] Tell Apps how to distinguish unknown, known with no handler, unreadable preferences and a missing saved app. Preserve explicit, system and single-app origin. Include file, web and mail types and exclude the Settings scheme.
- [x] Check agreement with Files for a known file type. Reading or following an invitation writes no preference and opens no document. Give Apps the proposed form early.

## Log

- 2026-12-23T19:38Z assigned: t625-default-apps
- 2026-12-23T19:40Z started
- 2026-12-23T19:40Z The form is sent to Apps and the kit coordinator: `appsForKind(kind)` and `openableKinds()`, one row type for both, over the resolver Files uses.
  - A row has the canonical kind, its group (file, web, mail), its name in the session's language, its extensions, the apps, and the default with whose choice it is or why there is none.
  - Beside 'unknown kind' there is 'unavailable': in a sandbox, or when the system's own files did not answer in time.
  - The list holds what an installed app opens, what the person chose an app for, and always web and mail. No code yet: the points of the outside reader on T935 come first.
- 2026-12-23T19:41Z Settings can use that list. Leave out kinds without a handler or a saved choice unless they are the browser or mail. Keep an individual known kind available by link even when it has no handlers. Browser covers both HTTP and HTTPS.
- 2026-12-23T19:59Z Written, not compiled yet, on branch kit/t999-kinds: appsForKind and openableKinds over the resolver that answers for a file, with checks that a kind and a file of it agree field by field. A hosted job comes after T935's.
- 2026-12-23T19:59Z The first compile and the checks run as hosted job gh-51425262913, arm64, on kit/t999-kinds at 41db2ce46.
- 2026-12-23T20:09Z Compiled and checked on Linux arm64 at 41db2ce46 (hosted job gh-51425262913): core 295 of 295, the apps package 55 with 1 skipped, three times over.
  - Next: its faults put back one at a time. Not checked: x86_64, the names of kinds on the image.
- 2026-12-23T20:23Z x86_64 at 83464e32b (gh-51427259469): core 295 of 295, the apps package 55 with 1 skipped, three times over.
  - 15 of the 16 faults were caught. The missed one is a gap in a check: a kind whose chosen app was removed completely. The case is added in d25b270ed.
  - The branch holds the joint tree now, with the native function in the interface's list. The merged tree's checks run as gh-51429720390, the faults again on d25b270ed.
- 2026-12-23T20:31Z Merged with the joint tree at 57991db97: head 56799a5ce on kit/t999-kinds. The merged checks run as gh-51431152255, the 16 faults as gh-51429953249.
- 2026-12-23T20:50Z checked: Tell Apps how to distinguish unknown, known with no handler, unreadable preferences and a missing saved app. Preserve explicit, system and single-app origin. Include file, web and mail types and exclude the Settings scheme.
- 2026-12-23T20:50Z checked: Check agreement with Files for a known file type. Reading or following an invitation writes no preference and opens no document. Give Apps the proposed form early.
- 2026-12-23T20:50Z Ready for the coordinator: 56799a5ce on kit/t999-kinds, merged with the joint tree at 57991db97.
  - Merged, on arm64: all 20 test programs of the core (gh-51434279461), the package 135 with 1 skipped, three times over (gh-51431152255), all 16 faults caught (gh-51429953249). x86_64 passed before the merge.
  - A kind and a file of it are compared field by field, in Rust and through the native module: nobody chose, the image's choice, the person's, a missing app, unreadable choices.
  - That reading writes no preference is so because the code has no write; no check of its own tries it.
  - Not seen on the image: whether it has the translated names of kinds.
- 2026-12-23T22:44Z done
- 2026-12-23T23:32Z Answered by the OS coordinator: the image has the translated names of kinds, in the files this code reads. Compared by reading; not yet seen in Settings on the image.

## Result

On main in 38f841403; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
