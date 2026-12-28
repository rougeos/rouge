---
id: T1859
title: Services: an answer that came before the call was written is lost
status: done
owner: t1744-answers
area: kit
created: 2026-12-27
updated: 2026-12-27T02:03Z
parent: T1744
---

## Goal

Our services tell who is calling from the system, not from the call. One that says no answers and closes at once, without reading what was asked.

If that happens before our client has written its call, the write fails, and the client gives up with "not known", although the answer already lies in the connection.

Seen by the base's side on a real machine, in T1744's trial: a caller outside a session was refused, nothing was kept, and our client said that it did not know.

It touches every service of ours that refuses this way. In use it costs a wrong word and no right: "not known" where it should say "not allowed".

The rule: a write that fails is no end. What is there to read is read first and judged; only an end without an answer is a loss.

## Done when

- [x] A service that answers and closes without reading: its answer is what the caller gets, in every one of 400 calls, on both processor types; seen red with the old client
- [x] A call of which nothing was taken and which got no answer ends as not sent, never as not known
- [x] A call that was taken whole and whose connection closed without an answer still ends as not known
- [x] The trial of T1744 on a built system passes whole

## Log

- 2026-12-27T00:07Z started
- 2026-12-27T00:07Z The way, agreed with the coordinator: at a failed write the socket is not yet destroyed, so what lies in it is read directly and judged; with no answer the call is notSent.
- 2026-12-27T00:11Z Done on kit/t1859-early-answer, head c978fc325, for the coordinator to read.
  - arm64 gh-52029481730 and x86_64 gh-52029487780: the call tests 17 passed, 0 failed, three times (400 refusals before a read included); the package 146 tests, 145 passed, 0 failed, 1 skipped, with the trial branch's files laid over it.
  - On the Mac: the old client turns three checks red; three more faults put back, each caught.
  - The trial file is rebuilt with the fix (sha256 c1e532e059d2...), for OS to run again.
- 2026-12-27T00:21Z checked: A service that answers and closes without reading: its answer is what the caller gets, in every one of 400 calls, on both processor types; seen red with the old client
- 2026-12-27T00:21Z checked: A call of which nothing was taken and which got no answer ends as not sent, never as not known
- 2026-12-27T00:21Z checked: A call that was taken whole and whose connection closed without an answer still ends as not known
- 2026-12-27T00:21Z blocked: Read and accepted at c978fc325; joins the thirty-fifth build. The last item waits for OS to run the rebuilt trial file on a built system.
- 2026-12-27T01:31Z On main (bdbc2b254). The last item waits for the base's rerun of the trial on a built system.
- 2026-12-27T02:03Z checked: The trial of T1744 on a built system passes whole
- 2026-12-27T02:03Z done

## Result

The client of our services gives the caller the answer that came, also when the service closes without reading.

- On main since the thirty-fifth build (bdbc2b254).
- The trial of T1744 passes whole on a built system: six of six, on the test PC, 2026-12-27.
