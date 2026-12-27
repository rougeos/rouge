---
id: D198
title: An account's subordinate IDs, for its rootless containers, come from a fixed rule on its ID and are stored nowhere; 1,023 accounts on a machine
status: decided
date: 2026-12-22
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/04-state-model.md
  - specs/26-account-service.md
---

# D198: An account's subordinate IDs, for its rootless containers, come from a fixed rule on its ID and are stored nowhere; 1,023 accounts on a machine

An account whose user ID is `n` has the 65,536 user IDs, and the same 65,536 group IDs, that start at `0x70000000 + (n - 1000) * 0x40000`. The account service writes them to `/etc/subuid` and `/etc/subgid` at its start and after every change to the accounts. Nothing is stored: the range is a function of the account's ID.

**Status:** decided on 2026-12-22 by the base system's coordinator, in task T215 (containers). It was not put to the owner as a question: it fills in a line the state model already had. Its one consequence a person could meet, the limit of 1,023 accounts on a machine, is told to the owner with the merge.

## Context

Rootless containers need a range of user and group IDs besides the account's own: a container image has files owned by several users, and each of those users is mapped to one ID of the range. Without a range, Podman maps a single ID and says so, and a build that changes a file's owner fails. Both were seen on the image before this change (task T215: part CT failed on `main`'s image).

Two programs read the ranges: `newuidmap` and `newgidmap`, which set up the mapping, and Podman. On our image both read the files `/etc/subuid` and `/etc/subgid`. systemd 261's user database has no field for these ranges.

Our accounts are not made by the usual tools. The account service ([spec 26](../specs/26-account-service.md)) makes them, and `/etc` is a copy in memory that is made again at every start. The state model ([spec 04](../specs/04-state-model.md)) already had the line this decision fills in: subordinate ranges are "generated each boot from a fixed rule on the UID".

## The rule

- **Which accounts.** The service gives account IDs from 1000 to 2022 only, so that every account it makes has a range. That is 1,023 accounts on one machine.
- **The range.** 65,536 IDs from `0x70000000 + (n - 1000) * 0x40000`, for user IDs and for group IDs alike.
- **Room to grow.** The three blocks of 65,536 after each range stay empty. A later version can give an account more IDs without moving its first range.
- **Where it sits.** `0x70000000` to `0x7FFDFFFF` is the block systemd 261 leaves unused: above the system's users, the accounts, the dynamic users and the container ranges of systemd's own tools (which end at `0x6FFFFFFF`), and below its "foreign" range (`0x7FFE0000`) and 2^31.
- **Reuse.** An ID given to an account since the machine started is not given to a new account before the next start. The list is kept in `/run`. An account's files outside its folder are only in memory (`/tmp`, `/var/tmp`, `/dev/shm`, `/run`), so they are gone by then.
- **Failing closed.** No account is created while the list or the two files cannot be written, and no account is created without a range.
- **Sign-out.** A sign-out ends the processes that run as the account's subordinate IDs too, and waits for them; a container left running would keep the account's folder open.

This is version 1 of the rule. A folder whose record names no rule was made under it.

## Options considered

- **A fixed rule on the ID, nothing stored (chosen).**
- **Ranges given out one by one and stored** in the machine's own area. Any free slot could be used and the limit on accounts would be higher. It means a new stored format, something for an older image to misread after going back, and a folder taken back in after a reset whose files would no longer match the range it is given.
- **A module of ours for the library that looks ranges up** (libsubid, through the name service). No file would be needed. It is a new library loaded into `newuidmap`, a program that holds a capability. Ruled out for that.
- **systemd's user database.** It has no support for subordinate ranges in 261.

## Why this one

- **Nothing new to store.** The same ID gives the same range after a restart, an update, going back to an older image (which simply writes no file) and a folder taken back in after a reset. There is no format to migrate and nothing to repair.
- **It was already the state model's line.** The proof of concept for accounts had found that rootless Podman needs the ranges and that the earlier account manager did not provide them, and the state model had settled on a rule on the ID.
- **It is small.** One function, checked against fixed values in the service's tests, and two files written from the records the service already owns.

## What it costs

- **1,023 accounts on one machine**, where the block could hold 4,094 with ranges side by side. The gap between ranges was chosen after both outside reviews of the first version, so that a range can grow without moving; the limit is the price.
- **An account's ID cannot change.** Files in an account's container storage are owned by IDs of its range. Moving an account to another ID would mean rewriting the owner of every such file. Nothing does that today.
- **The rule's numbers are a format.** Changing the base, the gap or the count is a new version of the rule, with a way for existing folders to keep theirs.
- **An account made outside the range gets none.** A record with another ID (an older one, taken back in) keeps working without a range; the service logs it.

## How it was checked

- Part CT of the accounts tests (CT1 to CT9, in a job of its own): the ranges as the rule gives them; a build with several users; two accounts' ranges never overlap, and `newuidmap` refuses another account's range; a container running at sign-out is ended and waited for; the ranges are the same after a restart of the machine; systemd's own ranges are still where the rule assumes.
- The service's unit tests, which run in the image's build since this change.
- The service's sources were read by both outside harnesses before the merge; the gap between ranges, failing closed and the sign-out's wait come from those readings.

## Links

- [spec 04](../specs/04-state-model.md), the table of state: "Subordinate UID ranges".
- [spec 26](../specs/26-account-service.md), creating an account and sign-out.
- `os/accounts/src/subid.rs`.
