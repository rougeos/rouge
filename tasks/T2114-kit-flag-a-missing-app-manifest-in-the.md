---
id: T2114
title: Kit — Flag a missing app manifest in the fast workspace check
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
parent: T2112
---

## Goal

A new visible folder under apps with a source file and no package.json passes kit/tests/tools/lock-check.mjs. The image resolver then refuses the tree. T2112 reproduced this for the Onboarding and Cosmos samples. Notes and its two lock entries passed both checks.

Catch the mismatch before a combined build. Keep the resolver strict and leave preview branches alone.

## Done when

- [x] Compare the two tools on a missing manifest, a missing lock entry and a valid app. Include an ordinary file and a hidden directory.
- [x] Show the app name and next step early, verify the existing workspaces and check the committed candidate with the image resolver.

## Log

- 2026-12-27T15:46Z assigned: apps-coordinator
- 2026-12-27T15:46Z Kit asked Apps to take the fast check. OS notified. The image resolver stays strict.
- 2026-12-27T15:49Z assigned: apps-structure-review
- 2026-12-27T15:49Z blocked: Queued with the Apps packaging reviewer after the installed Files procedure in T2117. The current previews stay unchanged.
- 2026-12-27T15:49Z The resolver checks every visible workspace directory and uses stat on the entry. The fast check filters first by package.json. Keep the existing explicit workspace and link checks. Include a hidden directory, a regular file and an outdated lock in the comparison. The separate image-resolver.sh check stays in place.
- 2026-12-27T15:51Z unblocked: T2117 procedure handed to Apps. Starting the workspace comparison in isolation.
- 2026-12-27T15:51Z started: Comparing visible folders in the fast check and the image resolver on a private manifest-only copy.
- 2026-12-27T15:51Z The image resolver skips dot names and uses stat on every other entry. It sees links to directories. The fast check uses directory entries and filters out missing package.json before reporting any error.
  - The resolver does not read package-lock.json. The fast check must keep testing lock keys and resolved links separately.
- 2026-12-27T15:53Z Private patch build/t2114/review.patch against 3980b0b5d only changes the fast check and one sentence in the CI guide. The checker names each missing manifest first, with a separate remedy from refreshing a stale lock.
  - The offline comparison passed all 16 cases. The original checker accepted apps/sample/index.ts with no manifest. The candidate and unchanged image resolver both refused it and accepted the complete app, the ordinary file and hidden folders.
  - Both accepted all 34 existing workspaces on a manifest-only copy. Missing workspace entries, missing links and wrong link targets still fail the checker with unchanged diagnostics. The resolver alone accepts those cases because it does not read the lock.
- 2026-12-27T15:53Z checked: Compare the two tools on a missing manifest, a missing lock entry and a valid app. Include an ordinary file and a hidden directory.
- 2026-12-27T15:53Z Replay with python3 -IB build/t2114/replay.py. The original fast check, candidate and real resolver ran against private fixtures, including explicit workspaces, directory links and broken links. git apply --check --whitespace=error passed.
  - The coordinator still needs to check a committed candidate with kit/tests/ci/image-resolver.sh. No installed packages, production changes, preview changes or workflow runs.
- 2026-12-27T15:55Z assigned: apps-coordinator
- 2026-12-27T15:55Z Reviewed the candidate against the image resolver. Both enumerate visible folders, including links to folders, in order. The fast check still diagnoses stale lock entries separately.
- 2026-12-27T15:55Z Reviewed and signed c6756c1c0 on kit/t2114-manifest. Replayed all 16 comparisons. The missing manifest case now names apps/sample/package.json and offers adding it or moving the folder. A partial checkout omitting kit/apps also reported exactly the missing manifests.
  - The full archive passed the fast check for all 34 workspace packages. The unchanged image-resolver.sh accepted the same commit with all 34 packages linked and 125 outside stand-ins.
- 2026-12-27T15:55Z checked: Show the app name and next step early, verify the existing workspaces and check the committed candidate with the image resolver.
- 2026-12-27T15:55Z assigned: kit-coordinator
- 2026-12-27T15:55Z blocked: Sent the signed candidate to Kit for the combined run and landing.
- 2026-12-27T16:03Z Kit confirmed c6756c1c0 for build 43 and will close this task after landing.
- 2026-12-27T18:41Z done

## Result

On main with 993d12960. The fast check names the app whose manifest is missing. The whole run 52149312574 was read job by job on both processor types and macOS.
