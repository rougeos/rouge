---
id: T2563
title: Licensing (D477): root GPL-3.0-only, kit MIT OR Apache-2.0, desktop GPL-3.0-only, and notices checks
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:24Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) switches the repository default license to `GPL-3.0-only` while keeping the `kit/` app framework dual-licensed `MIT OR Apache-2.0`, with external GPL code kept strictly separate under its own `NOTICE`.

Kit owns the shared root scaffolding and license-check updates so the other areas can update their folders cleanly without breaking CI:

- Replace root `LICENSE` with `GPL-3.0-only` (and add a short header or README note pointing to `kit/`'s `MIT OR Apache-2.0` exception).
- Add `kit/LICENSE-MIT`, `kit/LICENSE-APACHE`, and `kit/LICENSE`, and update `kit/` Cargo/npm manifests to `MIT OR Apache-2.0`.
- Verify the boundary so nothing shipped to third-party app developers links or embeds GPL code (review `kit/system/` — which links `os/who` — and `kit/crates/core/src/password_calls.rs`'s `include_str!` of `.varlink` files).
- Update `desktop/` manifests to `GPL-3.0-only`.
- Update `settings-notices.toml`, `kit/tests/ci/notices.py`, and `kit/system/tests/spdx.py` to recognize Rouge's split license (`GPL-3.0-only` + `MIT OR Apache-2.0`) so `os`, `apps`, `mac`, and `branding` can flip their folders cleanly.

Schedule after Build 70 lands so nothing in flight is disturbed.

## Done when

- [x] Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- [x] kit/ crates and packages shipped to third-party app developers declare MIT OR Apache-2.0 and link zero GPL-3.0-only code (including checking kit/system/ and kit/crates/core/src/password_calls.rs)
- [x] desktop/ crates and packages declare GPL-3.0-only
- [x] settings-notices.toml, kit/tests/ci/notices.py, and kit/system/tests/spdx.py support the D477 split license cleanly and pass CI

## Log

- 2026-12-29T08:50Z assigned: kit-coordinator
- 2026-12-29T08:50Z The two borders are settled (lead, 2026-12-29).
  - Inside kit/, these are GPL-3.0-only: the desktop's shell (kit/apps/shell and shell-*), kit/apps/lock, kit/apps/tasks and kit/system. The rest of kit/ is MIT OR Apache-2.0, and the check refuses an import from it into one of those folders.
  - The services' interface files (os/**/*.varlink) are MIT OR Apache-2.0, each with its line at the top.
  - Work starts when the 70th build is on main.
- 2026-12-29T08:56Z Owner (2026-12-29) approved T2570 (2-stage move of kit/system/ -> desktop/system/, kit/apps/shell* + lock -> desktop/, kit/apps/tasks + website-shots -> tools/) ahead of T2563 so kit/ is 100% MIT OR Apache-2.0 with zero internal GPL carve-outs. Sequence T2563 right behind T2570 after Build 70 lands and kit-coordinator rotates.
- 2026-12-29T12:41Z The last border is settled (lead, 2026-12-29).
  - kit/apps/canvas and kit/apps/prototypes are our own tools: GPL-3.0-only. They move to tools/ once the owner has answered T2594, T2595 and T372, so that open previews are not disturbed. Until then the license check names both as exceptions for a time.
  - The component test that imports a card of the desktop (test/app/noticeSide.tsx) moves beside the desktop.
  - kit/packages/canvas stays in kit/, MIT OR Apache-2.0, and imports nothing of the desktop.
  - Work starts when the move (T2570) is on main.
- 2026-12-29T13:03Z assigned: t2563-licenses
- 2026-12-29T13:04Z started
- 2026-12-29T13:06Z License files: root LICENSE is GPL-3.0 (the official text as web/LICENSE has it), kit/LICENSE, LICENSE-MIT (the old root text), LICENSE-APACHE (the copy in os/files/license-texts), a root README with the exception. Looked at headers first: Smithay-derived files, vendored wayland-backend and Tiwi, fonts, Lucide and the protocol XML keep their own.
- 2026-12-29T13:06Z Manifests switched (Cargo, npm, the root lock's own entries). The vendored wayland-backend keeps MIT; icons is ISC AND (MIT OR Apache-2.0). apps/ entries in the lock stay MIT for the apps' area.
- 2026-12-29T13:07Z Moved noticeSide.tsx and card_side.py to desktop/apps/shell-notices/test; part notice-side stays in shard 8 and builds it from the desktop's program folder (as 177-menubar does). shards.py check passes. Not run: it needs a workflow.
- 2026-12-29T13:13Z Checks in: kit/tests/ci/border.py, run by notices.py (also --files, so check-sources holds it). Seen red: a kit import into desktop, a Cargo path dependency, an include_str!, a wrong manifest license. Here: notices.py full and --files, licences.py, shards.py check, shards_test, plan_test, tsc -p kit, os/tools/check-sources (43 passed, 4 need Linux). No workflow run.
  - For the coordinator, not decided (the check prints each and passes):
  - kit embeds desktop/compositor/protocols/rouge-painter-v1.xml ('licensed as the compositor is') and rouge-quit-v1.xml (no license line)
  - a unit test of kit-core embeds os/accounts/examples.jsonl and os/services/network/examples.jsonl
- 2026-12-29T13:15Z Done on kit/t2563-licenses, head c23f669de0, pushed with [skip ci]. A packaged app now carries kit/'s license files (package.test updated, all pass). For OS: elements that install the root LICENSE as the framework's (node-host.bst, web-engine.bst) would now install GPL text.
- 2026-12-29T13:15Z Correction to the line above: the head is 93f56db4e8, pushed.
- 2026-12-29T13:15Z Built (kit/t2563-licenses, 93f56db4e8), read by the coordinator, and accepted for the 73rd build.
  - The root is GPL-3.0-only, kit/ is MIT OR Apache-2.0, and a check holds the border: no import, link or embedded file from the one into the other.
  - An app packaged with the framework carries the framework's license files, not the root's.
  - Asked of the lead: whether our two window protocols and two files of interface examples follow the rule of the services' interface files.
  - Asked of the base: its elements that install the root's license as the framework's, and the license line in 12 interface files.
  - Not run yet: the notice card's check in its new place, which the 73rd's run shows.
- 2026-12-29T13:15Z assigned: kit-coordinator
- 2026-12-29T13:20Z The last border is decided (lead, 2026-12-29): what describes an interface is MIT OR Apache-2.0. That is the compositor's window protocols and the services' examples, beside the .varlink files. In the branch now, with the record D477; the check has no open entries left.
- 2026-12-29T14:32Z OS half started on base/licences-73: interface files, notes beside the examples, os/ manifests and license texts.
- 2026-12-29T14:52Z OS half pushed (base/licences-73, head 8dec3342e2), to land with the desktop's 73rd pin. Source checks and notices pass, also in a trial merge with Kit's branch; the services' tests that could run here are as before the change.
- 2026-12-29T14:52Z The base's half is written and checked: the interface files and examples may be used by anyone, our own programs are under the GPL. It goes in together with the desktop's 73rd version. One folder, a driver that is loaded into apps, waits for a decision.
- 2026-12-29T14:56Z The video translator is MIT OR Apache-2.0 on base/licences-73 (11aa4e93d6); notices and source checks pass.
- 2026-12-29T14:56Z Decided by the lead: the driver that is loaded into apps may be used by anyone, as the framework may. Everything of the base's half is ready and waits for the desktop's 73rd version.
- 2026-12-29T15:23Z checked: Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- 2026-12-29T15:23Z checked: Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- 2026-12-29T15:23Z checked: Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- 2026-12-29T15:23Z checked: Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- 2026-12-29T15:23Z done
- 2026-12-29T15:24Z checked: Root LICENSE is GPL-3.0-only (noting kit/ exception), and kit/ carries LICENSE-MIT, LICENSE-APACHE, and a short kit/LICENSE explaining MIT OR Apache-2.0
- 2026-12-29T15:24Z checked: kit/ crates and packages shipped to third-party app developers declare MIT OR Apache-2.0 and link zero GPL-3.0-only code (including checking kit/system/ and kit/crates/core/src/password_calls.rs)
- 2026-12-29T15:24Z checked: desktop/ crates and packages declare GPL-3.0-only
- 2026-12-29T15:24Z checked: settings-notices.toml, kit/tests/ci/notices.py, and kit/system/tests/spdx.py support the D477 split license cleanly and pass CI

## Result

On main with the 73rd build (038043d043): GPL-3.0-only for the repository, MIT OR Apache-2.0 for the framework and for what describes an interface, and a check that holds the border. The base's half is T2564.
