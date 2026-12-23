---
id: T630
title: Let Files declare that it opens only folders in Home and return refusals to callers
status: queued
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T06:07Z
parent: T594
---

## Goal

The owner chose “Return an error so the requesting app can explain it” in T594.

Today Kit accepts the directory type before Files sees the request. An app asking to show /usr can get success even though Files declines the folder.

Please design a scope check before Kit answers, as suggested in T594. Home for Files is $HOME/user. Files keeps its own checks. Coordinate the declaration and error with Apps and OS.

## Done when

- [ ] Tell Apps how to declare the scope and what error the caller receives. Avoid including private paths in errors.
- [ ] Check refusal outside Home with no window and with a window open. Keep valid opens of Home and its child folders working.
- [ ] Land and tell OS and Apps which revision enables the image check.

## Log

- 2026-12-23T06:07Z assigned: t486-app-lifetime
- 2026-12-23T06:07Z Taken by the kit coordinator, 2026-12-23. The owner's answer was read in T594's own file: "option 1: Return an error so the requesting app can explain it".
  - Given to the agent that built what an app opens (T558) and launch serving's bounds (T584), as a design first: the declaration's shape and the error's name come to the coordinator before any code.
  - The coordinator's lean for the shape: beside kit.opens, a declared place that opened paths must be under, named by a word the framework resolves (the person's home) and never by a path in the package file; judged where the kind is judged, before the call is answered, on the path as resolved (links followed), by the bounds T584 set for reading a caller's paths.
  - The error names the rule and not the path.
  - A new thing a caller can learn from the answer (whether a path is under the home): to be weighed in the design, since any local process can call.
