---
id: T646
title: Open the relevant default-app setting from a requesting app
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-27T23:20Z
parent: T572
---

## Goal

The owner, 2026-12-23 UTC, in T572

“We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.”

For example, a PDF reader should be able to open the PDF choice in Settings. The invitation itself grants no permission to change a default.

Please propose a way for installed apps to reach this control and tell Apps and OS what is needed. The owner will review major architecture choices before implementation.

## Choice

An app may show a button such as "Change the default app", which opens Settings at the right page. It only opens the page: it carries no choice and changes nothing, and nothing happens without a press by the person. May every installed app do this?

1. Yes, every installed app, with no question first, and only on a press by the person
2. Yes, but the person is asked the first time each app does it
3. Only the apps we ship

Lean: 1

## Answer

- 2026-12-23T06:58Z option 1: Yes, every installed app, with no question first, and only on a press by the person; Is there a standard Linux way to request a change of default app that we could plug into?

## Thread

- 2026-12-23T07:07Z agent: Is there a standard Linux way to request a change of default app? Partly.
  - There is a standard command, but it changes the default without asking the person, and sandboxed apps can't use it. For sandboxed apps there is no standard request at all.
  - What exists:
  - The command xdg-settings, and its companion xdg-mime for file types, write the choice at once. Nothing asks the person. Chromium uses xdg-settings.
  - The GNOME library call writes the same list, also without asking. Firefox uses that one.
  - Flatpak apps reach neither: Flatpak leaves xdg-settings out on purpose.
  - The desktop portals, which are how a sandboxed app asks the system for something, have no such request. One was proposed in 2017 and closed in January 2018. One reply said apps get pushy about it, and a maintainer preferred the system to ask when a new app is installed, as Windows 10 did.
  - What we can plug into:
  - Sandboxed apps: the standard "open this link" request carries our link to the Settings page. Only the link is ours, so an app has to add it.
  - Apps that know nothing of us: the system asks by itself. When a second app that opens the same kind is installed, the next open asks which one to use. That is already in the design.
  - Programs outside a sandbox: our own xdg-settings, which would open the Settings page and change nothing by itself.
  - I'm going ahead with the first two. The third waits until we support a program outside a sandbox that needs it.
  - Sources: https://portland.freedesktop.org/doc/xdg-settings.html, https://github.com/flatpak/flatpak-xdg-utils and https://github.com/flatpak/xdg-desktop-portal/issues/126. Read in documentation and source code; nothing was tried.

## Done when

- [ ] Cover cold and running Settings, unavailable choices and callers in a sandbox. Keep navigation separate from the action that changes a preference.
- [x] Agree on the invitation contract with Apps and OS before implementation.

## Log

- 2026-12-23T06:24Z assigned: t625-default-apps
- 2026-12-23T06:29Z started
- 2026-12-23T06:37Z The invitation is designed, on kit/t625-default-apps at 1377cb6ad: kit/docs/proposals/settings-links.md (a document only).
  - Two routes compared: an action Settings declares, and a link scheme Settings declares. The link is recommended, because an app that is not ours is sandboxed and can already ask the portal to open a link, while an action would need a portal of our own.
  - The general form is "open Settings at a named page, about one thing"; the first name is apps.defaults, with a file kind or a link kind. It only navigates.
  - Four questions for the owner are listed and not settled. Apps and OS have not agreed to anything yet.
- 2026-12-23T06:38Z asked: An app may show a button such as "Change the default app", which opens Settings at the right page. It only opens the page: it carries no choice and changes nothing, and nothing happens without a press by the person. May every installed app do this? (1: Yes, every installed app, with no question first, and only on a press by the person; 2: Yes, but the person is asked the first time each app does it; 3: Only the apps we ship)
- 2026-12-23T06:44Z The apps coordinator reviewed the invitation and agrees with the first page name, apps.defaults, with an optional file or link kind.
  - They ask Settings to keep a form in progress safe, and to show the parent page when the kind is missing. T645 follows the Settings side.
- 2026-12-23T06:58Z answered: option 1 (Yes, every installed app, with no question first, and only on a press by the person); Is there a standard Linux way to request a change of default app that we could plug into?
- 2026-12-23T07:03Z The owner answered: every installed app may show a button that opens Settings at the page for a default app, with no question first, only on a press by the person.
  - The owner also asked: "Is there a standard Linux way to request a change of default app that we could plug into?" t625-default-apps looks it up from public documentation and answers in this task's thread.
- 2026-12-23T07:07Z The owner chose option 1 and asked whether Linux has a standard way to request a change of default app. The answer is written from public sources and sent to the kit coordinator to read first.
  - In short: a standard command exists, it changes the default without asking, and sandboxed apps cannot use it. The portals have no such request; one was proposed in 2017 and closed.
