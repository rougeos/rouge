# A window that stays out of captures (T1139)

**Status: which windows have a kept picture is decided (2026-12-27), and built with the pictures themselves (T426); how an
app says no is a proposal, and nothing of the mark is built.** The compositor lets nothing capture the screen today **(R)**, so the word can be there before the first
capture is.

The owner, 2026-12-24: "For private windows: is there a mechanism on linux to exclude some surfaces from screenshots
like it exists on mac?" **Linux has no agreed one,** so no browser can tell us today that a window is private.

The owner, 2026-12-27: "Ok for all but browsers and password managers, and let's only store the pictures on actual
shutdown, and clear them on start. […] Let's work on a way for apps to say NO for a given window. Are there proposals at
the wayland level? Can we introduce our own protocol with the goal of upstreaming it later?"

**(M)** measured by us; **(R)** read in our code, in a package's files or in its listing; **(S)** read in the maker's own
text; **(W)** reported on the web, not checked; **(A)** assumed.

## One mark, kept by the compositor

| Who sets it | How | Until |
| --- | --- | --- |
| An app of ours | `<Window isHiddenFromCaptures>`, from its first frame | the app says otherwise |
| A password field of ours | by itself, for the field alone | the field is gone |
| The person, on any window | "Hide in Captures" in the window's menu and the dock's | the window closes, or always for that app |
| Another maker's app | the public protocol, once agreed | the app says otherwise |

- **The field, not its whole window.** A window that goes blank in a shared screen as a sign-in form appears helps
  nobody, and the rest of the form is no secret.
- **The person has the last word, both ways:** they can also show a window that its app hides.
- **Menus and dialogs go with their window,** and the mark changes in the same frame as the content. Guessing from the
  title would be late: Firefox's first picture comes before the title that says "Private" **(M)**.

## What a capture shows in its place

Windows lets the app pick: the window is left out, or shown empty **(S)**. KDE leaves it out **(W)**. niri draws a black
rectangle, and its next release can also leave the window out **(S)**. Hyprland draws a black one **(W)**. The Mac's
switch, which the owner knows, is reported not to work with newer capture programs **(W)**.

**Proposed: a flat shape** with the window's outline and a sign that it is hidden on purpose, with no name or title. It
has one look with the gray frame that stands for a window after a restart, and that comes from the same design round.

- Left out, the window uncovers what lies behind it, which may be private too. niri warns of this **(S)**.
- Plain black looks like a fault.
- The cost: whoever watches sees that something is hidden, and how large it is.

| Capture | A marked window |
| --- | --- |
| A recording, a shared screen, a remote session | the shape, in the window's small previews too |
| Sharing that one window | it is listed and cannot be picked, and the list says why |
| A screenshot by another app or an agent; the person's own of the screen or an area (T065) | the shape |
| **The person's own screenshot of that one window, picked in our tool** | **the window as it is** |
| The picture kept for a restart (T426) | none: the frame alone |

- **Why the picked window is shown:** the mark is there against accidents and against others. Whoever points at one
  window means it, and no app should decide what a person keeps of their own screen. niri's own tool shows it too **(S)**.
- A password field is covered in every one of them, the kept picture included.
- It is no lock: a phone can photograph the screen.

## Which apps have no kept picture

After a restart, each window's last picture stands in its place until the app is back (D242). Browsers and password
managers have the gray frame alone. When the pictures are taken and deleted is in
[restoring-apps.md](restoring-apps.md), "The picture of each window".

**How the desktop knows them:** by what the app's own launcher file says, and by a short list of ours for those that do
not say it.

| It has the frame alone when | Of the 3,430 apps in Flathub's list of 2026-12-27 **(M)** |
| --- | --- |
| it says "web browser", or offers to open web links | 41 |
| it says "security" | 52, with KeePassXC, 1Password, Proton Pass and Enpass among them |
| it is on our list | 18 more that keep passwords or sign-in codes, by their descriptions |

**Our list** is `kit/system/helper/src/unpictured.txt`, with the way it was counted; a test holds the two together:

- **Passwords:** Bitwarden (`com.bitwarden.desktop`), GNOME's Secrets (`org.gnome.World.Secrets`), KeepSecret
  (`org.kde.keepsecret`), Key Rack (`app.drey.KeyRack`), Keyguard (`com.artemchep.keyguard`), Passky
  (`com.rabbit_company.passky`), Passy (`io.github.glitterware.Passy`), Password Secure
  (`io.github.mihnea_radulescu.passwordsecure`), Polypass (`io.github.polypixeldev.Polypass`), Identities
  (`one.k8ie.Identities`), ChiPass (`org.chipass.ChiPass`), BitRitter (`dev.bitritter.BitRitter`), Projectpad
  (`com.github.emmanueltouzery.projectpad`).
