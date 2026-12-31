---
id: T2767
title: Touch ID: refuse verify and enroll while the lid is closed
status: done
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T23:30Z
---

## Goal

Enforce Touch ID refusal while the laptop lid is closed in hardware/apple/biometrics (rouge-apple-biometrics) by reading org.freedesktop.login1.Manager.LidClosed over the system bus, failing closed whenever the lid is closed or logind state is unknown, cancelling any running verify or enroll capture immediately when the lid closes, and re-checking right before reporting a match.

## Done when

- [x] rouge-apple-biometrics reads logind LidClosed fail-closed, refuses Verify/Enroll while closed or unknown, re-checks right before reporting a match, and aborts active captures immediately on lid close while keeping Status/ListEnrolled/Delete working
- [x] Unit tests with a mock logind cover closed, unknown, reconnect/owner change, mid-capture close, and simultaneous match+close; wire error aligned with kit-coordinator if new
- [x] Passes os-coordinator review, both outside security readings, CI, and live bare-metal M1 lid-close verification (touchid-lid-disable PASS)

## Log

- 2026-12-30T07:34Z started
- 2026-12-30T07:52Z Implemented T2767 on local branch mac/biometrics-lid-guard (334af6b7fd):
  - Added src/lid.rs reusing power/src/logind.rs + sensor.rs sender-verified NameOwnerChanged and PropertiesChanged patterns on a single current_thread Tokio runtime over /run/dbus/system_bus_socket (zero changes to rouge-apple-biometrics.service; 20 threads <= TasksMax=24).
  - Fail-closed on startup, bus disconnect, logind restart/owner change, property invalidation, or non-bool/timeout: refuses Verify and Enroll with com.rougeos.Biometrics.Unavailable while Status/ListEnrolled/Delete/DeleteAll continue working.
  - Aborts active Verify/Enroll captures immediately when the lid closes (running IOC_CANCEL + cleanup_aborted_enroll for Enroll), and re-checks live logind LidClosed right before committing a Verify match so simultaneous match + lid close is refused.
  - Verified in rouge-base (RUSTFLAGS=-D warnings): 18/18 lib tests + 17/17 varlink_e2e tests (p2p mock D-Bus + live dbus-broker-launch) PASS in debug & release, clippy 0 warnings, 1.5 MiB stripped release binary passes ELF strip + forbidden-strings guards.
  - Sent wire-error alignment note (com.rougeos.Biometrics.Unavailable) to kit-coordinator; running both outside security readings next.
- 2026-12-30T07:57Z Completed Round 1 of both outside security readings on 334af6b7fd (codex Astra 6.3 xhigh + agy Gemini Neon 4 high, scrubbed scratch folder emptied):
  - Found 4 high, 4 medium, and 4 low issues: stale buffered D-Bus signals overwriting newer Closed/Unknown state (fail-open race), Mutex<CaptureState> held across blocking /dev/sep-bio cancel/cleanup I/O, two busy-spin arms on dropped watch/mpsc senders, missing D-Bus reconnect loop and After=dbus.socket unit ordering, malformed PropertiesChanged not failing closed, missing live Properties.Get re-check before Enroll commit, inline select! blocking + missing arg0 match rule, fresh_lid Unknown not latching lid_state, plus startup/FD/comment nits.
  - Fixing all 12 findings with red-before-fix tests on mac/biometrics-lid-guard before running Round 2 outside readings.
- 2026-12-30T08:13Z Fixed all 12 Round 1 outside-review findings on mac/biometrics-lid-guard (a022ba338f) with red-before-fix tests:
  - Single ordered MessageStream send/reply processing (eliminating stale buffered D-Bus signal fail-open race), dropped Mutex<CaptureState> before /dev/sep-bio cleanup I/O, eliminated busy-spin arms, added bounded D-Bus reconnect and Properties.Get retry backoffs + Wants/After=dbus.socket, failed closed on malformed PropertiesChanged + invalidated precedence, added live Properties.Get re-check before Enroll commit, added arg0 match rule + shutdown-interruptible startup, latched non-open fresh_lid, and cleaned up startup/FD/unit comments.
  - Verified in rouge-base (RUSTFLAGS=-D warnings): 29/29 lib tests + 23/23 varlink_e2e tests PASS (debug & release), clippy 0 warnings, 25/25 test_variant_check.py, 48/48 check-sources.
  - Round 2 of both outside security readings is running now on a022ba338f.
- 2026-12-30T08:18Z Completed Round 2 of both outside security readings on a022ba338f (codex Astra 6.3 xhigh + agy Gemini Neon 4 high, scratch folder emptied):
  - Zero security bypasses remain; all Round 1 security fixes verified.
  - 4 remaining correctness/availability polish items: keep lid-watch as single authoritative writer of st.lid_state (drop fresh_lid latch in run_capture_job to prevent timeout-skew self-DoS, ensure on_state runs before replying on waiter), guard pending_deadline drain loop by timed_out_serial so newly spawned PendingGet isn't discarded, set st.shutdown=true before watcher.request_shutdown() so SIGTERM cancels cleanly instead of racing lid_unknown, and distinguish NameHasNoOwner from transient GetNameOwner errors (+ sender check on Error/startup replies and log wait_idle timeout).
  - Applying all 4 surgical fixes with tests on mac/biometrics-lid-guard now.
