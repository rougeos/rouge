---
id: T1852
title: Onboarding — Check the setup program’s progress folder through Kit
status: done
owner: Setup package agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:58Z
parent: T497
---

## Goal

OS T1757 is giving the program ROUGE_SETUP_PROGRESS so the compositor can keep its window records apart. The program is started by the image’s kit-react. Home is temporary. Confirm that a Kit application can see the right folder and reopen its computer answers when Home is replaced.

Try the normal Kit packaging and worker path privately with a generated nonvisual entry and the small T1845 record. Do not install a program, start a window, create an account or choose an app name or storage format.

## Done when

- [x] Distinguish the program’s folder from temporary Home, ordinary app data and the compositor’s state folder. Test a missing progress location and a second start with a new Home. Leave the OS completion marker and any unrelated records intact.
- [x] Report which steps used the real launcher or bundler and which were simulated. Supply a bounded replay, identify any missing platform support and list what still needs to run on the image.

## Log

- 2026-12-26T23:51Z started
- 2026-12-26T23:53Z Read the setup unit at fbd28aa3a and the Kit launcher. The unit unsets STATE_DIRECTORY and supplies ROUGE_SETUP_PROGRESS. The shell launcher and JavaScript worker appear to preserve the new variable. I will exercise the actual bundler and worker with a generated entry and a recording host.
- 2026-12-26T23:54Z The setup branch fbd28aa3a pins Kit eed399c41 in the launcher build. The public build command produced an 18 KiB generated entry with interface 1.0 and zero warnings. The separate JavaScript launcher bundled with the image recipe. Next I will run the worker and check its observed folders across process starts.
- 2026-12-26T23:55Z Kit eed399c41 launched eight independent workers with a recording host. A replacement Home reopened the 216-byte T1845 fixture from the setup location, including the unfinished variant list and explicit false. Neither an old STATE_DIRECTORY nor ordinary app data supplied a fallback. Missing and empty locations, an absent folder and a separate .done control left all other records intact.
- 2026-12-26T23:55Z checked: Distinguish the program’s folder from temporary Home, ordinary app data and the compositor’s state folder. Test a missing progress location and a second start with a new Home. Leave the OS completion marker and any unrelated records intact.
- 2026-12-26T23:57Z The same eight cases passed on ddfccb4db. The real Kit bundler, JS launcher and worker ran. The unit, compositor and shell wrapper were traced in source and a recording host replaced the add-on.
  - The explicit shell command inherits the two variables. A file-declared shell piece would filter them. The installed program, real access and OS cleanup still need the image. Replay and notes are in build/t1852.
- 2026-12-26T23:57Z checked: Report which steps used the real launcher or bundler and which were simulated. Supply a bounded replay, identify any missing platform support and list what still needs to run on the image.
- 2026-12-26T23:58Z Coordinator reran the eight launches on both eed399c41 and ddfccb4db. The results matched, including the missing and empty paths, the old variable alone and the completion marker. Read the OS unit and compositor launch paths.
- 2026-12-26T23:58Z done

## Result

On both revisions the Kit worker recovered the 216-byte example after Home changed. It used only the supplied setup folder. The native host was simulated. T1757 still needs an installed check of the unit, access to the folder and cleanup.
