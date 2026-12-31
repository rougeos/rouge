# Personal setup before the desktop

Design for task T2946. Nothing here is built.

A new account's first session shows Personal setup (theme, wallpaper, accent; T497) before the desktop can be seen or used. Accounts that exist already never see it.

Marks: **(R)** read in this repository, **(M)** measured, **(A)** assumed and to be checked. What has no mark is proposed here or agreed, as said.

## 1. In short

- **Due** is kept on the account: `personal_setup: "due"`. OS builds it (T2945).
- **The compositor reads it at its start** from the account's own row, before it shows anything.
- **While it is due**, a piece of the shell, Apps' program, covers every display with layer surfaces. The compositor draws only those surfaces and takes every shortcut and gesture of the desktop away. The desktop starts underneath and is not drawn.
- **The program draws everything that is seen:** the gold, the fade to the wallpaper, the panel.
- **It ends** when the field is gone from the account.
- **If the program fails**, the person gets the desktop and it stays due.

It is not the lock. The lock opens with the password alone, and its program has no keyboard (R, `src/lock_program.rs`).

## 2. What is kept, and how the session learns it

**Agreed with OS.** The account service writes the field for every account that it makes. The person's own `Change` can only take it away, never set it. Missing means nothing to do. It does **not** survive an older image that writes the account's record: such an image drops the fields it does not know (spec 26 section 3). OS accepts this: the person then gets the desktop.

**Reading.** The row with `own: true` in `/run/rouge/accounts-list/<uid>.json` has it. The compositor runs as the person, who may read that file (R, `os/accounts/src/people.rs`). It reads once at its start, then follows the file, as it follows `wallpaper.json` (R, `shortcut_key::follow`).

| Read | At the start | While it shows |
| --- | --- | --- |
| Row has `"due"` | Personal setup | Stays |
| Row read, no field | Desktop | **Ends it** |
| Failed: no file, bad, no own row | Desktop, one line in the log. Stays due | Stays as it is |

- A failed read at the start shows the desktop: no fault of a service may keep a person from their computer. A `"due"` read later in that session does not cover a desktop that was already shown.
- **OS promises:** the row is written before the session's unit starts. The service writes the list before it answers a request that changed something in it (R, spec 26 section 18.4). That this holds at a first sign-in is (A), and needs a test.
- The service empties the folder as it restarts (R). That is a failed read, so nothing ends.