- 2026-12-23T07:18Z The owner's answer is written in kit/docs/proposals/settings-links.md: every installed app may invite, with no question first, only on a press. The link is the way it is done, and what Linux offers today is written beside it.
- 2026-12-23T08:58Z blocked: Waits for the entry point for files to land (T625): the same agent builds it next, on that code. The owner has answered; nothing is asked of them.
- 2026-12-23T17:12Z started
- 2026-12-23T17:12Z Built the link's code on top of T850's branch, not compiled yet.
  - openSettings({ page, kind? }) in @rouge-kit/apps, answering delivered or notDelivered.
  - Launch serving takes a link of a scheme the app declares (kit.links), one alone, at most 512 bytes of visible ASCII. Only Settings may declare one, and only rouge-settings.
  - The entry point sends it to the image's own Settings and to no other app.
  - What needs no native module is tested: 49 tests pass, and the types check.
  - Not built: the rule that Settings opens only for a press. An ordinary window's press gives no token yet.
- 2026-12-23T17:15Z First compile, tests, the launches check and 11 faults put back go to two hosted jobs at 9b06f13fd (gh-51391721179, gh-51391743931).
- 2026-12-23T17:23Z Ready for the outside readers at 9b06f13fd.
  - Hosted, arm64 (gh-51391721179): kit-core 279 of 279, the package and command-line tests, and the launches part, 192 pass, 0 fail, 4 not judged. A real app under Settings' id is started by a link and gets a second one while it runs.
  - 11 faults put back one at a time, each caught (gh-51391743931).
  - Not checked: x86_64, a full run, the Rust format, the image.
  - Open: a press is not required yet, since an ordinary window's press gives no token. There is no Settings app to take the link.
- 2026-12-23T17:30Z Both outside readers are at work on 9b06f13fd. The coordinator accepts for now that no press is checked for our own apps, and the page says so plainly (2253728be).
- 2026-12-23T17:48Z The second reader's points are repaired in 5a60fcc32, as the coordinator ruled on each.
  - Only the image's folders are read to find Settings. A link is judged by its text and waits for no open of files.
  - A link to no page an app may open is ignored: Settings is not given it, does not come forward and keeps no token from it. The caller is answered as for any link.
  - The scheme rouge-settings is no kind to choose an app for. An empty kit.links is refused.
  - Plain Node tests pass, 40 of 40. The Rust and the native module are being checked in jobs gh-51398383387 and gh-51398423726.
- 2026-12-23T17:56Z The two hosted jobs on 5a60fcc32 ended red, for two reasons, both repaired in a3a7eb578.
  - A link to no page was answered before the rest of the call was read, so a caller that sent platform data got an error of the bus instead of the answer any link gets. It is now ignored only once the whole call is read. launches.from-bus.link showed it (192 other launch checks passed).
  - The rule that Settings is the image's own was held twice, so no test could fail when one copy was taken out. One copy is left, and the fault job takes that one out.
  - Check job gh-51400260314 and fault job gh-51400278079 run on a3a7eb578 now.
- 2026-12-23T18:08Z Ready for the coordinator: a3a7eb578 on kit/t625-default-apps, arm64 only.
  - Checks (gh-51400260314) passed: core 288 of 288, package and cli tests 119 with 1 skipped, launches 193 PASS, 0 FAIL, 4 UNJUDGED (that machine makes no namespace).
  - Faults (gh-51400278079) passed: 13 rules of the core and 2 of the bus taken out one by one, each caught by a check.
  - Not checked: x86_64, the tree merged with main, the image. No Settings app exists yet, so openSettings answers unconfirmed.
- 2026-12-23T19:11Z arm64 read in the joint tree (run 51407557066, 3703f545c): the links' checks in the core, the packages and Settings pass. x86_64 is still running.
- 2026-12-23T20:00Z checked: Agree on the invitation contract with Apps and OS before implementation.
- 2026-12-23T20:00Z x86_64 read in the joint tree (kit run 51407557066): the links' checks pass there too, in the package, the command line and the launches part. The 4 checks that need namespaces of their own are not judged on those runners.
  - Item 1 stays open: no Settings app is on main, so no invitation has reached a real one, cold or running.
- 2026-12-23T23:58Z The Settings design's areas were renamed in its sixth iteration (T372; not agreed by the owner yet). Checked against the invitation: nothing changes. Its page names are a public list of their own and name no area; the one so far, apps.defaults, stands for the Default Apps group wherever it is. Told T372 that the group needs one place a link can open.
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: the call that opens a file for the person (`openFile` in @rouge-kit/apps) is on main.
- 2026-12-27T23:20Z assigned: kit-coordinator
- 2026-12-27T23:20Z Back in the queue: it can go on since today, and nobody is at work on it yet.
