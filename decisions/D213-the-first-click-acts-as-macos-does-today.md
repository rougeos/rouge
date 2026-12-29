---
id: D213
title: The first click on an inactive window acts, as macOS does today, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward
status: decided
date: 2026-12-21
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - desktop/compositor/docs/proposals/first-click.md
  - specs/kit-plan.md
  - specs/13-app-framework.md
---

# D213: The first click on an inactive window acts, as macOS does today

In our apps, a click on a window that is not the active one brings the window forward and also
acts, except in four places, where it only brings the window forward: placing the caret in text,
web content, terminals, and a button marked destructive. Close and minimize act without bringing
the window forward. Scrolling works under the pointer. With Command held, a click acts and the
window stays behind. A drag out of a background window leaves that window where it is, also at the
drop.

**Status:** decided on 2026-12-21 by the owner, on the desktop coordinator's proposal. The main
rule is the owner's choice. The side rules are the coordinator's proposal, put with the question,
which the owner did not change. Nothing of it is built: today every click acts, and the window
comes forward at the press.

**A later exception in the order, not in the rule** (2026-12-29, the desktop coordinator, T1683). The
rule for other makers' apps is that the app has the click first and the window comes forward as the
hand lets go. For an app that draws with GTK 3, and only while something copied in another app waits
for it, the window comes forward first and the app hears of the release 30 ms later. Else a Paste
button in a window behind pastes nothing, or old text: LibreOffice Writer did in 27 of 27 clicks. The
detail is in `desktop/compositor/README.md`.

## The problem

When a person clicks in a window that is not the active one, the system must choose. Either the
click only brings the window forward, or it also acts on what is under the pointer.

- **When it acts,** a stray click can do harm: it can delete, send, lose a selection, move a caret
  or follow a link, in a window the person was not looking at closely.
- **When it waits,** every harmless click costs two: a background toolbar button, a media control,
  a row in a list.

The owner asked on 2026-12-21 (task T275):

> One thing to explore: whether windows that are unfocused accept the first click right away, or
> is the first click only to focus, and doesn't actually perform an action.
>
> I have a feeling macOS is a little all over the place for this.

The research is in `desktop/compositor/docs/proposals/first-click.md`.

- **Windows, GNOME, KDE (by default), sway, Xfce and ChromeOS** pass every first click to the app.
- **Classic Mac OS** acted on none.
- **macOS** leaves it to each control.
- **Our compositor today** passes every first click, and brings the window forward at the press.

The research first recommended a stricter rule (option C below). It also said plainly that today's
macOS had not been tried. The owner asked for that before choosing: "Can you do some macOS research
in the vm before I make a call?"

## Context: what macOS 27 does today

The trial was run on 2026-12-21, on macOS 27.0.1 in the macOS test VM. Each case was tried three
times, with real presses. The table is in section 10 of the proposal. These findings are the
context of the choice, not reasons the owner gave.

- **Almost everything acts** on the first click, and the window comes forward. In Apple's own apps
  this covers toolbars, tabs, sidebars, list rows and icons, checkboxes, push buttons, and a
  sheet's Cancel and Done (Finder, Safari's toolbar, Notes, Reminders, System Settings).
- **Four things only bring the window forward:**
  - placing the caret in text (TextEdit, Notes);
  - anything in a web page (Safari);
  - mouse input to a terminal program (Terminal);
  - a destructive button: in TextEdit's save sheet, Delete waits while Cancel beside it acts.
- **Close and minimize** act, and the window stays behind. Zoom and full screen bring it forward.
- **Scrolling** works under the pointer and raises nothing.
- **With Command held,** a click acts and the window stays behind.
- **A drag out of a background window** leaves it behind while the drag lasts. It brings the window
  forward at the drop, unless Command is held.
- **One odd case:** a first click on selected text in TextEdit or Notes collapses the selection.

Apps of other toolkits (GTK, Qt, Electron, X11 apps) cannot be told to wait. On our desktop every
click acts there, whatever is chosen.

## The options, as put

Owner's inbox, task T275, 2026-12-21:

1. **As macOS does today (recommended):** everything acts, except placing the caret in text, web
   content, terminals and destructive buttons, which only bring the window forward.
2. **Every click acts, in every app** (Windows, GNOME, and what we have today).
3. **Only the window's buttons and toolbar act;** a click in the content only brings the window
   forward. This was the research's first recommendation, option C.
4. **The first click never acts;** it only brings the window forward (classic Mac OS).

The side rules came with the question, as the coordinator's proposal:

- the window under the pointer scrolls without being raised;
- close and minimize act without bringing the window forward;
- Command-drag moves a window without raising it, and with Command held a click acts and the
  window stays behind;
