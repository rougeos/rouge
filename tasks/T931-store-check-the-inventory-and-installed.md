---
id: T931
title: Store — Check the inventory and installed access on a development image
status: in-progress
owner: Store delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-24T01:38Z
blocked: OS T1142 will repeat the read-only Store check on the lab PC with the repaired image.
parent: T913
---

## Goal

OS T807 has real service answers from its image tests. Prepare a read-only check using the same List and Access calls the Store uses. Avoid Look and Refresh, which can use the network.

Keep the check under two minutes. Report counts, agreement and error kinds only, without names or paths. Leave the image and account unchanged.

The OS coordinator owns the physical machine and runs the command once the service is in the development image. T928 checks Refresh separately using saved inputs.

## Done when

- [x] Exercise the production Store controller with the public Kit reader, including no installed app and at least one. Compare the read-only answers to the OS test records. Only List and Access may run.
- [ ] Give OS one bounded command to run under the signed-in test account. Check its JSON result on the development image and distinguish a missing service or empty inventory from a failed lookup.

## Log

- 2026-12-23T17:10Z started
- 2026-12-23T17:10Z The two Store hooks match T913 in 6aef276f4. A selection containing only the installed ID triggers Access without Look. The smoke command will also enforce a method and call-count guard, one List and at most one Access.
- 2026-12-23T17:11Z The bundled production hooks and Kit socket reader matched the recorded T807 answers. The empty case issued one List only. One installed app issued one List and one Access, with matching build, source and place, one grant and one refusal. No Look or Refresh calls. Missing service, denied list, failed access, changed build, closed socket and malformed access responses stayed distinct.
- 2026-12-23T17:12Z checked: Exercise the production Store controller with the public Kit reader, including no installed app and at least one. Compare the read-only answers to the OS test records. Only List and Access may run.
- 2026-12-23T17:12Z All eleven local replay cases passed, including silent service timeout, unreadable permissions and an unknown error carrying private fields. Output was one JSON line per case, with counts, agreement and error kinds only. The bundle uses stdin and a 30-second deadline. Handed the command and replay to the Apps coordinator for OS review.
- 2026-12-23T17:12Z blocked: Awaiting the signed-in development image check by OS after review. An empty inventory confirms List only.
- 2026-12-23T17:12Z Reviewed the method guard, output fields and saved service replies. The populated account agreed on app, source, build and location. The empty inventory requested no Access. Sent the verified bundle instructions to OS for the first available development image with T807.
- 2026-12-23T17:12Z blocked: Waiting for OS T807 in a development image. OS will run the local read check as the signed-in test account.
- 2026-12-23T17:14Z OS accepted the bounded read check. The lab account has four installed apps, so a populated result is expected once T807 reaches the image.
- 2026-12-23T23:56Z The existing probe uses the original Kit name. OS will accept both service names during the transition. Keep the reviewed probe unchanged for its current pin and regenerate it if Kit moves before the image check.
- 2026-12-24T01:38Z On the lab PC the first List failed for a signed-in account. OS traced the difference from the image test to a cache folder that the service could not create. Its temporary cache trial passed the Store check.
  - OS T1142 reproduced the failure and repair in a guest. We still need the result from the repaired image on the lab PC.
- 2026-12-24T01:38Z blocked: OS T1142 will repeat the read-only Store check on the lab PC with the repaired image.
