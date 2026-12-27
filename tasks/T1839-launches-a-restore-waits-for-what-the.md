---
id: T1839
title: App structure: a restore can come while a request is still being answered
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T01:36Z
parent: T426
---

## Goal

An app gets what a person asked it to open, and beside it the windows it had before (a restore). At an ordinary start the restore comes first.

Found by the apps' coordinator, and confirmed in the code: a restore can also come while the app is still answering an earlier request. Example: a person asks for a folder in the first seconds after a sign-in, the folder is slow to look up, and the offer of the old windows arrives meanwhile.

Files then says that it has nothing to restore, because a request is open. The folder turns out to be missing, and Files stands there without a window. What was saved is not lost.

Only the app knows whether the earlier request succeeded and which of the two counts now, so the framework goes on giving both as they come. The page for apps has to say what an app does then.

## Done when

- [x] kit/docs/app-structure.md says that a restore can come while an earlier launch is still unanswered, with the example, and what an app does then
- [x] The paragraph agrees with what Files does after T1837
- [x] The apps' coordinator has read it

## Log

- 2026-12-26T23:17Z reworded the title; it was: Launches: a restore waits for what the app is still answering
- 2026-12-26T23:17Z Settled with the apps' coordinator: no rule in the framework. Only the app knows whether the earlier request succeeded, whether a window has been closed since, and which of the two counts now. Files gets its correction in T1837. What is left here is a paragraph for every app's author in kit/docs/app-structure.md; the first two items of the list no longer hold.
- 2026-12-26T23:17Z reworded item 1 of 'Done when'; it was: A restore is given to an app only once every launch given before it has been answered by the app; other launches do not wait for it. Seen red with the order that the apps' coordinator found
- 2026-12-26T23:17Z reworded item 2 of 'Done when'; it was: There is no time limit: an app that never answers keeps its restore back, and what was open is then offered as for an app that nobody started. Shown by a check
- 2026-12-26T23:17Z reworded item 3 of 'Done when'; it was: The page for apps says the order in one sentence
- 2026-12-26T23:28Z reworded the goal; it was:
  - An app gets what a person asked it to open, and beside it the windows it had before (a restore). At an ordinary start the restore comes first.
  - Found by the apps' coordinator, and confirmed in the code: a restore can also come while the app is still answering an earlier request. Example: a person asks for a folder in the first seconds after a sign-in, the folder is slow to look up, and the offer of the old windows arrives meanwhile.
  - Files then says that it has nothing to restore, because a request is open. The folder turns out to be missing, and Files stands there without a window. What was saved is not lost.
  - Every app would have to think of this order by itself. The framework knows which launches are unanswered, so it can keep the restore back.
- 2026-12-27T01:31Z checked: kit/docs/app-structure.md says that a restore can come while an earlier launch is still unanswered, with the example, and what an app does then
- 2026-12-27T01:31Z checked: The paragraph agrees with what Files does after T1837
- 2026-12-27T01:31Z On main (bdbc2b254). The apps' coordinator is asked to read it.
- 2026-12-27T01:36Z checked: The apps' coordinator has read it
- 2026-12-27T01:36Z done

## Result

On main (bdbc2b254). The apps' coordinator has read it against Files and says the paragraph is right.
