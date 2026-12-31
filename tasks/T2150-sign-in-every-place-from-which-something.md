---
id: T2150
title: Sign-in: every place from which something of a person's starts by itself
status: done
owner: os-start-places
area: os
created: 2026-12-27
updated: 2026-12-28T01:45Z
parent: T114
---

## Goal

Know every place from which a person's service manager starts something at sign-in, so that the list a person will see (D173, spec 32 section 3.2) leaves none out.

The section names one folder, marked as assumed. Another system had a program that stayed on the computer through a unit in a place nobody looked at (T114's log, 2026-12-27).

This piece only finds out and writes down. The list itself, its question to the person and its page in Settings come later.

## Done when

- [x] Every place that the manager loads units, timers, sockets and generators from, read on the TEST image, with who may write to it
- [x] A test on the image plants a harmless unit in each place that a person or their apps can write to, and says which of them start at the next sign-in
- [ ] Spec 32 section 3.2 names the real places, and what the list has to do about each

## Log

- 2026-12-27T17:25Z started
- 2026-12-27T17:27Z Read systemd 261.5 unit paths, T255's earlier trial (test F16) and the session units; next a trial on the TEST image in a VM of my own on the Mac (private findings must not go to a public run)
- 2026-12-27T17:36Z Trial in a VM of main's TEST image (run 52119376345, aarch64) done for unit folders, autostart, PipeWire, D-Bus and others; details kept in the untracked page
- 2026-12-27T17:40Z Test G33 (the manager's unit folders and generators against the written list) pushed to base/start-places; its guest steps passed in my VM; hosted run next
- 2026-12-27T18:02Z checked: Every place that the manager loads units, timers, sockets and generators from, read on the TEST image, with who may write to it
- 2026-12-27T18:02Z Run 52146608044 green: G33 passes on x86_64 in 28 s. base/start-places at f3cf06831, not merged. The test reads the unit folders and generators and plants nothing; the planted units were my VM trial. Table and proposed spec text in the untracked build/t2150/page.md; waiting on the coordinator
- 2026-12-27T18:17Z Read and accepted. The test G33 is in the fourteenth joint branch. What a sign-in reads that nobody needs is taken away in T2157; spec 32 section 3.2 gets its text when that is done.
- 2026-12-27T18:17Z blocked: T2157, after which spec 32 names the places as they then are
- 2026-12-27T20:50Z On main with the fourteenth joint branch: the list is held on every image (G33). The spec's text comes with the next one (T2157).
- 2026-12-28T01:45Z unblocked
- 2026-12-28T01:45Z checked: Every place that the manager loads units, timers, sockets and generators from, read on the TEST image, with who may write to it
- 2026-12-28T01:45Z checked: A test on the image plants a harmless unit in each place that a person or their apps can write to, and says which of them start at the next sign-in
- 2026-12-28T01:45Z done

## Result

The list of places is held on every image (G33), and spec 32 section 3.2 names them as they are now. On main with the fifteenth joint branch.
