---
id: T931
title: Store — Check the inventory and installed access on a development image
status: done
owner: Store delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-24T06:51Z
parent: T913
---

## Goal

OS T807 has real service answers from its image tests. Prepare a read-only check using the same List and Access calls the Store uses. Avoid Look and Refresh, which can use the network.

Keep the check under two minutes. Report counts, agreement and error kinds only, without names or paths. Leave the image and account unchanged.

The OS coordinator owns the physical machine and runs the command once the service is in the development image. T928 checks Refresh separately using saved inputs.

## Done when

- [x] Exercise the production Store controller with the public Kit reader, including no installed app and at least one. Compare the read-only answers to the OS test records. Only List and Access may run.
- [x] Give OS one bounded command to run under the signed-in test account. Check its JSON result on the development image and distinguish a missing service or empty inventory from a failed lookup.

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
- 2026-12-24T02:58Z unblocked
- 2026-12-24T02:58Z The updated service is now on main in a9c4f39b7. The seventh Kit build changes the reader, the name it calls and what it can tell when part of the list is missing.
  - Rehearse the same read-only check with the proposed reader and the OS replies now on main. Keep the existing probe intact for the current image.
- 2026-12-24T02:59Z The proposed Kit client retries an earlier interface on MethodNotFound or InterfaceNotFound. A guard counting controller calls alone would miss a second request. I will constrain the probe address to the current interface and record wire calls on a private test socket. Normal Store fallback is unchanged.
  - The old probe declared every empty reply complete. Only explicit known image coverage can support that result.
- 2026-12-24T03:01Z Rehearsed 27 bounded cases using the proposed Store and Kit reader at f6ee2317a and the OS replies at a9c4f39b7. The private socket saw 26 List, 18 Access and no other methods. The absent service case sent no wire request.
  - Known empty returned empty. Empty partial, unknown and legacy replies returned incomplete without Access. Populated partial and legacy replies still matched the sampled permissions, with image coverage reported as unknown. A refused interface and a refused method each stopped without a retry. The original image probe is unchanged.
- 2026-12-24T03:02Z A second rehearsal produced the same 27 results byte for byte and the same bundle digest. Both Store hooks and the two Kit reader files matched the proposed revision exactly. Instructions and limitations are in build/t931-next/README.md for Apps review. No live session or lab access.
- 2026-12-24T03:02Z blocked: OS T1142 will run the reviewed read-only check on the repaired development image under the signed-in test account. The rehearsed candidate requires a service accepting the current interface name.
- 2026-12-24T03:02Z Reviewed the method guard and replayed all 27 cases independently. All answers and request counts matched the rehearsal exactly. The new probe prevents a second request to the former interface, while production retains its fallback.
  - No installed session was used. The existing probe remains in place until the new reader is needed.
- 2026-12-24T03:14Z T1197 replayed the read-only probe with OS 41c40bf85. The two style grants count in the full report. Ordinary recorded Access gives 3 grants and 1 refusal. Access with the account grant gives 6 and 0. No change to the probe is needed for these grants.
- 2026-12-24T04:18Z Compared the probe with the merged T1188 replies at 19d5c1992. All 32 generated trials matched the earlier records with 31 List, 23 Access and no other calls. Keep the raw granted counts including the two new system defaults. The installed check remains with T1142.
- 2026-12-24T04:43Z OS scheduled the installed check in T1142 after 06:30 UTC on the updated x86_64 test machine. The newer desktop pin reached main in f63033f09. The image build is separate.
- 2026-12-24T06:50Z OS reports a match on the x86_64 lab PC using the repaired image of f63033f09. Four installed apps and one source. The selected app had eight grants and ten refusals. Asked for the count-only result and which probe ran. No new run requested.
- 2026-12-24T06:51Z unblocked
- 2026-12-24T06:51Z Checked the counts-only reply from OS on the repaired x86_64 machine at f63033f09. Exit zero. The reviewed original bundle matched the reported digest prefix. The result was matched with agrees true, one List, one Access, four apps, one source, eight granted and ten refused for the sampled app.
  - The run used the original reader. It checks the identity and version of one installed app. It does not establish permission policy, the newer service name, update behavior, the window or arm64.
- 2026-12-24T06:51Z checked: Give OS one bounded command to run under the signed-in test account. Check its JSON result on the development image and distinguish a missing service or empty inventory from a failed lookup.
- 2026-12-24T06:51Z done

## Result

The signed-in x86_64 lab account returned the installed list and a matching permission report for one app. The original probe made one call of each kind. T1274 prepares the newer reader and updates check.