**What an ordinary sign-in pays:** one read of a small file in memory. 0.03 ms to read and parse 1.3 KB (M, Python on a developer's Mac, not the target). No program starts, and `READY=1` waits for nothing new.

## 3. Which mechanism

| Way | Why or why not |
| --- | --- |
| **A piece with layer surfaces, and a compositor state** | Chosen. Kit's ordinary `ShellSurface`, text fields and accessibility; the compositor decides what else is seen |
| The lock's cover and program | Opening it needs the password, its program has no keyboard, and it draws no desktop to fade into (R) |
| A layer surface alone | The launcher, dock keys, system menu and gestures still work over it |
| A full-screen window | One display. The way out (`take_out`) is made to get past it (R, `src/mode.rs`) |

**The piece** says `personal_setup = yes` in its file, and one alone has it. It is started only while due. Its surfaces are on the top layer, the size of the output, one for each output, with the keyboard on the main one's panel.

**The state** is one predicate. `Comp::input_is_taken()` covers the lock and the administrator's question today (R, `src/administrator.rs`); Personal setup joins it. About 40 other places ask `lock.is_shut()` alone, in `dock.rs`, `feed.rs`, `closing.rs`, `edge.rs` and more (R). Each needs a decision.

## 4. The first frame, and who draws what

**The program draws the gold and the fade.** The compositor draws no wallpaper for it: the lock screen's transition fades one picture of the program's into another, which a compositor wallpaper under it cannot do.

- Behind: lock-look's `GoldBackground`, then the wallpaper, in one `CrossFade` with `duration={600} blurFade={12}`, as the approved `setupScene.tsx` has it (R, `kit/t497-round5`).
- The bar and the panel are outside the `CrossFade` and stay sharp.
- Reduced motion: the renderer drops the blur and keeps a short fade (R, `crossFade.tsx`), as on the lock screen.

**No empty picture.**

- `READY=1` waits for the program's first picture, the plain gold with its bar, up to 5 s. The unit allows 20 s and a sign-in 10 s (R). Past 5 s, the desktop.
- The setup's or the sign-in screen's last picture stays until the session's first frame (R, `os/docs/setup.md`). That frame is the program's gold.
- When due, the session opens without the lock program's "arriving" picture, which is the sign-in screen's and not the setup's. The `open` word or permit is still what opens it (R, `src/between.rs`).
- Both programs use `isSharedClock`, so the flakes are where the computer's clock has them (R, `lockGold.tsx`). The approved setup scene does not set it yet.
- **The color.** The first person comes from the computer's setup, whose gold is fixed (`#f0b100`). A later person comes from the sign-in screen, whose gold has their own color, with time, name and "Signing in…" (R). The program has to start with the same gold, and the time and name go at once. For Apps: whether that cut is acceptable.
- The first computer setup should end on gold and bar with no panel. For Apps.

**`DesktopTransition` and `LeavingScreen`.** `DesktopTransition` draws a desktop of its own behind the screen. The real program cannot draw the desktop; it stays in the canvas entry. For the way out the program uses `LeavingScreen` alone:

1. The program writes the last choice, gets it confirmed, and calls `Change` to clear the field.
2. The compositor reads the row without the field. It draws the desktop **under** the program's surfaces and gives it the input at once.
3. The program, having read the same, lets `LeavingScreen` fade it out over the desktop.
4. The compositor ends the piece after 2 s at the latest.

No new move in the compositor. The wallpaper stays still if both crop the picture alike: cover, cropped at the middle (R, `src/chosen.rs`). The menu bar and dock are seen through the fade; they do not slide in as in the canvas entry. For Apps and the owner to judge.

## 5. While it shows

| What | What it does |
| --- | --- |
| Launcher, app switcher, desktops, dock keys, system menu, touchpad gestures, full screen bar | Nothing |
| Volume, brightness, media keys | Work as ever under the cover; showing the level is the program's, told on its line |
| Screen reader | Its keys work (R). It has to read the program's surfaces (A, test) |
| Typing methods | The list of words is drawn above, or a city field (Privacy) cannot be typed in Chinese or Korean |
| Notifications | No banner is drawn. They wait in the column: the notices piece has to be told, as at a lock (A) |
| A microphone in use (D87) | The shell's recording dot is drawn over it |
| Screenshots, recording | Nothing on this system takes one today beyond the test tool (R). A capture gets what is seen |
| Question for an administrator | Over it, as over the desktop |
| Lock, sleep, idle, dark screen | As ever. The lock is over it. Unlocking comes back to it |
| Another person brought forward | Locks, as ever. Coming back and unlocking finds it |
| **Command-Escape** (D575) | Puts it away for this session. It stays due |
| **Sign Out, Restart, Shut Down** | In the bar's Power menu |

**The way out** (OS's wish). A person must be able to sign out and shut down also under a cover that will not go. The bar's menu serves while the program works; the program asks the services as other programs of the person do. Signing out is `com.rougeos.Leave`: `Prepare(what: "signOut")`, then the call on the same connection. For a program that hangs, Command-Escape is the compositor's own: the desktop, with its menu. D575 is not built (T107), so this piece takes the key itself. The approved bar has no Sign Out: for Apps.

**Settled:** Command-Escape puts setup away until the next sign-in. The compositor takes it itself, so that a program that hangs cannot keep the person from the desktop.

## 6. Displays

- Every output has a surface from its first frame: the panel on the main one, the backdrop alone on the others. Nothing else is drawn on any.
- A display plugged in shows black, never the desktop, until the program's surface is there.
- If the main display goes, the panel moves. One surface an output, told of changes, is Kit's to confirm (A).

## 7. Crash, power cut, restart

- **Choices are saved at once** to the person's settings (`appearance.settings`, `wallpaper.settings`), and the page shows what is saved. After a restart it shows those. Personal setup is one page, so there is no step to remember. A Privacy page before it keeps its own "answered" mark (T2945).
- **The field is cleared last**, after every write was answered `done` (agreed with Apps). After a lost reply the program reads the state again before it tries again.
- **Power cut** anywhere: still due, or done. The field is written with the account.
- **The program ends:** the displays show the backdrop or black, and it is started again as any piece. Three ends within 60 s, or no picture in 5 s at the start: the desktop, stays due.
- **The program draws and does not respond:** not detected. Command-Escape.
- **The compositor crashes:** the new one starts locked (R), and after the password reads "due" again. Three crashes end the session (R, spec 34). So that it cannot do this at every sign-in, a compositor that finds its earlier self died twice while Personal setup showed does not start it (a count in the runtime folder).

## 8. Who may end it

Only the field's removal, by `Change`, or putting it away. A program of the person's outside a sandbox can call `Change` (R, spec 26 section 18.4); a sandboxed app cannot.

**What that costs:** the person is not asked, and keeps the defaults. All of it is in Settings. And a new account has run nothing but the system's programs when Personal setup shows. A missing privacy answer counts as off (T2945).

## 9. What Apps' program gets and does

**Given:** the clean environment of every piece, with `HOME` and the base folders, the bus, `LANG`, `TZ`, `WAYLAND_SOCKET` and `WAYLAND_DISPLAY` (R). One line of its own, `ROUGE_SHELL_SETUP`, which it only reads: the displays, the main one first, and how a level stands after a key for it (T2964).

**Uses:** the accounts list and `Change`; `appearance.settings`; `wallpaper.settings`; network and accessibility as the lock program's bar; sign out and power.

**Wallpapers.** The five approved ones are drawn by prototype code (`WallpaperField`); the image has no such pictures (R). Apps ships each as a picture file with the program. From that one file it draws the backdrop, the tiles and the Light and Dark previews. To choose one it writes the file's path to `wallpaper.settings`; the helper keeps a copy (R). After a restart the source gives the copy's path (R), which the backdrop and previews draw. Which tile that is, Apps has to keep itself.

**Also for Apps:** a new account has the gradient, not one of the five, so the program writes the preselected one at its start, only where none is chosen. "Auto" is `colorScheme: null`; that it follows the day is (A). "Match Wallpaper" for the accent has nothing behind it yet.

**At the end:** all writes `done`, `Change`, read the state, leave. It does not exit by itself: the compositor ends it.

**Privacy first** for later accounts is with the owner (T2945). The mechanism is the same: one more page before this one.

## 10. What OS gives

- The field, its write at account creation and `Change`'s removal, with the row written before the session starts.
- The program and piece file in the image, and Apps' pictures with them.
- `kit-system`, the settings helper, in every image that has this.
- Test accounts that existing checks make will be due. In an image with the program, a check that wants the desktop clears the field first.

## 11. Checks

| Check | Red when |
| --- | --- |
| Due account: first frame and every later one | A pixel of the desktop, menu bar or dock is in one |
| Account without the field | The program is started |
| Each shortcut and gesture of section 5 | Something of the desktop opens or is focused |
| Two outputs, a third plugged in | One lacks cover or shows the desktop |
| Field removed; file removed; file damaged | The first leaves the cover up, or another takes it down |
| Choose, kill the machine, sign in | Not shown again, or a choice is lost |
| Program that exits at once; one that never draws | No desktop within its limit, or the field is gone |
| Command-Escape under a stopped program | No desktop |
| Lock, sleep, switch person while it shows | Anything but the lock, then Personal setup |
| Computer setup to Personal setup, frame by frame | A black, plain or different-gold frame |
| Reduced motion | The fade blurs |
| Ordinary sign-in | A program starts, or `READY=1` is later than the baseline's spread |

Headless steps of the compositor cover rows 2 to 9 with a stand-in; the handover rows need the VM with a screen.

## 12. Pieces, in order

| # | Piece | Whose | Size |
| --- | --- | --- | --- |
| 1 | The field, `Change`, the row, the tests | OS, T2945 | small |
| 2 | Compositor: read and follow, the predicate and its audit, the cover, failures, Command-Escape, with a stand-in | Kit | large |
| 3 | Compositor: the handover (`READY=1`, open without arrival) | Kit | medium |
| 4 | Kit: one shell surface an output, images from a path, what is missing for the program | Kit | small to medium (A) |
| 5 | The program: the approved screens with real sources, five pictures, Sign Out | Apps | medium |
| 6 | Image: element, piece file, handover checks | OS | small |
