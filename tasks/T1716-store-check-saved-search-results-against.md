---
id: T1716
title: Store — Check saved search results against the current sources offline
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:58Z
parent: T1705
---

## Goal

Use the proposed T1707 interface and the T1697 index to test when the Store can show saved results. A source can change without changing its name, path or last check time. A different source may still be current.

Use generated catalogs and replies with the real Kit reader. Keep the experiment local and separate from T508. No real source changes, network calls or installations.

## Done when

- [x] Change one source while a second stays current. Check the list, selected page, icon and install offer across offline restart, disable, replacement, a catalog change and re-enabling. Show which sources are read again.
- [x] Exercise a change during a read, out-of-order replies, a lost connection and an unchanged refresh. With missing marks or an older service, withhold unproven saved results without a loop.
- [x] Provide a repeatable trial and report any gaps to the owners of T1707 and the search index. Distinguish the experiment from the installed Store.

## Log

- 2026-12-26T15:48Z started: Checking T1707 List and Watch with the actual Kit reader against generated offline catalogs and T1697. Focus is continuity, withdrawal of stale results and bounded re-reading.
- 2026-12-26T15:51Z Ran the T1707 documentation example on a generated disabled source with unchanged marks using the Kit reader at 2804f936c. It returned “show”.
  - The decoded field is isOn. Reported the example to the coordinator and using !now.isOn in the trial.
- 2026-12-26T15:52Z Two fresh Node processes used the T1697 SQLite model, the Store branch matcher and Kit decoders from 2804f936c. A local List on restart reused two saved catalogs without parsing either.
  - An unchanged check and turning the same source back on also took no reads. Only a fresh Look could offer a build. A replacement, changed catalog and changed default branch each reread only the affected source.
  - A changed Watch alone cannot identify which source changed. The trial hides both until List identifies the unchanged one.
- 2026-12-26T15:52Z checked: Change one source while a second stays current. Check the list, selected page, icon and install offer across offline restart, disable, replacement, a catalog change and re-enabling. Show which sources are read again.
- 2026-12-26T15:54Z OS confirmed the example needs !now.isOn and is adding a check against the actual Kit reader. The interface stays the same.
- 2026-12-26T15:54Z With two sources, the trial rejected a Watch change between import batches, a different post-read List before Watch caught up, older List and Look replies, and replies from the lost connection.
  - An unknown source, catalog or branch hid only that source. With no aggregate in List, 300 Watch replies carrying two successive values required two follow-ups. With an older service, 100 repeats required zero follow-ups and neither saved source was used.
- 2026-12-26T15:54Z checked: Exercise a change during a read, out-of-order replies, a lost connection and an unchanged refresh. With missing marks or an older service, withhold unproven saved results without a loop.
- 2026-12-26T15:56Z The replay matched twice across 34 records using real Kit decoders, the Store matcher and T1697 SQLite with a generated controller. No installed Store, user source, network, icon pixels or installation was exercised.
  - A separate negative control switched a generated file link from A to B and back between equal observations. It accepted text from B under A. This proves a limit of the observations alone, without establishing that real Flatpak makes that transition.
  - Sent the coordinator the reproduction and the question for T1707 and T892 about identifying the actual deployment read. A matching catalog can be reused. An older complete result during a catalog change was compared separately as previous text only.
- 2026-12-26T15:56Z checked: Provide a repeatable trial and report any gaps to the owners of T1707 and the search index. Distinguish the experiment from the installed Store.
- 2026-12-26T15:56Z A generated link changed from A to B and back to A inside one catalog read. Equal marks at both ends let the trial accept B’s text for A. This is a model. Asked OS whether a reader can open a fixed deployment matching the mark.
- 2026-12-26T15:58Z Replayed 34 matching records. Across the reopen cases one source needed seven reads and the other none. Three hundred repeated Watch events with two distinct marks prompted two reads of List. One hundred unmarked events on the older interface prompted none.
  - OS confirms that the original path pointed to the active link. It plans a fixed directory taken from the same observation as the catalog mark. The Store has no dependency on the active suffix.
- 2026-12-26T15:58Z done

## Result

Replayed the saved index across two processes with the proposed Kit readers. Updating one source did not reread the other. Missing proof suppressed old results. OS corrected its disabled source example after this check.
The generated link reversal exposed a gap in matching the opened catalog to the mark. OS T1707 will give a fixed path. T1719 checks that path and its icons. This trial used generated data and did not install apps.
