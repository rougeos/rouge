---
id: T3015
title: Dev environments: the list says which environment still has its old folders
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T16:01Z
parent: T2726
---

## Goal

Found on image 38. After the folders of a running environment are changed, Settings says that it must be restarted. Only the answer to SetFolders tells this. When the person looks at another page and comes back, or opens Settings again, the note is gone, while the environment still has the old folders.

Asked for: List says for each environment whether what runs has other folders than are set, until it has been stopped or ended. The service already notes the folders of a running engine (view-<id>).

Settings will then show the note as long as it is true, with a way to restart from there. That part is designed with the owner (Apps).

## Done when

- [x] List tells it for each environment, and no longer once the new folders are in force
- [x] It is right after Settings or the service was started again
- [x] Kit’s reader gives it to apps

## Log

- 2027-01-01T08:44Z Taken for an image after 39. It starts when T3010 is done, since both change the same service.
- 2027-01-01T08:56Z From the design (T3016): it would help if List also said whether anything runs there beside the sessions, such as a server left in the background. Settings then can name it in the question before a stop. Without it, it says in general that programs will stop.
- 2027-01-01T08:58Z From reading T2986: the note should be told only while the folders differ and the engine is still in use. If what ran has ended by itself, the next use has the new folders anyway, and a note would be stale.
- 2027-01-01T10:28Z Seen on image 39, arm64: the note also stays when it is no longer true, after a session has the new folders already. What List says must end as soon as they are in force.
- 2027-01-01T10:28Z From Apps, seen installed on image 39 (arm64): the note also stays when it is no longer true. A session had already got the new folders, and Settings still asked for a restart, as it knows only the answer to SetFolders. So List's word goes as soon as the new folders are in force, and not only after a stop.
- 2027-01-01T11:36Z One more point for this piece, as it is the same answer of the same service: a download that is still wanted, on a metered line, is said as waiting with the reason metered, and not as failed with no_network (from T3010).
- 2027-01-01T11:38Z started
- 2027-01-01T11:42Z List has restart_needed, worked out at each call by the same function as SetFolders' answer; unit tests and clippy clean in the build machine (arm64)
  - List with five environments: 21-26 ms before and after; 265 ms while a client stays connected to one with old folders (a 200 ms look)
  - a metered, still wanted download that failed for no_network is said as waiting, metered
  - engine rows EE52 and EE56 running
- 2027-01-01T11:57Z Seen on the test PC with image 39, the small example: a folder is added and at once removed again, with a session open. What runs has the same folders as are set, and Settings still says to restart the environment.
- 2027-01-01T12:24Z Verified on the final source of T3015 (arm64, build machine, real Podman): 74+18+41+29 unit tests, clippy clean, check-sources 55 passed, whole engine suite all passed (55, EE39 skipped)
  - each change seen red with its repair taken out
  - committed locally on base/env-folders, not pushed
  - left for Kit: the reader gives restart_needed to apps
- 2027-01-01T12:24Z checked: List tells it for each environment, and no longer once the new folders are in force
- 2027-01-01T12:24Z checked: It is right after Settings or the service was started again
- 2027-01-01T12:24Z Read and accepted: List says which environment keeps its old folders, by the same rule as SetFolders, worked out each time. It goes into image 41. Settings can drop its remembered note once Kit's reader passes the field on.
- 2027-01-01T14:18Z assigned: os-coordinator
- 2027-01-01T14:18Z Finished and read; it is in image 41, whose full run is under way. The task closes when 41 is on main.
- 2027-01-01T15:15Z checked: Kit’s reader gives it to apps
- 2027-01-01T15:15Z done
- 2027-01-01T16:01Z Seen on image 41, x86_64 hosted (run 53160458335): List's restart_needed follows a folder change, its being taken back, the shell ending and a stop, and Settings shows the note from it.

## Result

On main with image 41. The list says which environment still has its old folders and needs a restart, and Settings shows it. On a metered line it says that the download waits for that reason.
