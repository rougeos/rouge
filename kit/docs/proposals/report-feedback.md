# Reporting feedback from the desktop (T1902)

**Status: a proposal. Nothing is built in the desktop or the compositor.** A preview is in the canvas,
"Desktop: report feedback (to try)" (`apps/prototypes/feedback/`).

The owner, 2026-12-27: "Needed as part of the DE: and easy way to report feedback potentially with attached screenshot."

It is something a person writes and sends. Reports that the computer makes by itself are another matter
([D138](../../../decisions/D138-telemetry-and-error-reporting.md)).

## In the preview

- **Ways in:** Control-Command-/ (Control, the Windows key and / on a PC), "Feedback" in the launcher, a button
  in the notice of an app that quit, and the system menu at the top start. The menu is where one finds it without
  knowing it is there. Nothing is added that is always in sight.
- **A window of its own** (the owner, 2026-12-31: "Let's go with the dialog variant (but not modal, as its own
  window)"): the standard title bar and window buttons, moved by the title bar, with the desktop and the other windows
  usable behind it. Escape, Cancel and the close button close it and keep the text. Asking for it again while it is
  open brings it to the front. A panel over the desktop was shown beside it and is dropped.
- **No choice between a problem and an idea.** The text says which it is.
- **The picture** takes the window's whole width.
- **What goes with it** is listed with each value as it is sent: the system's version, the computer's kind, the app in
  front. Nothing is switched off there (the owner, 2026-12-31: "Don't allow checking/unchecking the details, just show
  what will be sent"). No log, no list of open apps. An address for an answer is there if wanted, and empty otherwise.
- **What one has sent:** no list. A kept report is sent by itself. A list can come with answers, if answers come.

**Not in the preview:** covering a part with the keyboard. With the keyboard alone one can show only the front window
or leave the picture out. A box moved with the arrows would close the gap; it needs building before release.

## Where a report goes

The repository is public and a screenshot is private.

| Way | What it gives | What it costs |
| --- | --- | --- |
| **A file in a folder** | Nothing to run, nothing leaves the computer by itself. Testers hand the folder on. | Somebody has to carry it. Nobody can answer from within the system. The window must say "Saved", not "Sent". |
| **A public issue, sent by the person** | The list we already work from. Nothing to run. | It needs an account and a browser. It is public and in the person's name. The picture does not go unless the person adds it by hand. |
| **A small service of ours with a private list** | One press, a picture included, an answer possible, works for anyone. | A server to run and keep safe, a promise about what is kept and for how long, deletion on request, and protection against junk. |

**Proposed: the folder this month, the service before the first release.** While only the owner and a few testers have
the system, a folder under the person's own files (`user/Feedback/`, a text file and a picture for each report) costs a
day and teaches us what people write. The public issue is not proposed: it asks a person to publish what they meant to
tell us.

Files in the person's folder can be read and changed by any app allowed into that folder. So the service's outbox, for
a report waiting for the network, is kept in the desktop's own folder, which no app reaches.

## How the picture is taken

**Today** the compositor gives a picture of the screen only through its development and test socket, which is not a
way for the product to read the screen.

**What it must have:** one call, on the private channel it already has with the desktop's own pieces
([shell surfaces](../shell-surfaces.md)), open to one piece, named in a file only the system can write.

- **Once for each press.** The person's key or press is seen by the compositor, and one picture follows from it, as
  for the order to lock.
- **Before the window.** The key is the compositor's, like the launcher's: it takes the picture, then shows the window.
  From the key, the picture is what was on the screen, an open menu included. From the launcher or the system menu,
  the compositor leaves those out.
- **Left out:** the window itself and notification banners, which hold other people's words. A window that asked to stay
  out of pictures is drawn as a flat shape ([T1139](hidden-from-captures.md)).
- **While the screen is locked:** refused.
- **Several screens:** the one with the keyboard. The others are added only if the person asks.
- **What comes back:** the pixels, and where each window is, for "Window" in the report.

**The screenshot tool (T065) uses the same call:** a screen, an area or one window. It also needs one window with its
shadow on a transparent ground ([D161](../../../decisions/D161-screenshot-and-screen-capture.md)), which the report
does not.

## What must not happen

| Another app | The guard |
| --- | --- |
| takes the picture | The call is not offered to apps: one piece of the desktop, once for each press. |
| reads the text or the kept report | The window is the desktop's own. The outbox is in the desktop's folder. |
| opens the window with words of its own in it | Nothing takes words from outside: no command, no link, no argument. It opens empty, or with the person's own draft. |
| sends in the person's name | Only a press in the window sends. No app can make a key press or a click. No command for agents sends a report. |

An app's own notice cannot carry the system's "Report" button. An app can draw something that looks like the window; it
gets no picture that way. A service is open to anyone on the network, so it limits how much one sender can send and
never treats an address as proof of who wrote.

Both outside readers read the capture call and the sending before they merge.

## Steps, each useful alone

1. **Words only, saved to a file.** The window, the key, the launcher and the menu. The base gives the system's version
   and the computer's kind; the app in front gives its name and version.
2. **The capture call**, with its checks: refused under the lock, once a press, nothing of the window in it. The apps'
   screenshot tool can start from here.
3. **The picture in the window:** shown, covered, cropped, front window, left out. A covered part is painted into the file
   before it is kept, never stored beside it.
4. **The button in the notice** of an app that quit.
5. **The service:** the outbox, sending when the network is back, the address and answers.

## For the owner

1. **Where does a report go?** My pick: a folder now, our own service before the first release.
2. **Is the picture included unless removed?** My pick: yes. It is in front of the person before anything is sent.
3. **The key.** My pick: Control-Command-/, next to the lock's Control-Command-Q.
