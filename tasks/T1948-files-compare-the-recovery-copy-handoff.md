---
id: T1948
title: Files — Compare the recovery copy handoff with Kit’s open file reader
status: queued
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T04:23Z
parent: T1155
---

## Goal

T1872 kept an original file open in a simulation. Kit T1865 now accepts that open file. Compare the simulated handoff with the current Files queue and Kit call.

Use generated local files only. Separate a replacement before the decision from one after it. Real account and installation changes still depend on T770 and T1331.

## Done when

- [ ] Check the new call against the previous simulation. Identify where to recheck the current installation and how long each side owns the open file.
- [ ] Use the cached reader if available to compare an original and a replacement with distinct contents. Check an existing destination survives. Record the limits of the check and leave the live app alone.
