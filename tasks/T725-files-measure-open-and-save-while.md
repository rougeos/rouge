---
id: T725
title: Files — Measure Open and Save while another window is busy
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:36Z
parent: T659
---

## Goal

Exercise the D509 process choice before connecting a live portal. Run the real request controllers from T707 in one process alongside the folder cache, a busy browser and the controlled thumbnail readers. Start with generated small and large folders.

Use the same directory size as T717 for comparison. Separate controller measurements from window presentation, end-to-end opening and real picture decoding. Keep this independent of the design samples.

## Done when

- [x] Measure time to a usable listing, event loop delays, cancellation and memory with one browser and two callers. Compare cold and warm cache runs to an idle baseline.
- [x] Cancel before first listing and during a held read. Show the other request stays usable and no stale result can change it. Check cleanup after repeated requests.
- [x] Report the largest delays, their likely cause and a focused next check. Record what remains for real windows, portal calls and decoder integration.

## Log

- 2026-12-23T10:32Z started: Measuring two generated T707 callers beside a Files browser using actual shared cache and T711 background queue with controlled readers. Comparing idle, concurrent reading and synchronous ordering on 12,000 entries. No native windows or portal calls.
- 2026-12-23T10:33Z Pilot on macOS arm64 used d67f10f08 with two T707 requests and the real folder cache, reader checks and T711 thumbnail queue. Generated two 128-row folders and one 12,000-row folder under build. The timer varied widely in the pilot. Repeating in interleaved fresh processes, separating two occupied background slots from a synchronous sort.
  - Time to usable means both requests have sorted and indexed their target listing and given the queue their first 24 keys. The first Home snapshot is measured separately. Only the chooser controllers and cache run here. The browser workload reproduces the sort and index in Files, without a rendered view.
- 2026-12-23T10:35Z Seven interleaved fresh macOS arm64 Node 26.15.1 processes per case, each with a second request pair in the same cache. Medians below in ms, first use then reopen. Home was already subscribed. The OS could cache the generated files.
  - Two 128-row destinations took 17.68 and 2.85 idle. With both background slots held by the browser they took 8.15 and 5.41. Holding both did not prevent either request getting a listing. Idle first use ranged up to 56.58, so comparisons across processes are noisy.
  - Queued just before ordering the browser’s 12,000 rows with those slots held, the two small requests took 38.81 and 39.72. Dispatch accounted for 25.67 and 27.20, close to the sort and index at 25.37 and 26.86. Median worst delay of a 1 ms timer per run was 25.49 and 26.31 versus idle 8.53 and 0.74.
  - With a concurrent uncached browser read, small listings were ready at 17.19 before browser work finished at 70.99. On warm reuse the cached rows were sorted before dispatch. The median pair then took 33.97 and the slowest pair took 141.69 including 122.79 of ordering.
- 2026-12-23T10:35Z Both requests visiting the same 12,000-row folder from Home took 92.17 and 68.43 ms. Each sorted and indexed the shared entries. Worst pair 247.84 ms, largest timer delay 192.98 ms. Median RSS growth at completion was 8.14 and 1.05 MiB, versus idle 0.38 and 0.06, held 0.16 and 0.03, and ordering 0.89 and 0.50. Point differences include the browser work and exclude initial setup.
  - Across 32 cycles, cancellation before Home was ready took 0.072 ms median after dispatch. Cancelling with two thumbnail reads held took 0.073 ms. The survivor kept its draft and returned the intended target each time without writing. All 64 late results discarded, all 253 file handles closed. No pending reads or extra subscribers at cleanup. Post-collection heap grew from 10.00 to 10.32 MiB, resident memory from 96.63 to 99.92 MiB.
  - Checking cancellation delayed by a simultaneous sort separately. No windows, portal, helper decoding or real user documents.
- 2026-12-23T10:35Z A follow-up queued cancellation in the same process with the same two held readers, alternating 12 trials per condition. Cancellation itself took 0.069 ms median in both. Total wait was 0.15 ms idle and 22.73 ms with the browser ordering and indexing 12,000 rows. The slowest cancellation took 28.92 ms. Ordering occupied 22.51 ms wall and 18.31 ms of thread CPU at the median.
  - This points to synchronous row preparation delaying dispatch. Compare sharing a prepared index between two requests with exactly the same immutable snapshot, locale, filter and sort. Measure total readiness, cancellation and retained data when the last view closes. Keep the current implementation while measuring.
  - Real windows, startup, compositor stalls, caller or Files death, portal cancellation and real helper contention still need integration checks. The controlled reader used an injected opener for generated files and held stand-in pictures. No native code, personal files, source edits or design changes.
- 2026-12-23T10:35Z checked: Measure time to a usable listing, event loop delays, cancellation and memory with one browser and two callers. Compare cold and warm cache runs to an idle baseline.
- 2026-12-23T10:35Z checked: Cancel before first listing and during a held read. Show the other request stays usable and no stale result can change it. Check cleanup after repeated requests.
- 2026-12-23T10:35Z checked: Report the largest delays, their likely cause and a focused next check. Record what remains for real windows, portal calls and decoder integration.
- 2026-12-23T10:35Z blocked: Measurements submitted for Apps review. D509 integration checks remain with T659.
- 2026-12-23T10:36Z Reviewed the harness and recomputed the results from 70 listing measurements and both cancellation samples. All 253 handles closed across the first 32 cycles. Sorting before cancellation raised the median total delay from 0.15 to 22.73 ms. The cancellation itself took 0.069 ms in both groups.
  - T729 will compare sharing the order and index when both views have the same listing. Keep the separate browser, portal, native decoder and window presentation checks on T659.
- 2026-12-23T10:36Z done

## Result

A held thumbnail reader did not prevent listing folders. Two dialogs independently sorting 12,000 items took a median 92.17 ms on first use and 68.43 ms on warm reuse in the local controller trial. T729 tests avoiding that duplicate work.