- **Sign-in codes:** Ente Auth (`io.ente.auth`), Yubico Authenticator (`com.yubico.yubioath`), Keysmith
  (`org.kde.keysmith`), CloudOTP (`com.cloudchewie.cloudotp`), Clockode (`dev.mariinkys.Clockode`).
- **Not on it:** apps that only make passwords, and those that hold digital money. Neither is a password manager.

**What follows from it:**

- **Too many rather than too few:** some download managers and VPN programs have the frame too. It costs them a picture.
- **An app that nobody has named, and that says nothing, is pictured.** The person can hide it for good with "Hide in
  Captures", and we add it to the list.
- **If two launcher files name the same app, one that says it is enough.** A copy in the person's own folder cannot turn a
  browser's pictures on.
- **An app with no launcher file has the frame alone,** and so has one past the 1,000 that the desktop names.
- The framework's helper reads the files and follows them, and the desktop's program tells the compositor of each app, at
  the start and at a change **(R)**. Until it has, the app has no picture. No app is told, and no log line says it.
- A maker who leaves the word out harms their own users only. It gives an app no power.

## How an app says no

**1. For the kept picture, the word exists already, in an agreed public protocol.** With `xdg-session-management` an app
names each window that is to come back. By our rule a window without a name has neither picture nor frame, once its app
has named another. Our own apps say it with `isRestorable={false}`. The names and the rule are built **(R)**; the pictures
are not.

- **Firefox 162 speaks that protocol, but names its private windows too (M),** though it never brings one back. If it left
  them out, that would be its "no". We can only ask for it.
- Our rule needs one addition then: with a private window alone, Firefox would have named none. So the rule has to begin
  when an app asks for its session, which Firefox does before its first window **(M)**.
- Chromium 159 has the protocol's earlier form behind a flag **(R)**. What it would do with a private window is not known.
- A browser that is known to leave its private windows out can come off the list, and has its pictures again.

**2. For recordings, shared screens and screenshots, there is a public proposal,** `ext-surface-capture-control`, open
since October 2025. With it, an app names a part of its surface to leave out, from its next frame on, and is told when
it is captured **(S)**.

- **On 2026-12-27 it is neither among the agreed protocols nor among the experimental ones (S).** Where its discussion
  stands is not known: the project's site turns automated readers away.
- **The first half fits:** the whole surface is our mark, a part of it is our password field. It does not say what is
  shown instead, and it lets the compositor decline, so the shape and the person's last word stay ours to choose.
- **It speaks of one surface.** That menus and dialogs go with their window stays our own rule.
- **The second half is a question for then:** an app that knows it is watched can behave differently. It is told only
  when it is captured by itself, not as part of the screen.
- **Apps would use it (A).** KeePassXC has the switch for its Windows and macOS versions already **(R)**.

**Can we have a protocol of our own, to bring upstream later? Yes.** The project has a door for it **(S)**:

- An experimental protocol goes in after two weeks of review when its author asks, unless a member objects.
- An agreed one of this kind needs the yes of two member projects, one open program that asks and one open desktop that
  answers. We would have both. Chromium, GTK, Qt, KWin and Smithay, which our compositor stands on, are members.

| | What it is | What it costs |
| --- | --- | --- |
| **A. Recommended** | Ours now, for our own framework only, in the shape of the public proposal: a region to leave out, and no word on who is watching. Once it works here, we join the public discussion with it | Two ways in to one mark, for as long as the proposal is open. Our framework comes with the system, so ours can go one release after the public one is there |
| B | Only the public one, and nothing until it is agreed | Our own apps and the password field wait for others |
| C | A shape of our own, given to other makers' apps as well | Two ways in for years: whoever took ours has to be served until they change. A second proposal beside the first splits the discussion |

What ours would say: `rouge_capture_v1`, for a surface, with one request, `set_hidden(region or whole)`, which holds from
the surface's next frame. It gives an app no power, so the compositor turns nobody away. But it is written down as ours
and as passing, and we promise it to no other maker.

**No protocol makes a browser say it.** Until Firefox or Chromium uses one, their private windows are safe in the kept
pictures by the list, and in a recording by the person's own "Hide in Captures" alone.

## With the owner

1. The way for a protocol: A, B or C.
2. Whether we may ask Firefox's makers to leave private windows out of the names, and speak in the public discussion.
   Nothing has been written to either.

## The order of work

1. The mark in the compositor, with our request, the prop and the password field.
2. The kept pictures (T426, step 6), with the list.
3. "Hide in Captures" in the menus, with the dock.
4. The shape, with whatever captures first: T065, or sharing.
5. The public protocol, once it is agreed.
