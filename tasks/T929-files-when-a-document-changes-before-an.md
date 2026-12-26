---
id: T929
title: Files — When a document changes before an app receives access
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:24Z
parent: T644
---

## Goal

D239 gives an app access to a document chosen in Files or in an Open dialog. T925 keeps a submitted Open running while a person browses elsewhere. Kit currently passes the path. A different file could take that name before the receiving app gets access.

There is also an ordinary reason for a replacement. Many editors save by writing a new file and putting it at the old name. This question concerns the first grant only.

Kit owns opening the document. OS T844 covers the installed behavior. The choice does not change the read-only permission for viewers.

## Choice

If another file replaces a document after you choose Open but before the app gets access, should Files stop and ask you to open it again?

I recommend stopping if the original item has been replaced. That prevents a different document from being shared silently. A save from another editor can also replace a file, so you may occasionally have to repeat Open.

The alternative is to accept the latest regular file with the same name and type in the same folder. That makes background saves seamless, but the file could have different contents or come from another source.

After access is granted, editors can still save normally. A viewer such as Preview keeps read-only access.

1. Stop on replacement and let me open the file again.
2. Accept the latest matching file in the same folder.

Lean: 1

## Answer

- 2026-12-26T09:36Z option 2: Accept the latest matching file in the same folder.; I think with agents saving files in the background becoming more common, it's not realistic to break on content change.

## Done when

- [x] Record the policy for a replacement between the Open command and the initial access grant. Coordinate the Files and Open dialog paths with Kit and the installed check with OS. Keep ordinary saves after a grant working.

## Log

- 2026-12-23T17:06Z started
- 2026-12-23T17:06Z asked: If another file replaces a document after you choose Open but before the app gets access, should Files stop and ask you to open it again? I recommend stopping if the original item has been replaced. That prevents a different document from being shared silently. A save from another editor can also replace a file, so you may occasionally have to repeat Open. The alternative is to accept the latest regular file with the same name and type in the same folder. That makes background saves seamless, but the file could have different contents or come from another source. After access is granted, editors can still save normally. A viewer such as Preview keeps read-only access. (1: Stop on replacement and let me open the file again.; 2: Accept the latest matching file in the same folder.)
- 2026-12-26T09:36Z answered: option 2 (Accept the latest matching file in the same folder.); I think with agents saving files in the background becoming more common, it's not realistic to break on content change.
- 2026-12-26T12:23Z D532 permits the latest matching regular file at the exact name in the same folder for the first grant. I notified OS and Kit for Files, the chooser and T844. Read-only access for viewers stays in place.
- 2026-12-26T12:23Z checked: Record the policy for a replacement between the Open command and the initial access grant. Coordinate the Files and Open dialog paths with Kit and the installed check with OS. Keep ordinary saves after a grant working.
- 2026-12-26T12:24Z done

## Result

D532 in fe11280ab accepts a current matching file on the initial grant, with the type, exact name and containing folder checked. Kit and OS have the decision. T844 covers the installed path.