- a drag of a file or of text out of a background window leaves that window where it is. Otherwise
  a background window comes forward when the button is released.

The macOS trial showed one difference in the side rules. macOS brings the source window forward at
the drop. The coordinator proposed keeping ours stricter, leaving it behind.

## The decision, in the owner's words

Owner, 2026-12-21, answering task T275:

> option 1: As macOS does today (recommended): everything acts, except placing the caret in text,
> web content, terminals and destructive buttons, which only bring the window forward; Ok for this.
> But I guess then that means some of it will be in framework (text and destructive button) and
> some will be up to the apps (terminal/browser).

## What is decided

- **In our apps, the first click acts.** This covers toolbars, tabs, sidebars, list rows and icons
  (a new selection included), checkboxes, push buttons, and a sheet's or dialog's buttons. The
  window comes forward.
- **Four exceptions only bring the window forward:**
  - **Text:** the caret does not move.
  - **Web content:** the page gets nothing.
  - **A terminal:** the program gets no mouse report.
  - **A button marked destructive.**
- **Where each exception lives:** the text and the destructive button are the framework's. The web
  page and the terminal are the apps' (the owner's split). The coordinator's plan puts the web
  page's rule in the framework's web view component, so that every app that embeds a page gets it
  in one place.
- **The side rules, as proposed and not changed by the owner:**
  - Close and minimize act without raising or activating the window; zoom brings it forward.
  - The window under the pointer scrolls, and is neither raised nor activated.
  - With Command held, a click acts and the window stays behind. Command-drag by the title bar
    moves a window without raising it.
  - A drag out of a background window leaves it behind during the drag and at the drop. This is
    stricter than macOS, which brings it forward at the drop.
  - A click that does not become a drag brings the window forward at the release.
- **Apps of other toolkits:** every click acts. Nothing is built for them.

## What is not decided

- **Whether a control that waits is drawn as disabled in an inactive window.** The 2002 guidelines
  say it should. The trial did not compare it.
- **Hover and tooltips in an inactive window.** The proposal's recommendation (section 7, item 5)
  was not part of the question.
- **A setting** for people who want every click to act, or none (option E of the proposal).
- **How a Command-click behind a window reaches our apps** with Command's own meaning (extending a
  selection). On Wayland an app gets the modifier keys only with the keyboard, which a window
  behind does not have. This is the build plan's later stage.
- **The selection-collapse case.** The owner's words cover placing the caret, not a click on a
  selection. The build plan proposes that the activating click leaves an existing selection as it
  is (see "Costs"). That proposal is the coordinator's to confirm.

## Why

The owner gave no reason beyond choosing after asking for the trial. The owner's only further
remark is about where each part is built ("some of it will be in framework ... and some will be up
to the apps").

The findings above are the context in which the choice was made. They are not reasons the owner
stated.

## Costs and consequences accepted

- **Other toolkits' apps cannot be told to wait.** In a GTK, Qt, Electron or X11 app every click
  acts, a click in text and on a Delete button included. Two behaviors share one desktop: ours and
  theirs.
- **The selection-collapse case in text.** On macOS a first click on selected text collapses the
  selection. The plan keeps the selection instead, stricter than macOS. The other choice, copying
  macOS, would lose a selection to the one click that the rule is meant to make harmless.
- **Our apps differ from Windows and GNOME habits.** A click in a background window's text, web
  page or terminal does nothing there but bring the window forward.
- **A control must be marked to be protected.** A destructive button that is not marked acts on the
  first click. The rule relies on each app marking its destructive buttons, and on custom controls
  following the framework's flag.
- **The compositor changes when a window comes forward,** from the press to the release, and not
  at all for a drag. The press is delivered before the window is activated, so that our apps can
  tell the activating press apart. Other apps see the same order.
- **The rule needs the framework to know which press activated its window.** Today it does not, on
  Linux or on macOS. The build plan is in section 11 of the proposal.

## Supersedes

Nothing. It replaces the compositor's behavior of today (every click acts, and the window is raised
at the press), which was never a decision. It applies the classic macOS guidelines' direction
([D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md)) as macOS applies it today,
rather than as the 2002 guidelines wrote it.

## Links

- `desktop/compositor/docs/proposals/first-click.md`: the research (sections 1 to 9), the macOS
  trial (section 10), and the build plan (section 11).
- [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md): the classic macOS guidelines
  are the reference for behavior.
- [specs/kit-plan.md](../specs/kit-plan.md), brick 3; [specs/13-app-framework.md](../specs/13-app-framework.md).
- Task T275.
