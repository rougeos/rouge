# An app invites the person to a page of Settings

A proposal (T646): design only, nothing built. The owner, 2026-12-23 (T572): "We will need to make
sure that settings can be deeplinked by apps that want to invite the user to change a default app."
Example: a PDF reader has a button that opens the PDF choice in Settings.

**The contract.** An invitation is one request: open Settings at a named page, and for some pages
about one thing. It only navigates. It carries no value, names no app to choose, and changes nothing.
The change is the person's press inside Settings, written as [default-apps.md](default-apps.md) says.

## Two routes

| | A. An action Settings declares | B. A link scheme Settings declares |
| --- | --- | --- |
| What is sent | `ActivateAction("show", page)` on the bus | `rouge-settings:apps.defaults?kind=application/pdf` |
| Our own apps | works with today's launch serving | needs launch serving to take a declared scheme; it refuses all but `file:` today |
| A sandboxed app | refused, as every sandboxed caller is; it needs a portal of ours, a new name any sandbox can call | the portal's `OpenURI`, which any toolkit already calls for a link, with the backend of T625 |
| Who else can send it | programs outside a sandbox | also a web page or a message, as a link the person presses |
| Imitation | none: the call names Settings | another app could declare the scheme, so it is reserved (below) |

**Recommended: B**, as the only public form. Apps that are not ours are sandboxed, and for them A
means a second portal. Our apps call a helper of the framework that writes the link and sends it
through the entry point. A link from a web page is no worse, since it can only navigate.

## The rules

- **Page names are a short public list**, agreed with the apps side, apart from Settings' own ids and
  never naming a room of its layout. The first is `apps.defaults`, with an optional `kind`: a file
  kind, `x-scheme-handler/https` for the browser, `x-scheme-handler/mailto` for mail. Settings finds
  the row, among the common choices or in the list. Notifications and permissions can follow.
- **The link is untrusted text**: at most 512 bytes, a page of the list, a well-formed kind. Settings
  never shows its text, and does not say who asked, since it cannot know.
- **Settings not running:** the bus holds the call, and the window opens on that page.
- **Settings running:** its one window goes to the page. If a dialog or an unfinished form is open,
  the window comes forward and the page stays.
- **A page or kind that does not exist here:** the nearest page above it (Default Apps, else the
  first page), with one line saying that the setting is not available on this computer.
- **What the caller learns:** delivered, or not started. Never whether the page exists, which app is
  the default, or what the person did.
- **The scheme is reserved.** The entry point and our chooser take only the image's Settings for it,
  whatever else declares it, and the image's defaults list names it.
- **Repeated invitations.** The bound is the activation token (T511): one press of the person gives
  one token, used once, and without it Settings neither opens nor comes forward. Launch serving's
  10 calls a second is no such bound, and all sandboxed callers share it, since they arrive as the
  portal. So apps that are not ours get this only once T511 is in.

## What it asks of others

- **Kit:** a declared scheme in launch serving and in the desktop entry, a `link` launch, the helper.
- **Apps (T645):** the page names, the rows, and the line for an unavailable setting.
- **Base system:** the defaults line for the scheme; `OpenURI` in what a sandboxed app may call.

## Questions for the owner

1. **The route:** a link (lean), or an action with a portal of our own for sandboxed apps?
2. **May every installed app invite, without asking the person first?** Lean: yes, on a press only.
3. **An invitation with no press behind it:** nothing happens (lean), or Settings asks for attention?
4. **May an app ask whether it is the default,** to hide its button? Lean: not now.
