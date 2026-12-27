---
id: T2127
title: Apps — Map package checks, separate helpers and installed checks
status: done
owner: apps-check-map
area: apps
created: 2026-12-27
updated: 2026-12-27T16:30Z
parent: T2112
---

## Goal

T2112 found checks that the five app test scripts do not run. Give contributors a short guide to choosing the right checks from the project root.

Compare the actual scripts and Linux jobs with the proposed commands. Reuse existing instructions for running a window or installing the image.

## Done when

- [x] Cover each workspace, type checking, Settings provider and Flatpak checks, the incoming native reader and the separate installed Files checks.
- [x] Check commands and links against tracked inputs. Keep setup, native requirements and what each check establishes explicit. No changes to the checks themselves.

## Log

- 2026-12-27T16:24Z started: Comparing the five workspace scripts, Kit jobs, installed Files checks and incoming catalog reader instructions.
- 2026-12-27T16:25Z All five workspace scripts select direct test files. Kit’s unit job also runs the shared TypeScript check.
  - The Settings host and deployment trials live below the glob. The native Software reader is still separate from main, so the guide will make that command conditional.
- 2026-12-27T16:27Z Draft covers the five workspace commands, native skips, the separate provider and packaging trials and the optional native reader.
  - Kit’s files-home tests the bundle, same-process reopen and restoration. The OS checks activation and folder opens on the image.
- 2026-12-27T16:27Z checked: Cover each workspace, type checking, Settings provider and Flatpak checks, the incoming native reader and the separate installed Files checks.
- 2026-12-27T16:28Z Static check passed on fc0859799 for all seven links, five manifests and lock entries, 34 direct test modules, Kit unit and window jobs, OS image check and Settings scripts.
  - Verified the conditional reader command against 9bfb635d2. No build, test run or installed session was needed for this documentation review.
- 2026-12-27T16:28Z checked: Check commands and links against tracked inputs. Keep setup, native requirements and what each check establishes explicit. No changes to the checks themselves.
- 2026-12-27T16:29Z Ready for Apps review. The OS runner places G7 and its G8 Files observations in play. The linked OS overview still calls that group graphics.
  - The guide follows the runner and leaves the reader path as plain text until the helper lands.
- 2026-12-27T16:29Z I checked the commands against the five manifests, the TypeScript configuration and the separate Linux jobs. The static replay passed for the guide on fc0859799, with the conditional reader checked against 9bfb635d2.
  - The guide distinguishes a missing compositor from a successful restore. No suites changed or ran for this documentation update.
- 2026-12-27T16:30Z The guide on main at beb683b54 matches the verified draft. I confirmed the current OS play group runs G7 and records G8, and sent the outdated group name in the OS guide to its coordinator.
- 2026-12-27T16:30Z done

## Result

The Apps guide maps each workspace and the separate window, image, provider and native reader checks. Seven links and five test scripts were verified against source.

This was a documentation check. No app behavior changed.