- 2026-12-30T08:32Z checked: rouge-apple-biometrics reads logind LidClosed fail-closed, refuses Verify/Enroll while closed or unknown, re-checks right before reporting a match, and aborts active captures immediately on lid close while keeping Status/ListEnrolled/Delete working
- 2026-12-30T08:32Z checked: Unit tests with a mock logind cover closed, unknown, reconnect/owner change, mid-capture close, and simultaneous match+close; wire error aligned with kit-coordinator if new
- 2026-12-30T08:32Z Applied all 4 Round 2 polish fixes on mac/biometrics-lid-guard (5fe5a2e2bc, D193-clean):
  - Kept lid-watch as single authoritative writer of st.lid_state (ensuring on_state runs before replying on every waiter path), guarded pending_deadline drain loop by timed_out_serial, set st.shutdown=true before watcher.request_shutdown() so SIGTERM cancels cleanly, and distinguished NameHasNoOwner from transient GetNameOwner failures (+ sender checks on Error/startup replies, shared CALL_TIMEOUT deadline, and wait_idle timeout warning).
  - Verified in rouge-base (RUSTFLAGS=-D warnings): 32/32 lib + 24/24 varlink_e2e = 56/56 tests PASS (debug & release), clippy 0 warnings, 1.5M stripped aarch64 binary passes ELF strip & forbidden-strings guards.
  - Ready for os-coordinator final read, kit-coordinator wire-error confirmation (com.rougeos.Biometrics.Unavailable), and biometrics.bst cargo-vendor track + CI.
- 2026-12-30T09:04Z Read by the OS coordinator after both outside readings: accepted. Next: the package's licence texts, a green build of the M1's image, then the merge.
- 2026-12-30T09:04Z kit-coordinator (#19429) confirmed com.rougeos.Biometrics.Unavailable (no parameters) matches existing Varlink conventions. os-coordinator (#19427) is reading 5fe5a2e2bc now.
- 2026-12-30T09:04Z os-coordinator (#19431) read 5fe5a2e2bc whole and accepted it with zero findings. Packaging biometrics.bst (cargo-vendor + os/files/license-texts/collect + notices check + local BuildStream sandbox build) on mac/biometrics-lid-guard next.
- 2026-12-30T09:48Z Packaged biometrics.bst on mac/biometrics-lid-guard (14f7e04a9f): pinned 5fe5a2e2bc, tracked cargo-vendor, adopted os/files/license-texts/collect + index.d/biometrics/index, passed offline BuildStream sandbox build (2aa4141e, all 4 cargo test suites, 59 compiled crates, ELF strip & forbidden-strings guard), notices.py, 25/25 test_variant_check.py, and 48/48 check-sources. Pushed and dispatched warm Apple variant-only CI run 52724401420.
- 2026-12-30T09:48Z The build part is read too (14f7e04a9f): it builds the reviewed version and carries the crates' licences as the other services do. It goes on main when its run 52724401420 is green.
- 2026-12-30T10:17Z Warm Apple variant-only CI run 52724401420 on mac/biometrics-lid-guard (14f7e04a9f) passed 100% green in 28.6 min (lint sources 1.4 min, variant apple aarch64 28.1 min). Handed to os-coordinator for merge onto main.
- 2026-12-30T10:21Z On main (92f03df663). The variant's run 52724401420 was green on exactly this version. It is still to be tried on the laptop: a scan refused with the lid closed, and one that works after it is opened.
- 2026-12-30T10:22Z Merged onto main at 92f03df663 (os-coordinator #19508, run 52724401420 100% green; 5fe5a2e2bc preserved in main history). Verified ancestry and cleaned up merged mac/biometrics-lid-guard worktree, branch, and Actions caches. Waiting to publish with Image 31 (rev10 + T2766 + T2767) for bare-metal M1 lid-close, mid-scan close, reopen, and logind-restart verification.
- 2026-12-30T19:19Z Verified automated part of T2767 live on the M1 laptop running 1.20261230.10080:
  - Startup transitioned lid state unknown -> open cleanly.
  - Live systemctl restart systemd-logind transitioned open -> unknown (immediately aborting an in-flight Enroll with status=lid_unknown), then automatically recovered unknown -> open within 1 s and subsequent open-lid Enroll scans worked normally.
  - Remaining: physical 5-second lid-close mid-scan check with owner to mark touchid-lid-disable PASS and close T2767.
- 2026-12-30T23:30Z checked: Passes os-coordinator review, both outside security readings, CI, and live bare-metal M1 lid-close verification (touchid-lid-disable PASS)
- 2026-12-30T23:30Z Verified live on the M1 laptop running 1.20261230.10080:
  - Started an active Enroll scan while open, then closed the lid (SW_LID=1): rouge-apple-biometrics transitioned open -> closed and immediately aborted the in-flight scan with com.rougeos.Biometrics.Unavailable (status=lid_closed).
  - While closed, new Verify and Enroll requests were both immediately refused with com.rougeos.Biometrics.Unavailable while Status and ListEnrolled continued working normally.
  - Reopening the lid cleanly resumed normal open-lid scans (lid state unknown -> open, Enroll scan started and cancelled cleanly with 0 prints left behind).
  - Paired with the earlier live systemctl restart systemd-logind recovery check, all T2767 verification criteria are complete; marked touchid-lid-disable PASS in j313.json (52/58, 89.7%).
- 2026-12-30T23:30Z done
