# A window that stays out of captures (T1139)

**Status: a proposal. Nothing of it is built, and the owner has not chosen.** The compositor lets nothing capture the
screen today **(R)**, so the word can be there before the first capture is.

The owner, 2026-12-24: "For private windows: is there a mechanism on linux to exclude some surfaces from screenshots
like it exists on mac?" **Linux has no agreed one,** so no browser can tell us today that a window is private.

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

**Proposed: a flat shape** with the window's outline and a sign that it is hidden on purpose, with no name or title. Its
look is for a design round.

- Left out, the window uncovers what lies behind it, which may be private too. niri warns of this **(S)**.
- Plain black looks like a fault.
- The cost: whoever watches sees that something is hidden, and how large it is.

| Capture | A marked window |
| --- | --- |
| A recording, a shared screen, a remote session | the shape, in the window's small previews too |
| Sharing that one window | it is listed and cannot be picked, and the list says why |
| A screenshot by another app or an agent; the person's own of the screen or an area (T065) | the shape |
| **The person's own screenshot of that one window, picked in our tool** | **the window as it is** |
| The picture kept for a restart (T426) | none: the frame alone, and an older picture is deleted |

- **Why the picked window is shown:** the mark is there against accidents and against others. Whoever points at one
  window means it, and no app should decide what a person keeps of their own screen. niri's own tool shows it too **(S)**.
- A password field is covered in every one of them, the kept picture included.
- It is no lock: a phone can photograph the screen.

## The public proposal

`ext-surface-capture-control` has been open since October 2025 and is not merged. With it, an app names a part of its
surface to leave out, from its next frame on, and is told when it is captured **(S)**.

- **The first half fits:** the whole surface is our mark, a part of it is our password field. It does not say what is
  shown instead, and it lets the compositor decline, so the shape and the person's last word stay ours to choose.
- **It speaks of one surface.** That menus and dialogs go with their window stays our own rule.
- **The second half is a question for then:** an app that knows it is watched can behave differently. It is told only
  when it is captured by itself, not as part of the screen.
- **Until it is agreed,** ours is a request in our own window protocol.
- **Apps would use it (A).** KeePassXC has the switch for its Windows and macOS versions already **(R)**.

## For the owner: the kept picture of an app that cannot say it

After a restart, each window's last picture stands in its place until the app is back (D242). Is one kept for an app of
another maker, which cannot tell us that a window is private?

What we saw **(M)**: with a page open, Chromium's private window looks to the desktop exactly like an ordinary one.
Firefox says it only in its title, late, and in the person's language. Neither brings a private window back.

1. **A picture for every app.** The desktop looks as it did. But a private window or an open password manager can leave a
   picture on the disk, and it is seen again after the restart, for a window that never returns.
2. **The gray frame alone for every app that cannot say it.** Nothing private is kept. But that is every app we did not
   make, so most of the desktop comes back as gray frames.
3. **A picture, but the frame alone for browsers and password managers.** Most windows look as they did, and a private
   browser window leaves nothing. The browser, often the largest window, is a gray frame until it is back.

**Recommended: 3.** Apps say in their own files what kind they are. All ten browsers we looked at say "web browser". Of
seven password managers five say "security" **(R)**; Bitwarden and Secrets do not, so a short list of names goes with it.
Other private things, such as a chat whose messages vanish, are for the person's own mark.

## The order of work

1. The mark in the compositor, with our request, the prop and the password field. T426's pictures wait for it.
2. "Hide in Captures" in the menus, with the dock.
3. The shape, with whatever captures first: T065, or sharing.
4. The public protocol, once it is agreed.
