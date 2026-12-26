---
id: T594
title: Files — Decide what to show when another app requests a folder outside Home
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:13Z
parent: T117
---

## Goal

Opening a supported folder from another app should give a clear result. Right now Kit accepts any directory request and Files ignores a folder outside Home. The caller can report success while nothing opens.

Decide how to explain a refused request without exposing a private path, changing the current folder or opening a new Files window. Which locations Files can browse is separate in Q31.

## Choice

An app offers “Show in Files” for a folder outside Home. Today nothing opens, and the app can report success. What should the person see?

I recommend letting the requesting app explain why the folder could not open. That keeps the explanation near the action. It needs Kit to return the refusal to the caller.

Files could instead show a short notice without the path. This would reach people using apps that ignore errors. Neither choice would grant access to new folders.

1. Return an error so the requesting app can explain it
2. Have Files show a brief notice without opening a window
3. Keep the current silent behavior

Lean: 1

## Answer

- 2026-12-23T06:05Z option 1: Return an error so the requesting app can explain it

## Done when

- [x] Record how the owner wants the user to learn that Files declined a folder.
- [x] Agree with Kit and OS on how the caller and Files should behave and assign any needed changes.

## Log

- 2026-12-23T01:07Z started
- 2026-12-23T01:07Z OS raised the silent refusal in T576. Kit checks the kind of item before delivery. Files then checks the specific folder. The first check can succeed while the second declines.
  - The current image check expects no new window and the same live Files process. Changing launch feedback is separate from expanding access.
- 2026-12-23T01:07Z asked: An app offers “Show in Files” for a folder outside Home. Today nothing opens, and the app can report success. What should the person see? I recommend letting the requesting app explain why the folder could not open. That keeps the explanation near the action. It needs Kit to return the refusal to the caller. Files could instead show a short notice without the path. This would reach people using apps that ignore errors. Neither choice would grant access to new folders. (1: Return an error so the requesting app can explain it; 2: Have Files show a brief notice without opening a window; 3: Keep the current silent behavior)
- 2026-12-23T01:09Z Kit confirmed that it answers the caller before Files receives the request. Files cannot return a refusal through onLaunch today.
  - If the owner chooses caller feedback, Kit could check a declared Home scope alongside the folder type and return a named error. Files would keep its own checks.
  - A notice from Files could reach people whose app ignores errors. No launch behavior has changed.
- 2026-12-23T06:05Z answered: option 1 (Return an error so the requesting app can explain it)
- 2026-12-23T06:06Z The owner chose option 1 on 2026-12-23 UTC.
  - “Return an error so the requesting app can explain it”
  - The requesting app should get a refusal for a folder outside Home. The Files view stays unchanged and no new window opens.
- 2026-12-23T06:06Z checked: Record how the owner wants the user to learn that Files declined a folder.
- 2026-12-23T06:06Z Requested the Kit launch check in T630 and the matching OS image check in T631. Files adopts the declaration in T632. The current image still declines silently.
- 2026-12-23T06:09Z Kit and OS confirmed the split. Kit will provide the scope check and name the error. Files will declare the scope, and OS will check the caller result directly if the desktop tool hides it.
- 2026-12-23T06:09Z checked: Agree with Kit and OS on how the caller and Files should behave and assign any needed changes.
- 2026-12-23T06:13Z done

## Result

The owner chose a refusal that the requesting app can explain. Recorded in D504 on main in 05b79d34c.

Kit T630 will return NotInHome, Files T632 will declare its scope and OS T631 will check the installed result. The current image still declines silently.
