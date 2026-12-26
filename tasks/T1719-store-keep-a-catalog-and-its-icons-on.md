---
id: T1719
title: Store — Keep a catalog and its icons on the same version during an update
status: done
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T16:26Z
parent: T1716
---

## Goal

T1716 observed a catalog link go from A to B and back during one import. Looking at the mark before and after could accept the intervening version’s text. OS T1707 will give List a fixed directory and the mark for it together.

Try the reader on generated directories with example XML and artwork. Use the supplied directory for the entire read. Keep the marks across restarts and obtain a fresh path each time. Leave the installed service and production code alone.

## Done when

- [x] Repeat the reversal with a link and with a fixed directory. Show that only the matching catalog and icon can be published. Check a disappearance or replacement at the same name during the read and a source change before publication.
- [x] Try the actual proposed List decoder and corrected example when the OS revision is available. Reject an unproven saved result, keep an independent source usable and avoid an endless retry. Report the evidence and any gap to OS and the owner of T892.

## Log

- 2026-12-26T15:58Z started
- 2026-12-26T15:58Z Tracing the proposed deployment path and saved Store results. Comparing catalog and artwork from the active link and a fixed directory on generated data.
- 2026-12-26T16:02Z With b6e773239 and generated XML and PNG, changing the active link from A to B and back accepted the wrong text, both wrong icons, or a 64 and 128 pair from different deployments. All three fixed-directory runs kept A throughout.
  - Holding the opened directory and comparing device and inode rejected disappearance, new contents at the same name, and a recreation even with identical bytes. The corrected mayShow held back disabled sources and unknown marks. One unavailable icon in a stable folder left its text usable.
- 2026-12-26T16:03Z checked: Repeat the reversal with a link and with a fixed directory. Show that only the matching catalog and icon can be published. Check a disappearance or replacement at the same name during the read and a source change before publication.
- 2026-12-26T16:03Z A replacement after the first icon produced a mixed pair without the directory check. With it, a replacement even during publication rolled back both the search rows and their proof. A newer List also blocked publication. A source change not yet observed could still commit, so filter before the search limit on the next List.
  - A fresh List recovered B in one additional attempt when A retired. Repeated recreation stopped after two attempts. The independent source remained visible. Waiting for the named-folder revision while checking lazy icon reads.
- 2026-12-26T16:04Z With corrected decoder and example revision b6e773239, two local replays matched all 28 records. On restart the previous tree was gone. Fresh paths supplied both icons without another XML import. Unmarked old replies exposed no saved rows, and a late folder or source swap withheld icons. The service path is still modeled until the new OS pin.
- 2026-12-26T16:04Z blocked: The generated directory comparison and corrected example passed. Awaiting OS T1707’s named deployment revision for the final pinned replay.
- 2026-12-26T16:08Z The coordinator’s separate replay on b6e773239 matched all 28 records. The fixed directory in this trial is still simulated.
- 2026-12-26T16:24Z unblocked
- 2026-12-26T16:24Z OS T1707 now supplies a fixed deployment folder at 81f7efcfb. Comparing its implementation and examples with the private catalog and icon trials.
- 2026-12-26T16:25Z The first replay at 81f7efcfb matched all 28 earlier records apart from the pin. OS now derives a sibling directory name and mark from the same link observation, with an unmarked active fallback if needed. Checking the three revised OS List recordings and that fallback separately.
- 2026-12-26T16:26Z Pinned 81f7efcfb passed the original 28 records twice. Four more observations used three updated OS List recordings and one changed path at identical marks. The Kit decoder and documented mayShow accepted the named directory, withheld a missing catalog or unmarked active fallback, and treated a timestamp change alone as unchanged.
  - Comparing the open handle with the latest List path stopped a stale publication even while the old folder still existed. One fresh read succeeded and the independent source stayed usable. The Filesystem and SQLite changes were real. The service, Flatpak, Watch, digest generation and scheduling were modeled or inspected only. Sent the evidence and replay to the Apps coordinator for OS and T892.
- 2026-12-26T16:26Z The coordinator repeated all 32 observations on 81f7efcfb. Three recorded List replies plus the pinned decoder and example kept saved results hidden for missing marks and asked for a new reading when the catalog changed. A different path with identical marks still required a new folder check.
  - The directory tests used generated content. No live service or installed Store ran. Sent the results to OS T1707 and recorded the consumer requirements in T892.
- 2026-12-26T16:26Z checked: Try the actual proposed List decoder and corrected example when the OS revision is available. Reject an unproven saved result, keep an independent source usable and avoid an endless retry. Report the evidence and any gap to OS and the owner of T892.
- 2026-12-26T16:26Z done

## Result

The named deployment kept search text and both icons together in all three update orders. A retirement or replacement invalidated the read. A new List let the Store retry once while the independent source stayed usable. Verify the production importer and the service together after T1003.
