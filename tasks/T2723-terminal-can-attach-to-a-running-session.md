---
id: T2723
title: Terminal can attach to a running session from its installed package
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:08Z
parent: T507
---

## Goal

Terminal needs to open a shell in a development environment and return to the same running program (T507, T2721). OS is preparing the signed app’s access in T2722.

The packager currently declares only Software’s service socket. Agree the Terminal declaration and in-app location with OS. The regular service call supports a reply or progress. Attach upgrades that same connection to a stream. The reply and the first history bytes may arrive together.

Use the Attach method in os/services/environments/com.rougeos.Environments.varlink on the image 31 branch as the small example. Apps will handle which session to use and what to show after a disconnect.

## Done when

- [ ] The installed com.rougeos.Terminal package can reach the service under the grant in T2722. Other apps gain no access.
- [ ] Apps can attach through a supported interface, keep the first bytes after the reply, receive output and size changes, type and detach. Closing a window leaves the session running.
- [x] Show Apps how to connect T2721, including the end of replay and the distinction between a lost connection and a program exit.

## Log

- 2026-12-30T04:25Z Agreed with Apps on who does what:
  - Here: the upgraded call and a two-way byte stream, nothing of what the bytes mean.
  - Apps (T507): the frames of a session, taken apart and put together.
  - T2721: the grid, input and output, and a replay in which it draws only.
- 2026-12-30T04:36Z The base has given the in-app path and the declaration (T2722, for image 32).
  - The socket: rouge-environments/sessions.sock in the runtime folder, the same inside and outside the sandbox; the package declares that one file, read-only.
  - Only the image's own Terminal is answered. For development: a client outside a sandbox on image 31 or later.
- 2026-12-30T04:52Z started
- 2026-12-30T04:54Z started
- 2026-12-30T05:01Z Built on kit/t2723-stream: openServiceStream (bytes both ways after an upgraded call) and the kit.usesEnvironmentSessions field, Terminal only. Package checks pass locally. Hosted arm64 and x86_64 jobs started.
- 2026-12-30T05:12Z Hosted jobs on arm64 and x86_64 (gh-52684119675, gh-52684156575) passed: the stream's 14 checks ten times over, serviceCall and the packaging tests; each of 12 pieces taken out turns a check red. Head 44c3ed93cc. The kit workflow with x86_64 is running (52684731250).
- 2026-12-30T06:07Z Kit workflow 52684731250 (arm64, x86_64 and macOS) passed on 44c3ed93cc: no FAIL lines, the UNJUDGED ones are of checks this change does not touch.
  - Built and on kit/t2723-stream, ready for review: the stream call, the declaration for Terminal only, the example and the changes entry.
  - Not checked: the installed Terminal and the real service (needs image 32).
- 2026-12-30T06:07Z checked: Show Apps how to connect T2721, including the end of replay and the distinction between a lost connection and a program exit.
- 2026-12-30T06:07Z Read whole by the coordinator and accepted at 44c3ed93cc. It goes into the 80th build with the browser's line.
  - The first two items need the real service, and the installed Terminal on the image that has it (32).
- 2026-12-30T06:29Z Apps' client worked against this stream (44c3ed93cc) in an OS job on x86_64 (52692129895), outside and inside a stand-in Terminal: size 33 by 96, detach, 120 lines of replay and the same shell again. Left: the installed package, and closing a window.
- 2026-12-30T10:08Z On main with the 80th build of the desktop (2ccd649152). The full runs were green on both processors.
