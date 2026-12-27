---
id: T1161
title: Files — Check Quick Look when the active dialog changes
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:51Z
parent: T659
---

## Goal

When Files and two Open or Save dialogs show the same folder, a person may switch windows or close a dialog while a picture is loading. Check the existing controllers with delayed results and an independent selection and draft in each window.

Use generated content and controlled delivery. Keep this independent of the pending panel and chooser designs.

## Done when

- [x] Exercise two concurrent callers with separate selection and Save draft, the shared folder and thumbnail queue, closing one request mid-read and switching the active viewer. Confirm the remaining request keeps its file, current picture, and draft.
- [x] Count opens, cancellations and releases. Distinguish pending interface work from controller faults and give a repeatable case for any fault.

## Log

- 2026-12-24T01:43Z started
- 2026-12-24T01:43Z Combining the Kit request signal and Files chooser adapter with the same folder in two dialogs and a browser. Checking exact selection, draft and picture ownership across a late reply.
- 2026-12-24T01:45Z Kit creates a fresh AbortController per request. The replay will deliver the native protocol’s ended event to serveFileRequests and mount the chooser list from fileRequestServer. Main has the individual row and Quick Look hooks. I will compare the same cases with the signed combined dialog hook from T1098.
- 2026-12-24T01:48Z First pass on main kept the browser and the other caller’s picture when the same name was selected, when filenames differed and when Save changed its selection. I also canceled Save while Open stayed active. The initial reuse check assumed a specific ordering for Kit’s active IDs. Both were present and waiting, so the replay now checks membership and waiting flags.
- 2026-12-24T01:50Z Main passed all seven cases on the isolated Linux guest. The browser and both dialogs shared the same folder snapshot. Ending Open left Save’s selected file, draft, full image and thumbnail intact. With both background slots occupied, switching to Save displayed its full picture immediately and the thumbnail when a slot opened.
  - The 62 native opens all closed. Seven foreground and seven background results were canceled while delayed. Across 46 decoded buffers the controllers released 30 and the probe released 16 published thumbnails after unmount.
- 2026-12-24T01:50Z The same seven replays passed with T1098 at 7839c48a8. All seven per-case records match main 58f7993a7 exactly, including reuse of an ended ID before React commits and late pictures delivered on either side of caller loss. No controller fix indicated.
  - Keep the mounted view tied to each live dialog object and its picture reader to item.id. Window activation, input and actual presentation policy remain separate. The replay uses controlled events through Kit’s public request handler, generated JPEGs and real guest file opens and decodes.
- 2026-12-24T01:50Z checked: Exercise two concurrent callers with separate selection and Save draft, the shared folder and thumbnail queue, closing one request mid-read and switching the active viewer. Confirm the remaining request keeps its file, current picture, and draft.
- 2026-12-24T01:50Z checked: Count opens, cancellations and releases. Distinguish pending interface work from controller faults and give a repeatable case for any fault.
- 2026-12-24T01:50Z blocked: Waiting for Apps review of the two seven-case replays and presenter guidance.
- 2026-12-24T01:51Z done

## Result

Verified all input checksums and compared the seven case records on main and the combined dialog branch. Each arm64 Linux replay closed all 62 opens and canceled 14 delayed results. A canceled Open request left the Save picture, selection and draft intact.
Keep each dialog view tied to the current request object even when the caller reuses the ID. Only the picture reader changes with the selected item. Controlled delivery did not test shell activation or the visible panel.
