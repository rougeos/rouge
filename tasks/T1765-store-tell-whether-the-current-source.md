---
id: T1765
title: Store — Tell whether the current source supplied the local catalog
status: done
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-27T00:21Z
parent: T1707
---

## Goal

T1761 changed the address of an enabled source under the same name in a disposable arm64 installation. List returned the new source mark with the old catalog mark, directory, text and both icons until Refresh. The other source was unaffected.

The T1727 reader drops saved results on the change. A new import, especially at first launch, could still label the old files as coming from the new source. Store needs to know when it may publish that local catalog. This is separate from looking up an install offer.

## Done when

- [x] Identify the smallest supported way to tell offline whether the current source supplied the local catalog or that its origin is unknown. Include first launch without any saved history and a service restart.
- [x] Check a changed address before and after refresh, an unsuccessful refresh and a second unchanged source. Explain to Apps and Kit when to withhold a catalog and when it can be used again.

## Log

- 2026-12-26T19:37Z assigned: t1448-open-builds
- 2026-12-26T19:37Z Answered: the service notes at each fetch which source supplied the catalogue, and List says it (`source_mark`, or not-known). A catalogue counts as a source's only when that is the source's own mark.
  - The form is with Apps and Kit. T1707 lands without it.
- 2026-12-26T19:37Z started
- 2026-12-26T19:37Z Apps agrees with the form. What Look says of an app from the local catalogue follows the same rule: where the catalogue is not the source's, Look answers as without one.
- 2026-12-26T19:42Z Built and pushed on base/apps-origin: catalogue.source_mark, Look reads only the source's own catalogue, Kit reader and docs. Unit tests 112, reader tests 22, clippy, service-check and tsc pass; three deliberate breaks each turned a test red. Image and accounts run under way.
- 2026-12-26T19:43Z Written and read by the coordinator (ea024debf on base/apps-origin); its run is going. Kit reads its half.
  - Said wrongly to Apps before and corrected: the service does not fetch a catalogue by itself, only when somebody calls Refresh. So the Store calls it once for a source whose catalogue is of another or unknown origin.
- 2026-12-26T19:43Z Kit has read its half and says yes. It lands after the fifth joint branch.
- 2026-12-26T21:21Z Run of ea024debf: the image test F14 passed with the four new checks, as did all accounts shards but one. SV11 failed there, and fails the same way on the base branch without this change.
- 2026-12-26T22:02Z checked: Identify the smallest supported way to tell offline whether the current source supplied the local catalog or that its origin is unknown. Include first launch without any saved history and a service restart.
- 2026-12-26T22:02Z checked: Check a changed address before and after refresh, an unsuccessful refresh and a second unchanged source. Explain to Apps and Kit when to withhold a catalog and when it can be used again.
- 2026-12-26T22:02Z Result: on base/apps-origin at ea024debf, green but for SV11 (known). Apps and Kit: show a catalogue only when catalogue.source_mark equals the source's mark (docs, Results that are kept).
- 2026-12-27T00:21Z done

## Result

On `main` with the seventh joint branch. A saved list says which source it came from. After an older service it has no names until a refresh works.
