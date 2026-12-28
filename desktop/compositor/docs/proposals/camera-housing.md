# A panel with a camera housing, and a capture indicator drawn by the kernel

Design for the first item of task T606, 2026-12-23. Nothing here is built.

Claims are marked **(R)** read in our source, **(D)** read in the kernel's or a protocol's public documentation,
**(K)** known from use and not checked, **(E)** a judgement.

## 1. In short

- **Two parts of a screen are the kernel's to tell:** where a camera housing cuts into the top edge, and whether the
  kernel itself draws a mark while a built-in camera or microphone is in use.
- **Until the bar is laid out for a housing, the compositor asks for the area below it only.** Then it asks for the
  whole panel, and the bar uses the strip beside the housing.
- **No window is ever under the housing,** in full screen neither.
- **Our capture indicator is left out only where the kernel says it draws its own,** for that device, on that screen.
  In every other case, not knowing included, ours is drawn.
- **A machine that reports none of this is as today:** same picture, same lines to the shell, same answers.

## 2. What is read

I found no property for this in the upstream kernel. One was discussed in 2021 ([1]). What follows is what our kernel
for such machines offers (D; the links belong in the Mac area's task, T598). It is read by its name and form, never by
the maker or the model.

| What | Where | Says |
| --- | --- | --- |
| `notch` | a property of the connector, `hidden` or `shown` | only on a panel with a housing: whether the modes offered cover the whole panel, or only the area below the housing |
| `panel_geometry` | a file beside the connector's others in sysfs, readable by all | the panel's size, the rows of the strip, the housing's rectangle, the corners' radii, the room left and right of the housing |
| `capture_indicator` | the same place | what the kernel's mark shows now (`off`, `camera`, `mic`, `both`) and its rectangle |
| `capture_privacy_indicator` | beside each built-in capture device | `kernel` if the kernel vouches for the mark, else `none` |

- **The files are matched to the screen** by the connector's number, which stands beside them.
- **Places are in the panel's own pixels** and count from its true top, also while only the lower area is shown. The
  mark's rectangle is the exception: it counts from the top of what is shown.
- **A change between the two areas is no mode set,** by the documentation: the panel does not go dark.

**What is believed.** All of this must hold, or the compositor asks for the area below and says why in one line of its
log:

- The housing touches the top edge, lies inside the panel and is no taller than the strip. The form also allows one
  that stands free of the edge (D). That one is not laid out for yet, so it counts as not believed.
- The strip is at most a tenth of the panel's height (E).
- The mode is as wide as the panel, and as tall: the whole of it with `shown`, less the strip's rows with `hidden`. A
  mode of another size, scaled by the display's hardware, is not believed.

**When it is read:**

1. **At the start,** before the first picture. The property is set, then the connector's modes are read again, since
   the choice changes which are offered.
2. **When the session comes back** from another one. The kernel gives us our choice back; it is read, not assumed.
3. **At the kernel's notice** that a screen changed. We do not listen for it today (R). That comes with step 3 of
   [several-screens.md](several-screens.md).

A choice changed while the desktop runs means a new size for a running screen, which the compositor cannot do yet (R).
Until then it is made at the start only.

## 3. What the compositor chooses

**Today** it takes the mode the connector prefers (R). On a panel with a housing that is whatever the boot loader's
setting offers. If that is the whole panel, the middle of the bar is under the housing, and so is a full screen window's
top. So the first step already asks for `hidden` by name.

| | Area below only (`hidden`) | Whole panel (`shown`) |
| --- | --- | --- |
| The screen's size | the shorter one; nothing else in the desktop differs | the whole panel's |
| The strip | black, unused | the bar's |
| Room for windows | the bar takes its height from it | all of it below the bar, which is as tall as the housing |
| When | step 1, and whenever something is not known or not believed | from step 3, once the bar is laid out for it |

The scale does not depend on the choice: the kernel gives the matching physical height with each (D).

## 4. With the whole panel shown

- **The screen's size** as apps are told it is the whole panel's. The strip is taken off only where windows are placed.
- **The usable area starts below the housing,** or below the bar if that reaches farther: the larger of the two, not
  their sum. If the strip goes on below the housing, those rows are the desktop's. The compositor holds this itself, so
  it stands with no bar, or while the bar starts again. Zoomed windows, moves and menus follow the usable area already
  (R).
- **Full screen is below the strip.** The window is told that size, and the strip above it is black. An app that draws
  larger than told is cut at the right and the bottom, and a smaller picture is centered (as today, R). The four places
  in `mode.rs` that use the whole screen for this (size, place, centering, cut) take it from one function.
  - The kernel's mark is by default in the strip, beside the housing (D), so it lies on that black and not on a film.
  - Not chosen: going back to `hidden` for each full screen window. It would change the screen's size for all apps.
- **Apps that want the strip.** An experimental protocol tells an app of cutouts, for its full screen and zoomed
  windows ([2]). We add nothing until it is stable and somebody needs it.
- **The pointer goes under the housing** and comes out on the other side. It is out of sight there for a moment. If it
  stopped, the housing would be a wall between the menus and the clock (E). A press there is the bar's.
- **The rounded desktop** starts where the bar ends, as today (`corners.rs`, R). Its radius stays a setting. The
  panel's own radii are used only to keep the bar's ends clear of the glass's corners.
- **A screenshot** holds the strip as the bar drew it, the part under the housing included. The kernel's mark is not in
  it: we never see it.
- **The lock screen** is the whole panel, with nothing it says under the housing. That is a rule for its own task.

## 5. Which screens

**The one whose connector says so, and no other.** Not "the built-in one": a built-in panel with no housing has no such
property, and is as today.

- Each fact is kept with its screen, in the struct that step 1 of [several-screens.md](several-screens.md) makes.
- A monitor beside it has a bar of today's height, if it has one.
- If the lid is closed and the bar moves to the monitor, the bar is told the new screen's facts, which are none.

## 6. What the bar and the rounded desktop are told

One new key on the shell's feed (`feed.rs`), in the first state a piece reads, so that the bar's first picture is
right. It lists only the screens that have something to say:

`"screens":[{"name":"…","strip":37,"housing":{"x":650,"width":212,"height":35},"ends":{"start":18,"end":18},"mark":{"shows":"mic","x":870,"y":8,"width":10,"height":10}}]`

- **The numbers above are made up.** They are in points, at the screen's scale, rounded outward to whole points. Sent again when the scale changes.
- **`name`** is the connector's, which a shell surface can already ask for (`display`, R).
- **`strip`, `housing` and `ends`** are there only while the strip is shown. `ends` is what the panel's corners take
  from the bar's two ends.
- **`mark`** is where the kernel's mark is now. The bar keeps that place free. A lit panel can have a mark with no
  housing: then `mark` is there alone.
- **A machine with none of it gets no key,** so its lines are today's, byte for byte. A reader ignores a key it does not
  know (R).

**The bar** is exactly as tall as the housing, with no pixel under it (the owner, 2026-12-26: "Let's align the height of
the menu bar exactly to the notch height."). It lays its start and its end out in the two parts beside the housing.
Where a housing is shorter than the bar's usual 28 points, the bar keeps its 28; the owner is asked only if a real panel
has it. **The rounded desktop** is told nothing: it follows the reserved space.

## 7. The capture indicator

D87: an app never listens or watches unseen. The desktop shows it, and the base system's monitor says which app uses
which device (D173). The kernel's mark is a second, stronger witness, for some devices, on one screen.

**Ours is left out for a capture on a screen only if all three hold:**

1. the device's own file says `kernel`;
2. that screen's `capture_indicator` exists, so this is where the kernel draws;
3. and it shows that kind now (`camera`, `mic` or `both`).

**In every other case ours is drawn:** a file that is missing, unreadable or says something new; a camera on a cable; a
device made by software, unless every device it reads from says `kernel`; every other screen; a kernel told not to draw,
which is how ours starts today (told by the Mac coordinator).

- **Rule 3 can lag behind rule 1** as a capture starts. If 1 and 2 hold, ours waits up to 250 ms (E) for 3, so that it
  does not flash. Then it is drawn.
- **Judged for each capture:** with the built-in microphone and a camera on a cable in use, the kernel marks the first
  and we mark the second.
- **Who knows what.** The compositor tells of the screen (`mark`, above). The base system's monitor tells of the
  capture, and must pass on the device's `kernel` or `none`, and for a device made by software those it reads from. That
  is asked of the OS side. The shell joins the two, in one function.
- **The kernel's mark names no app.** So the item that names it stays reachable on every screen, also where our dot is
  left out: in the bar's controls (E; T110 settles its form).

## 8. For the owner, in a design round

**How does the bar sit with the housing?**

1. **Beside it (my pick).** The bar is black as it is now and as tall as the housing, so the housing hardly shows.
   Windows get all of the panel below. The owner has already tried the now playing item around a housing this way
   (T313).
2. **Below it.** The strip stays black and the bar comes under it. Nothing has to go around anything, and windows lose
   the bar's height. This is `hidden`, and what step 1 gives.

If beside it, these are looked at in the same round:

- **Menus too long for the start.** My pick: they go on after the housing, and the status items give way first.
- **The volume and Caps Lock pill,** which grows out of the bar's middle today. My pick: out from under the housing, as
  T313's does.
- **The bar's height:** answered, exactly the housing's (section 6), with the same text size.

## 9. The steps, and how each is checked

| | What | Shown by |
| --- | --- | --- |
| 1 | The property and the files read; `hidden` asked for by name; what was found in `info` and in the log | Unit tests on good, broken and absurd files. A machine without them: the same answers as before. |
| 2 | The strip in the usable area, full screen and the feed, on the headless screen, from a stand-in: a folder with the same files, and a test command that sets the choice | Zoomed, full screen, moved and popup windows never in the strip, at 1, 1.75 and 2. The feed's lines unchanged without the stand-in. |
| 3 | After the design round: the bar for a housing, then `shown` as the default | The bar's pictures. On the real panel, by its coordinator. |
| 4 | The capture indicator, with T110 | A stand-in for each row of section 7: each of the three rules missing in turn, and ours is drawn. |

Step 1 is small. Steps 1 and 2 touch `udev.rs`, `state.rs`, `mode.rs` and `feed.rs`, so they wait for T455, T972 and
T1068, and are best after step 1 of T985.

**Not known yet:** whether the property can be set through the library before its first mode set, as section 2 needs;
whether a full screen window that starts below the strip can still go to the screen without being composed; and
anything on a real panel with a housing, since nobody has tried one.

## Sources

1. The kernel's display list, [Display notch support](https://lists.freedesktop.org/archives/dri-devel/2021-April/304651.html),
   April 2021. Known from a search's summary only: the list did not let the page be read.
2. [xx-cutouts-v1](https://wayland.app/protocols/xx-cutouts-v1), experimental: for `xdg_toplevel` only.
