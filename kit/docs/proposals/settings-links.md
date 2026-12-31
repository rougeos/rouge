# An app invites the person to a page of Settings

**State: partly built** (T646, D234). Built: the link, its helper and what Settings needs to take it
("What is built" below). Not yet: the way for sandboxed apps, and the Settings app itself.

The owner, 2026-12-23 (T572): "We will need to make sure that
settings can be deeplinked by apps that want to invite the user to change a default app." Example: a
PDF reader has a button that opens the PDF choice in Settings.

**Decided by the owner, 2026-12-23** (T646): every installed app may do this, with no question first,
and only on a press by the person. The link (route B below) goes ahead as the way it is done
([D234](../../../decisions/D234-an-app-invites-to-a-page-of-settings.md)).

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
- **A link carries no secret**: no password, no token, nothing private of the person's. Other programs of the
  session can read what goes over the bus.
- **Settings not running:** the bus holds the call, and the window opens on that page.
- **Settings running:** its one window goes to the page. If a dialog or an unfinished form is open,
  the window comes forward and the page stays.
- **A page or kind that does not exist here:** the nearest page above it (Default Apps, else the
  first page), with one line saying that the setting is not available on this computer.
- **A link to no page of the list** is ignored: Settings does not come forward, and its press's token is not
  kept.
- **What the caller learns:** delivered, or that nobody confirmed it. Never whether the page exists, which app is
  the default, or what the person did.
- **The scheme is reserved.** The entry point and our chooser take only the image's Settings for it,
  whatever else declares it, and the image's defaults list names it.
- **Repeated invitations.** The bound is the activation token (T511): one press of the person gives
  one token, used once, and without it Settings neither opens nor comes forward. Launch serving's
  10 calls a second is no such bound, and all sandboxed callers share it, since they arrive as the
  portal. So apps that are not ours get this only once T511 is in.

## What is built

- **The helper:** `openSettings({ page, kind? })` of `@rouge-kit/apps`
  ([README](../../packages/apps/README.md), "A page of Settings"), answering `delivered`, or `unconfirmed` when
  nobody confirmed it: Settings may still have the link, its answer lost. It writes the link and hands it to the
  entry point.
- **The entry point** (`kit_core::apps::open_settings`) sends it to `com.rougeos.Settings`, and only when the
  image's own entry for it declares `x-scheme-handler/rouge-settings` and is reached on the bus. It reads no
  default and no other app's entry.
  Only the image's folders are read for it, so nothing in a person's folder can keep Settings from being found.
- **Launch serving** takes a link of a scheme the app declares (`kit.links`): one alone, at most 512 bytes of
  visible ASCII, else `com.rougeos.Launch.BadLink`. The app gets the launch `{ kind: "link", uri }`. Only
  Settings may declare links, and only this scheme.
  - A link is judged by its text, at once, also while the app waits for the files of another open.
  - A link to no page of the list is answered like any other, so that nobody learns which pages there are. Settings
    is not given it, and the log has a line.
- **For Settings:** `readSettingsLink(uri)` gives the page and the kind, or `undefined`.
- **The scheme is not a kind to choose an app for.** `openSettings` refuses `x-scheme-handler/rouge-settings` as a
  `kind`, and `readSettingsLink` leaves it out.

**How far three of the rules reach:**

- **"To the image's Settings and to no other app"** is about our own way there, the helper and the entry point. A
  link opened in another way, by a browser or by another program, goes where the person's own list of default
  apps sends it, and that can be another app.
  - The scheme stays in Settings' desktop entry all the same, since every installed app is to be able to ask.
  - Such a link reaches Settings by the bus, and since T1315 by its entry's Exec line too, which ends with `--uris %U`
    and is judged by the same rules.
- **"Delivered, or nobody confirmed it"** is about `openSettings`, the public function. The native module under it
  gives the package a finer answer. It runs in the app's own process, which could find out as much by itself.
- **"Only Settings may declare links"** is about what our own tools accept, as they build an app and start it.
  An app built otherwise can still claim the scheme in its desktop entry. Our way there ignores it.

**Not held yet: the press.** D234 allows this only on a press by the person. Nothing checks that today, for any
app: our own, or another program outside a sandbox.

- **Why:** the check needs the press's token, and a press in an ordinary window gives none yet. Asking for one
  would refuse every app.
- **What happens meanwhile** (the kit coordinator, 2026-12-23): our own apps have it as it is. A link without a
  token opens Settings, or has its window ask for attention. The bound is launch serving's 10 calls a second
  from one caller.
- **Sandboxed apps do not have this** until the token is asked for.

## What it asks of others

- **Kit:** the press's token from an ordinary window, then the rule that needs it.
- **Apps (T645):** a Settings app that declares the link, the page names, the rows, and the line for an
  unavailable setting. Until the page names are agreed, `apps.defaults`, `battery` and `sound` (the
  menu bar's "Sound Settings…" and "Battery Settings…", T2222, T2223) are the only ones.
  - Default Apps neither shows nor changes the scheme `rouge-settings`: its links are Settings' own.
- **Base system:** the defaults line for the scheme; `OpenURI` in what a sandboxed app may call.

## Is there a standard request to plug into?

The owner's question (T646), answered from public sources; nothing was tried. There is none that asks
the person. `xdg-settings set` and `xdg-mime default` write the choice at once, as GIO's
`g_app_info_set_as_default_for_type` does. Flatpak
[leaves both commands out](https://github.com/flatpak/flatpak-xdg-utils), and a portal for it was
[proposed and closed](https://github.com/flatpak/xdg-desktop-portal/issues/126). So:

- **Sandboxed apps** send our link through the portal's standard `OpenURI`.
- **Apps that know nothing of us** need nothing: when a second app opens the same kind, the next open
  asks ([default-apps.md](default-apps.md)).
- **Programs outside a sandbox** could get an `xdg-settings` of our own that opens the page and
  changes nothing. It waits for a program that needs it.

## Still open

- **May an app ask whether it is the default,** to hide its button? The owner has not been asked;
  until then it may not.
