# The web view (prototype)

A web page drawn by Chromium in its own processes, shown as an ordinary element of our scene:
laid out by our layout, clipped, rounded (continuous corners included), faded, transformed and
animated like any other element, with our own elements drawn above it. Pointer, wheel and keys
over it go to the page. This is the first proof of D69 (specs/13-app-framework.md, section 14):
the frames come from the Chromium Embedded Framework's off-screen mode for now, a stand-in for
our own embedding of Chromium, which will hand over the same kind of shared texture.

Status: a prototype. It works on macOS (Apple Silicon) and on Linux, with a page at one pixel a point there.
The engine is a program of its own ([below](#the-engine-in-a-program-of-its-own)).

## Layers

```
React            <WebView src=…>  (packages/web/src/webView.tsx)
                   └─ <surface source=NAME>  an element of ours, plus calls to the engine
node-host        webOpen / webHear / webNavigate / webCommand / webClose  (crates/node-host/src/web.rs,
                   feature `web`; says where the engine's program is)
core             Kind::Surface, prop `source`  (protocol: "surface")
                 kit_core::surface: SurfaceHost (a surface to be had), SurfaceHold (what the
                   producer that has it may do to it) and SurfaceClient (what the surface
                   reports back: size and input)
kit-web          Engine and View, and the line to the engine's program; names no engine
backend-rune     the surface element on Rune's NativeSurface (crates/backend-rune/src/surface.rs)
kit-web-cef      the engine's program over the Embedded Framework (crates/web-cef): the only
                   crate that names it; replaced by our own embedding later
```

Nothing of the Embedded Framework appears outside `crates/web-cef`, and nothing of Rune
outside `crates/backend-rune`. A surface is not specific to the web: anything that produces
frames in another process (a video decoder, a remote desktop, another app's window) can
present to one.

### The surface element

`<surface source="NAME">` draws the latest frame presented to the surface named NAME. The
producer gets the surface from the backend (`Backend::surface(name)`), attaches itself, and is
given a hold on it (`SurfaceHold`). On that it calls `present(layer, frame)` with a frame it lends
for the call:

- `FrameHandle::IoSurface` (macOS), `FrameHandle::Dmabuf` planes (Linux), or `Bgra` bytes
  (the software path);
- `Alpha::Premultiplied` or `Straight`: Chromium's output is premultiplied BGRA in sRGB.

Where the computer draws the app's windows in software, the web engine hands over bytes and no shared
texture. The app says so in its hello, as its first window has found it (it waits 3 s at most for that,
and takes a computer that has not said as one that draws in software). On a computer with a graphics
card nothing changes.

An engine that ends by itself within 30 s of its start is started once more, and the pages it had come
back at their addresses: once for as long as the app runs, with one line in the app's journal. That one
draws without the graphics card. What someone ended (the person, the system for its memory, a sign-out)
and what the app ended is not started again. A page's history does not come back.

Two layers: `Main`, the page, and `Popup`, which the engine draws for a `<select>` list or a
date picker; the popup is placed where the engine says (`popup(rect)`) and drawn as a child of
the surface element, so it is transformed with the page. It is cut off at the element's own edges,
whatever is around the element.

**A surface is one producer's at a time.** Another one that attaches ends the hold before it, and so
does the producer itself, with `SurfaceHold::end`, or with `stop` where another hold of the same producer is
to follow: its client is then still told of the size and the focus. From the moment that call returns nothing
of the old one arrives: no picture, popup, cursor or caret, and no move of the focus. What it had there goes,
but for the last picture, which stays until `clear`. A producer that is done leaves with `SurfaceHost::leave`,
whether it has a hold or not: the surface lets go of its client, unless it has another by then.

**A web page has a hold of its own.** So a list that one page left open, or a message that comes late of it,
is never over the next page of the same view. A reload keeps the last picture until the page has drawn. For
another address it goes at once, as it would stand under that one's name.

What the backend keeps for a producer, such as its buffers on the graphics card, goes with the hold. A producer
whose pictures cannot be shown costs one line of the log a hold, not one a picture.

**Resize policy.** One texel per device pixel, anchored at the top left, never stretched. While
the element's size and the frame's size disagree (the engine is one to three frames behind a
continuous resize), the last frame holds still at its own size: a growing view shows the
element's background at the right and bottom edges for those frames, a shrinking one crops.
Stretching would make the text jump in size on every step of a resize, which is worse than a
thin margin that lasts a few frames.

**Device scale.** The element reports its size in points and the scale of its display; the
engine renders `points × scale` pixels, and at least one to the point. A surface that takes another's
place in a box that keeps its size (an element given another `source`, or a new element with the `testID`
of the one it replaces, as tabs are) is told that size too, once, by the layout that first shows it. On Linux
the engine takes our scale only with one of its features off (`web-cef/src/main.rs`); `web-probe scales` is
the check that tells if a later engine drops that name.

**Input.** The element takes pointer (move, leave, buttons with click counts, the secondary
button), wheel (precise trackpad deltas with their phases, or line deltas), keys (with the text
they type) and focus, and hands them to the producer through `SurfaceClient::input` on the
drawing thread. Our scrolling physics are not applied: wheel deltas go to the page, which
scrolls itself. Tab is the page's while it has focus; when the page gives focus up
(`focus_next`), focus moves to our next or previous element, unless it is somewhere else by then. The page's
cursor is shown over the element, as our own cursor of that kind: the engine says which kind, and
its picture is never taken (`view.rs`, `fn cursor`; the names that share one of ours are in
`desktop/compositor/docs/cursors.md`). When the pointer leaves the page with no button held, the
page's cursor is forgotten, so that it does not show on the way back over something else. With a button held, the shape stays while the pointer is beside the page, as over our own elements.

**A page's own picture** (`cursor: url(…)`) is shown too, from 1 to 128 points a side (256 pixels; `image-set` for a
sharper one), but only where the whole of it lies over the web view: near an edge of the view, over anything of
ours drawn on it, where the view is clipped, and while a menu, popover or dialog of the app is open, it is our
arrow. So is it, until the pointer moves, after the view moves or changes size and after such a menu has closed;
and while a press that drags nothing is held and moved, as the one that brings the window forward is. A page that
shows another document, or stops, keeps no picture. At the view's own edges the engine refuses such a
picture itself, as a browser does, and the next cursor of the page's list is shown there. One that cannot be loaded or is too
large shows the next cursor of the page's own list, as in a browser. A page changes it at most once in 33 ms. A
page's own popup (a `select`'s list) shows no picture.

An app has nothing to do for this. What it may notice is a page whose pointer turns to the arrow at the edges.

What lies over the view is looked at when the pointer moves, when the view moves or changes size, and when the page
gives another picture; an open menu, popover or dialog is told as it opens. What else appears under a
pointer that does not move is looked at when it next moves.

`packages/web/test/web_cursors.py` checks every CSS value over a real page
(`packages/web/test/web_cursors.sh`, in a hosted job).

### Keys over a page

While a page has the keyboard, a key is the window's or the page's by these rules (T2859).

**The window's, and never the page's.** Close Window, Quit, and the commands that the app names for its window:

```tsx
const KEPT = [NewTab, NewWindow, OpenLocation] as const;

<CommandWindow registry={registry} keptFromPages={KEPT}>
```

Such a chord goes to the window's commands while its command can run: it runs once, as from a field, and the page
hears neither the press, the repeats nor the release of that key, whichever key is let go first. A letter that the
page has already, and that Control joins while it is held, stays the page's. On our desktop an app that says
nothing of Quit or of that key has it all the same (T3030), so Command-Q is the window's there too. Where a command
cannot run, is given `"none"` or is not there, the chord is the page's.

**Everything else: the page first.** The key goes to the page. If nothing there uses it, it comes back to the
window, which hears it as a key that no element used, so the app's command for it runs. A page uses a key by
calling `preventDefault`, or by doing something with it of its own: typing it, moving a field's caret, scrolling.
A page that listens and does neither has not used it, as in a browser.

- While a field of the page has the keyboard, what types, what moves the caret and the editing chords (`Mod+A`,
  `C`, `V`, `X`, `Y`, `Z`) never come back, also where they did nothing there.
- Tab and the menu key never come back.
- A key comes back for two seconds, and only while the view still has the keyboard and shows the same document.
  A page's later word changes nothing.

**A page that does not answer.** A page whose scripts have not let it answer for two seconds after a press is taken
not to answer. Until it does, or has another document, Reload (`view.reload`), Stop (`view.stop`), Back and Forward
go to the app at once, and those pressed in the two seconds before run then. The other keys are still the page's.
A page whose script does not end takes no new document either, so Reload, Back and Forward of such a page, by a
key or a button, end the running script first.

The window knows all this from the published commands (`kept` and `silent`, [commands.md](commands.md#keys)). The
engine's program knows which keys a page did not use (`on_key_event`), and asks the page's process beside each
press whether it answers (`crates/web/src/press.rs`).

**Which key.** A page is told two things of a key: the place (`event.code`, from the key itself) and what the
layout makes of it (`event.key`). On Linux the input carries the kernel's code of the key, and the engine's
program turns it into what Chromium reads (`kit_web::physical`). On macOS the place is still worked out from the
character, as on a US layout. A modifier pressed by itself reaches a page on Linux only.

`packages/web/test/web_keys.py` checks both, and the rules above: in the part `web-view` over the stand-in engine, which says what
reached it, and by hand or in a job with `--real`, where a page's own script judges every key of the keyboard.

**Copy, cut and paste** are the app's, not the engine's ([below](#copy-cut-and-paste)).

**Input methods** (accents, Japanese, Chinese, a panel of emoji). The engine tells the app where text goes in the
page, or that it goes nowhere, and whether the field is a password's. While it goes somewhere and the view has the
keyboard, the page gets what an input method makes: the text that is being composed, with its parts and the one that
is chosen (`Input::Compose`), and the text that is written (`Input::Commit`).

- The method's list is at the field's lower left corner until the first letter, and at the text from then on. In a
  page that is one large editor that corner is far from the text. A field whose place is not found has its list in the
  view's lower left corner: one in a frame of another site, when more than one frame has that frame's address, or the
  document around it has more than 50,000 nodes.
- A password's field has no input method. On Linux the desktop is told that it is one; on macOS there is no method
  while such a field has the focus, and a dead key there waits for T1979. A field that was a password's once stays one
  until the focus moves, and one whose kind is not known has no method.
- Only the frame that the browser itself knows to have the keyboard counts. What it says of its field is asked at each
  letter and whenever the selection changes (`crates/web/src/focus.rs`), and only ever makes this stricter. A page
  that turns a field into a password's with no input at all is seen at the next letter, which has then gone to the
  method. A page that does not answer costs no key.

The press that brings a window forward does nothing in the page, with either button (D213; on macOS a right press brings
no window forward and reaches the page): the producer hears no
press, drag or release of it, and the next press is the first of its run. The pointer's place and the wheel reach a
page in a window behind as before.

**Whose the pixels are.** A producer that lends a frame for longer than the call gives a `Lent`
with it (`present(layer, frame, lent)`). It is dropped when nothing reads the pixels any more: after
a newer frame took its place and the graphics card is done with it, or at once for a frame that is
copied or cannot be shown. Without one the pixels are the producer's again when the call returns,
as with the Embedded Framework today, and what the renderer reads later may have changed.

### Copy, cut and paste

For the person's Copy, Cut and Paste the app, and not the engine, writes to the clipboard and reads from
it. Plain text only: formatted text and pictures are left out.

- **The press is known to the app itself.** The surface element takes the person's Copy, Cut and Paste (the
  renderer's own idea of those keys, `KeyEvent::edit_command`, so Control or Command as the person chose),
  and the same from an Edit menu (`SurfaceClient::edit` and `paste`). The page gets no key press for them.
  Select All, Undo and Redo go to the page as keys, or as commands from a menu.
- **Copy and cut** ask the engine what the page has selected (`edit`, with a ticket) and take one answer
  (`copied`, in parts): for that ticket, from that page, within 2 s. A newer press replaces the older one.
  An answer that nobody asked for, a second one, a late one, or one from another page is left. A cut takes
  the text from the page only once the clipboard has it (`delete`), so a failed cut loses nothing. The page's
  process then removes it only if that same text is still what is selected there; otherwise it stays.
- **A password's field gives nothing**: the engine's side reads nothing from one, and the app takes nothing
  while the caret it was told of is a password's.
- **Paste** reads the clipboard at the press, and gives the page the text as typed text (`commit`). So a
  page's `paste` event does not fire, and a page that draws its own editor with no field gets nothing.
- **At most 1,000,000 bytes**, as the line writes them (a quote and a line break count twice). Of more,
  nothing is copied, cut or pasted, and the app's journal says so: never a part.
- **What this leaves out**: a page's own `copy` and `cut` handlers do not run, so a page that puts
  something else than its selection on the clipboard does not. A page that gives these keys a meaning of
  its own (a terminal's Control+C) does not get them. **A page's own "Copy" button** (a script's
  `writeText` at a press) reaches nothing on the desktop on Linux. On macOS, where the engine has the system's
  pasteboard, it is not checked.

## The engine in a program of its own

What `<WebView>` uses.

| | |
| --- | --- |
| `crates/web/src/line.rs` | the messages and their limits |
| `crates/web/src/line/socket.rs`, `ports.rs` | what carries them on Linux, and on macOS |
| `crates/web/src/program.rs` | how the engine's program is started and ended, on both |
| `crates/web/src/engine.rs` | the framework's side: `Engine`, one an app, and `View` |
| `crates/web/src/serve.rs` | the engine's side, as far as it is the same for every engine |
| `crates/web-cef` | `kit-web-engine`, the program over the Embedded Framework |
| `crates/web/src/bin/kit-web-stand-in.rs` | an engine without a browser, for the checks (`crates/web/tests/engine.rs`) |

On two real machines a page moves as evenly as it did with the engine in the app's process, or more so, and a key
press costs a little more, far less than the time of one picture. Why a key does and a pointer's move does
not is not known.

### The line

The framework and the engine's program talk with messages of ours that name no engine. A message and its
files travel together. On Linux they go over one socket without a name, made for that one engine.

**On macOS they go from port to port**, and a picture is a right to a surface of the system's instead of a file.
A program that is started there can only be given what any other program gets that the app starts at that
moment. So it is given a door: a port for one greeting. The kernel says who greets, and only the program that we
started is let in (`a_stranger_is_not_let_in`). Its greeting brings a right to one answer, and the answer brings
both ports. The app makes them, so but for that one answer it never sends to a port that the engine names
(`a_greeting_brings_one_right_to_one_answer`). In that moment the door goes, with what waits at it, and nothing
that came there counts as the engine's (`what_waits_at_a_door_that_is_gone_is_not_the_engines`). So nobody else
has a way to either side. What the app had registered for the programs it starts is back after the start
(`what_was_registered_before_is_there_after_a_start`).

Strangers may leave the program no room at the door. So a door is given up after 16 messages of theirs, or one
that is longer than any of ours (`a_door_with_too_many_strangers_is_given_up`), and when the program ended outside
after some had come. It is started once more by itself then
(`a_program_that_found_no_room_is_started_once_more`), and a second time is a start that failed.

**The app takes the engine's messages as hostile**, because the engine runs the web's code. The engine's
side uses the same code with the same limits, but it trusts its app in one thing: where its files are, as
the app that started it says so.

**What breaks a rule ends the line, and with it the engine, never the app.** What an app itself asks for
is not held against the engine. An address that is too long is not opened, and the page says that it did not
load. A script that is too long is refused to the caller. A text that is typed or pasted goes in parts, up to
1 MiB of it, and a composition is cut.

All pages are in one engine, so **no page may get to a limit that ends the line**. The engine's side stops
each page by itself before that (`Served::say` in `serve.rs`, the same for every engine). An engine that is
in order never meets the app's limits, in whatever order things come
(`no_order_ends_an_engine_that_keeps_the_rules`); they are for one that a page has taken over.

A text is as long as it is written on the line: a quote takes two bytes, and a control character six. A
download's name is counted in its own bytes, as a folder does.

| What | The app ends the line at | What the engine's side does before | Check (`crates/web`) |
| --- | --- | --- | --- |
| A message | more than 64 KiB or 4 files, or another number of files than it says | nothing longer comes about: its texts are cut (below) | `a_hostile_message_ends_the_line_and_leaves_nothing_open` |
| A file | anything but memory and a graphics card's buffer; on macOS anything but a surface, as large as the message says and laid out as pictures are, and not much longer than its rows | it sends no other | `a_file_that_is_no_pictures_ends_the_line`, `what_no_message_of_ours_has_ends_the_line`, `a_surface_is_what_it_says`, `a_surface_of_another_shape_is_refused` |
| An address | 32 KiB | one that is longer is told as whose it is: `https://a.example/`, `blob:https://a.example/`, or `data:` | `an_address_is_told_whole_or_as_whose_it_is` |
| A title, a name, a reason | 1 KiB | cut, between two letters | `a_page_at_its_limits_takes_no_other_along` |
| Who asks | 1 KiB | the question is refused: a part of an origin is somebody else's | `what_does_not_fit_is_made_to_or_left_out` |
| Downloads pending or in progress across all profiles | 65 | the 33rd is refused | `downloads_have_room_across_pages_until_canceled_or_finished` |
| A download's name | one that is no name in a folder: with `/` or a control character, empty, `.`, `..`, or more than 255 bytes; and one with a character that cannot be seen or turns the direction of writing, as those make an ending look like another | `/` and control characters become `_`, what cannot be seen is left out, and of a long name the ending stays when it is 63 bytes or less | the same two |
| Questions of a page without an answer | 17 | the ninth is refused unasked | `a_page_at_its_limits_takes_no_other_along` |
| Pages on offer that a page opened | 17 | the ninth is not opened | the same |
| Profiles that have pages at once | 65; an app has 32 | | `an_app_with_too_many_profiles_ends_the_line`, `there_is_an_end_to_profiles_that_are_open_at_once` |
| A profile | one that is neither a name (above, "Profiles") nor a private one | it sends none | `a_profile_is_a_plain_name_or_a_number` |
| Pages at once | 1,025; an app opens 512 | with 512 no page opens another | `there_is_an_end_to_pages_and_offers`; the engine's 512 has none |
| Events of a page that the app has not heard | 65, or 8 MiB of all pages together | after 32, or 4 MiB of all pages, only the newest visit and the newest failure wait; questions, offers and downloads are refused | `a_page_at_its_limits_takes_no_other_along` |
| Messages that wait for an engine that does not read | 4,097 or 8 MiB | | `the_message_after_the_most_that_wait_ends_the_line` |
| Messages that wait for an app that does not read | (its engine ends the line) 32,769 or 64 MiB | that is room for the newest state of 512 pages and as much again; how a page is now (state, cursor, caret, list) waits once a page, whatever is said between | `an_engine_has_room_for_how_all_its_pages_are` |
| What a person does while a page holds the engine's thread | (its engine ends the line) 4,097 messages, whatever their length | what is more than 2,048 messages ahead is lost, but for what lets go of a key or button | `a_page_at_its_limits_takes_no_other_along` |
| A copy or a cut | an answer of more than 1,000,000 bytes in all, or a part of more than 16 KiB; an answer that was not asked for is left | it sends none of a longer one, and says so | `more_than_the_most_goes_neither_way`, `a_page_gives_one_answer_to_one_press` |
| A picture | 16,384 pixels a side, 48 Mi pixels in all, or 64 more a side than its view | it has the size that the app gave. Both sides ask one rule for it (`within` in `line/picture.rs`): at least a pixel to the point, and fewer only for a view that would need more than that | `what_no_engine_may_do_ends_it_and_not_the_app`, `a_size_is_one_that_a_picture_can_have` |
| The page's own list | 4,096 pixels a side | a larger one is not shown | `a_page_lends_no_more_than_is_taken` |
| A page's pointer picture | 128 points and 256 pixels a side, 0.5 to 4 pixels to a point; parts of 45,000 bytes, and the app takes one in 33 ms, the newest | the arrow; one that the engine sends past these ends it | `a_pointers_picture_out_of_bounds_is_refused_before_a_byte_of_it` |
| Pictures of one layer that the app holds | a fourth | none is made until one is back; then the page as it is now | `a_picture_is_the_apps_until_it_gives_it_back` |

- **After a page's address was too long, a reload in a new engine opens only whose it was.**
- **A failure and its page are told apart.** The engine tells of a failure (`load-failed`), and the page's state
  says whether its own page about the newest one is shown (`shows_error`): from when that page has loaded until a
  document starts. With the real engine on Linux a refused address is told in this order: the loading starts, the
  failure, the title (the host), the end of the engine's page (no start of a load, no new address), the end of the
  loading. About a second later the engine's page loads once more and gives that up.
- **A page has an address once it has shown a document.** Until then the engine says that there is none,
  and the app shows the one that it asked for.
- **Nothing is taken that was not asked for** (`line/ledger.rs`): a page that nobody opened, an
  answer to no question, a number used before, a word after a page's `closed`.
- **A question, an offer and a download have numbers of the framework's own.** Only the view that a
  question was put to can answer it, and the question goes with its page. So a late yes never answers what
  another page, or the next engine, asks.
- **A file is judged before it is touched** (`line/picture.rs`), by what the kernel alone knows of it. A
  question to the file itself, closing it included, goes to its file system, and one of the engine's own may
  never answer. So a file is asked for its name first, which the kernel keeps, and for more only when that is a
  graphics card's buffer's. One of another kind is closed on a thread that nobody waits for, and so is the app's
  end of the line, with what waits in it unread.
- **On macOS a message keeps what came with it until all of that is known to be surfaces** (`line/ports.rs`). Else
  it goes back whole, on such a thread too, and the line ends at once. So nothing in the app closes a thing
  that it does not know while it holds a lock, whatever ends the line (`what_is_no_surface_holds_nobody_up`,
  `what_waits_at_the_door_holds_nobody_up`).
- **A surface brings what its maker attached to it.** Nothing of ours reads that; the renderer reads what says
  how colors are meant. Three of these the app sets itself when it takes a picture in: the YCbCr matrix, the
  transfer function and the color primaries. Whoever made the surface can change them after, and a picture with
  a value that the renderer does not know is not drawn. Two are not set, and are read for a picture in HDR only:
  the light levels of its content, and of the display that it was made on. One of another form is left out. So an
  engine can get its own colors wrong, and nothing else. The renderer can also be given all five, and then it
  reads none from the surface. Our message has no field for them yet, as every picture is plain sRGB; one in
  another color space would bring it.
- **A picture's file is as long as its rows need, where the rows are plain.** How a graphics card lays them
  otherwise only its driver knows: that is judged when the renderer imports the picture, which it refuses for
  a file shorter than the driver asks for. Memory is read, never mapped: a file that the engine cuts short
  then gives too few bytes, where a mapping would end the app with a signal. That is one more copy, without
  a graphics card only.
- **Unknown messages and fields are ignored**, so either side may be the newer one. A new value of a
  known field goes only to a side that said in its hello that it takes it.
- **No text from a page is in an error or a log line.**

### Its start and its end

- **One engine an app**, whatever number of windows it has. The first page starts it. It ends 10 s after
  the last page closes and the last download ends. Asked to end, it has 3 s, and then it is killed with all that it
  started.
- **The app never waits for the engine**, at quit neither, but once a sideways stroke and for at most 100 ms, over
  a view that asked for free strokes ([A sideways stroke](#a-sideways-stroke)). Its drawing thread takes one lock that other
  threads take too, and nobody waits, starts a program or calls an app's code while they hold it. What does
  wait has a thread of its own: one reads the line and hands pictures to the graphics card, one starts and ends
  the program, and one more removes a folder.
- **An engine whose app is gone ends by itself.** A thread that does nothing else reads the line, and ends
  the program within 3 s of the line's end, also while a page holds the engine's own thread, or within 6 s when
  its folder cannot be removed by then.
- **When it is gone, its pages stop**: each keeps its last picture, address and title, and comes back when
  it is reloaded or another address is opened in it. Nothing starts it again by itself, so an engine that dies
  at each start is tried once a press. The next one starts when the one before has ended, as both use the same
  folder, or 3 s after that one was killed.
- **What broken engines leave has an end.** What one sent that is no picture is closed out of the way, and may
  take its time. While four such closings have been held up for a second or more, in the whole app, no other
  engine is started: its page stays stopped, as after any start that fails, and a press starts one again only
  once what is held up has been closed (`line/closing.rs`, `no_engine_is_started_while_too_much_is_held_up`).
- **When it does not answer for 5 s its pages say so**; a start may take 30 s, until the engine says that it has
  started (`an_engine_that_starts_slowly_has_the_time_to`). The question goes along with input, a command or a
  load, so an app that is left alone has no timer. What a person does over the page meanwhile is not done
  later. The page and its window close at once all the same. Reload ends that engine with every page in it,
  and opens this page in a new one.
  - A running engine that answers again before the person reloads can carry on. If the same question
    goes unanswered for **30 s in all**, the app ends the engine. Its pages stop, even those still loading.
    Reload opens the last document, or the first address if the page had no document yet.
  - The engine's main thread answers the question independently of the site. A slow page can take as long as
    it needs. The Linux check `a_slow_visit_and_an_engine_that_stops_answering` in `crates/web/tests/profiles.rs`
    holds a local response past that limit, then holds the engine instead.
- **It gets nothing else of the app's**: its end of the line (on Linux as standard input), a process group of its own,
  the variables listed in `PASSED_ON` (`engine.rs`), and no other descriptor. Its own errors go nowhere,
  as they may hold addresses; `KIT_WEB_ENGINE_ERRORS=1` lets them through for a trial. On macOS nobody who looks
  after the app's own faults is told of the engine's (`the_engine_gets_nothing_else_of_the_apps`). The system still
  writes its report of an engine that crashed, in `/Library/Logs/DiagnosticReports` and not in the person's own
  folder. The way to the system's services (the bootstrap port) and the permissions that a person gave are the
  app's there today, and the walls' task changes that.
- **The app's journal says why something ended**, in lines of the app's own with nothing of a page in them
  (T2438): `kit: the web engine ended by itself: signal 6, after 1.6 s` (or `exit code N`), and for a page's
  process `kit: a web page's process ended: killed, code 9`, whose words are `crashed`, `killed`,
  `out of memory`, `did not start`, `ended abnormally` or `unknown`. The second kind is at most 20 lines a
  minute, then one that says there were more.
- **All pages are in one engine**, so a page that ends the engine takes the others along. They come back
  one by one, each by its own reload or a new address.

The app is told where the program is by `KIT_WEB_ENGINE` until it has a package (T1662). The program finds
its library and resources beside itself.

### Where the engine keeps its files

In `web` in the app's own data folder (`~/apps/<id>/data`), which only the person can open. It is not
used when it is a link or somebody else's. Two apps never share a folder. It is in the app's data and not in
its cache, as a named profile holds what the person has there: it goes with the app, and follows the app's
data into a backup. The engine takes no profile's folder that is not directly in its own, so what Chromium
can make again (each profile's cache of what servers sent) lies there too.

Where an app has no folders, as in a checkout, each start of the engine makes a new one in the system's
folder for files of the moment, and it goes with the engine: there a named profile lasts as long as the
engine does. The engine removes it at its end. When that was
killed the app does, on a thread that nobody waits for. Neither follows a link, or goes deeper than 64 folders:
what is below stays. When both are killed, or the app is and its engine hangs, files may be left there too;
nothing of ours removes them later. `KIT_WEB_DATA` names another place. The variables that say where are read
once, when the app opens its first page.

### Profiles

A profile is one set of cookies, local storage, indexed databases, caches and service workers. Two share
nothing of these. One engine an app holds them all (D255).

```tsx
import { privateProfile, profile, WebView } from "@rouge-kit/web";

const work = profile("work");                 // kept: there again after the app restarts
const [own] = useState(privateProfile);       // in memory only, gone with its last page

<WebView src={address} />                     // profile("default")
<WebView src={address} profile={work} />
<WebView src={address} profile={own} />
```

- **A name** is 1 to 64 of `a` to `z`, `0` to `9`, `-` and `_`, and begins with a letter or a digit: it is a part
  of a path (`profile-NAME` in the folder above). No capital letter, as a file system may take two names that
  differ only by that for one folder. An app that lets a person name profiles keeps those names itself, and
  gives the engine an id of its own.
- **A private one** is the object that `privateProfile()` gave: pages that are given it share it. When the last of
  them closes it is gone, and a page that is given the object again finds it empty. Its pages' cookies and
  stored values are not written to disk. Swap, a crash dump and a graphics driver's caches are outside that.
- **A page's profile is fixed** when it is opened, and a page that it opens has the same, in a later engine too. A
  `<WebView>` that is given another throws, and so does `useWebPage`; give the element another `key`. A page
  object takes `profile` in its options: `openWebPage({ address, profile: work })`.
- **At most 32 profiles have pages at once** in an app. A page of one more says that it did not load. The engine
  ends the line at twice as many. A named profile that was open stays loaded in the engine until the engine
  ends.
- **What a named profile holds** is protected by the folder's permissions and the app's sandbox, and by nothing
  else: its cookies are not encrypted with a secret of the person's (Q180).
- **A cookie without an end** goes with the engine, as in a browser that does not restore a session. What a
  page stored in the last seconds before the engine was killed may be lost.

The default profile is kept now. Before profiles all pages shared one store in memory, so nothing that was
on a disk had to be moved.

Not built: a list of profiles, removing one, and removing by kind. Nothing is in their way: a named profile
is one folder whose name is the profile's, and clearing by kind is a new message to the engine.

The checks with a real engine are `crates/web/tests/profiles.rs`.

### What a hostile page or app can still do

**A page, by what every page may do:**

- Use the processor, the memory and the graphics card, as in any browser. Nothing here limits the engine's
  memory.
- Hold the engine's thread, or end the engine by a fault in it. The other pages of the app are then not
  answering, or stopped, until they are reloaded.
- Draw anything inside its own place, also something that looks like a notice or a dialog of ours. It draws
  nothing outside it: a list of the page's own is cut off at the view's edges, and the caret stays within them.
- Choose its title, and the names it gives. They are plain text of a bounded length, with no other promise:
  an app shows them as text and makes no path or command of them.

**A page that took over the engine's process, besides:**

- Be every page of that app: see what is typed into them, draw them, and tell any address for them. What an
  address bar shows is the engine's word, and so is who asks a question.
- Do what the engine may do, and today that is what the app may do: both are in the app's one sandbox. The
  line holds what comes over it; walls around the engine are a task of their own
  ([proposals/web-view-engine.md](proposals/web-view-engine.md#3-the-sandbox)). A process group is
  no wall: what holds the engine and all that it starts is the walls' task.
- Keep the app as busy as the limits above allow, or end the line. The app goes on.

**A page or its engine, about a sideways stroke**, can only say that a stroke over itself does or does not go
on to what is around the view. A page that is slow to answer holds the drawing thread for up to 100 ms, once a
stroke, over a view with `hasFreeStrokes`.

**An app** sees all that a person does in the pages it shows, runs scripts in them, and can read the
engine's files, which are its own. Nothing here guards a page from the app that shows it. So signing in with
somebody else's account belongs in the person's browser. Another app's pages are out of its reach, as each
app has an engine and a folder of its own.

Today's engine does not report visits or ask permission questions yet.

## What shuts a page in

On Linux, Chromium shuts each page's process in twice: a place of its own, and a filter on what it may ask of
the kernel. The engine runs with both on (`crates/web-cef/src/walls.rs`).

| Where it runs | What a page's process gets |
| --- | --- |
| Outside a package, on a system that lets a program make namespaces | Chromium's own, both |
| Outside a package, on a system that does not, or as root | No page. Its `error` says why and names the switch that asks for open pages |
| Outside a package, with `--no-sandbox` in `KIT_WEB_FLAGS` | Nothing, as asked. The app's output says that pages are not shut in |
| In a package, with a helper beside the engine where Chromium looks for its own (`chrome-sandbox`) | Whatever the helper gives |
| In a package without one | No page. Its `error` says why, and the page counts as stopped |
| In a package with a helper, where Flatpak gives no smaller sandbox that holds this program | No page, and why |
| In a package whose engine was updated while the app was open | No page, and why: the app is to be restarted |

Every switch that takes a wall away or makes one weaker counts as `--no-sandbox` does, however it is written
(`WEAKENING` in `walls.rs`). A package takes none of them: it reads no `KIT_WEB_FLAGS`, and an engine that
was started with one shows no page.

Flatpak lets nothing inside it make a namespace, so in a package the first wall needs a helper that asks
Flatpak's portal for a smaller sandbox. Chromium asks only whether a helper is there, and where the helper then gets
nothing a page stays empty with nothing said. So the engine first asks Flatpak itself (`flatpak-spawn --sandbox`,
10 s at most) for a sandbox that holds its own program, from a portal that is new enough for the helper. Flatpak
starts one with the newest files of an extension, not with those the app was started with, which is why an engine
that finds `.updated` beside itself or above it shows nothing. The helper comes with the
web engine's extension (`os/elements/delivery/web-engine.bst`): zypak, with patches of ours (`os/patches/zypak/`).
On macOS nothing is shut in yet.

An engine that never says its first word leaves each page with an `error` that says that it did not start.

The checks are `crates/web/tests/walls.rs`, run by hand or in a job.

## The momentum after a flick

On macOS the system sends the glide after a flick as events of its own, and the kit takes them from the whole
window, as our lists glide themselves (`own_glide`, docs/scrolling.md). A surface has no glide of ours. So the
window hands them to the surface whose stroke lifted (`glided`, crates/backend-rune/src/surface.rs), after that
stroke's own events, and the page is given the system's momentum with its start and its end, as Safari's is. A
stroke that the page let go (below) takes its momentum with it. A popup's window does not have this hook.

Where the momentum begins and ends are values that an older engine cannot read. An engine says in its hello
that it takes them (`MOMENTUM_ENDS`, crates/web/src/serve.rs); one that does not is given all of it as momentum
that moves.

On Linux the system sends no momentum, so the kit makes it (`crates/backend-rune/src/surface_glide.rs`) and
gives it to the page as above: its start, one movement a frame, its end. The speed at the lift, the rule for
whether a lift glides at all and the path are a list's (docs/scrolling.md, "When a lift glides"): the renderer's
own tracker of the fingers and its glide, under the physics in effect, so there is one set of numbers. Each axis
is let go from its own speed, as in a list that pans freely, since the page was given both. Under Reduce Motion it
glides as a list does.

The engine's own fling is not used: what drives the engine takes wheel events only, and its curve is not our
lists'.

It stops at once, with its end, when the fingers touch the pad again (on our desktop two that rest are enough), at
a press, at a key, at a mouse wheel's click, when the view is hidden, when the page is asked to go elsewhere or
shows another document (a page that only rewrites its address goes on gliding), and when the surface is gone. A
mouse wheel gets none, nor does a stroke that the page let go. A page that can scroll no further is given the rest
of the glide all the same, for as long as it lasts. A popup's window does not step it.

What a page is given is measured with `packages/web/test/web_gestures.html` (served by `web_gestures.py`), the
app `test/app/webGestures.tsx` and the strokes of `tests/conformance/mac/page_gestures.py`, posted with
`mac/post_scroll.swift` on the macOS test machine and compared with Safari under the same ones. Not given yet: a
pinch (the page hears nothing), the older `wheelDelta` (0), and the hold of one axis that browsers have on a Mac.

## A sideways stroke

A stroke of two fingers over a page goes to the engine, as every wheel does. A view with `hasFreeStrokes` hands a
sideways stroke that the page has no use for to the elements round it, as an ordinary wheel stroke from its first
movement: a swipe back and forward works over the page as beside it
([proposals/back-swipe.md](proposals/back-swipe.md), "Scroll or swipe"). The page gets no more of that stroke than
a start and an end that move nothing. There is no event of its own.

**It is decided once, at the first movement.** A stroke that begins by scrolling reaches the end and stays there.
Only a new stroke that begins with nothing left to scroll is free. A stroke is sideways when its first movement is
more across than up or down. An upright one goes to the page at once. Momentum goes where its stroke went.

**The engine does not tell it.** CEF 158 off screen reports where the main page is scrolled, and has no callback and no
developer-tools message for a wheel that moved nothing. Chromium has that inside (what its own back swipe reads),
and the framework does not pass it on. So a script of ours looks (`crates/web-cef/src/stroke.js`), in a world of
its own in every frame, where the page can neither reach it nor change what it reads. At a sideways wheel event it
looks, before anything scrolls, from what is under the pointer up through its frames:

| What is there | The stroke | Chromium |
| --- | --- | --- |
| A scroller, or a text field, with room that way, in either direction of writing | stays | the same |
| Such a scroller at its end that way, with nothing around it that has room | is free | the same |
| A scroller with `overscroll-behavior-x: contain` or `none`, at its end too | stays | the same |
| `overscroll-behavior-x` on the root element | stays | the same |
| A page that calls `preventDefault` on the wheel | stays | the same |
| A zoomed page that can still pan | stays | the same |
| A frame of another site, one level down | as if it were of one site | the same |
| A frame of another site in a frame of another site | stays, with no look | is free when nothing has room |
| A scroller in a closed shadow root | is not seen: may be free though it has room | stays |
| A fixed element over a page that has room | stays | is free |

The script also needs the page's process to answer. It is asked of the drawing thread, which waits: that is how the
first movement, and what follows it, reach the elements round the view with their own times. With no answer in
100 ms (`STROKE`, `engine.rs`) the stroke is the page's, and no further one is waited for until the page has
answered one, however late, or has a new document. A page that is busy costs one wait, not one a stroke. While a view asks for free strokes, its page's wheel
listener is one that may refuse the wheel, so the engine scrolls that page after the page's own thread has seen each
movement. A view without the prop is as before in all of this.

Measured with the real engine on hosted Linux runners with no display, arm64 and x86_64, 30 strokes each way
(medians):

| From the first movement to the first picture | Without the prop | With it |
| --- | --- | --- |
| Sideways | 1.9 to 2.3 ms | 9.7 to 10.1 ms |
| Upright | 1.8 to 2.5 ms | 8.6 to 8.9 ms |

The answer itself takes 0.7 to 1.5 ms (p99 under 5 ms). The rest is the page scrolling after its own thread,
and an upright stroke pays that too. A frame of another site has taken up to 90 ms for its first answer on a
loaded machine, and one page's first answer after its load took over the limit once: that stroke stays the page's.
On a hosted Mac
(macOS, arm64) every case is right too; the answer took 1.7 ms (p90 9 ms, p99 81 ms). Its pictures come too
unevenly to price the prop there (p90 47 to 90 ms without it), one or two of 30 answers took over the limit
in the timing run, and a wait of 100 ms lasted 120 to 190 ms on that machine.

**Checks.** `crates/web-cef/tests/strokes.rs` runs the cases above with the real engine; it needs
`KIT_WEB_ENGINE`, and no workflow runs it yet. The behaviour part `web-view` runs `packages/web/test/web_strokes.py`
with the stand-in engine, and `engine_tests.rs` holds what a hostile answer can do: one that nobody asked for, a
late one, a second one, another page's, and a flood.

## Scroll bars

On Linux a page's bars are the engine's own **overlay** bars: they lie over the page, take no room, show
with a scroll and fade after it. The engine is started with `enable-features=OverlayScrollbar:mode/overlay`
(`on_before_command_line_processing`, `crates/web-cef/src/main.rs`); left to itself it follows a system
setting that says nothing here, and draws classic bars. The `mode/overlay` is needed: the feature alone
changes nothing. On macOS nothing is set: the engine follows the system's "Show scroll bars".

Against ours ([scrolling.md](scrolling.md), "The overlay scroll bar"), measured at scale 1:

| | A page | Ours |
| --- | --- | --- |
| Thumb | 4 wide, 3 from the edge | 6 wide, 3 from the edge |
| Shortest | 17 | 26 |
| Color | over white `#8d8d8d`, over `#121212` `#939393` | black at 0.50, white at 0.55 (within a few steps of those) |
| Light or dark | by the page's own background, also with no `color-scheme` | by the appearance |
| Pointer on a shown bar | widens into a track **with an arrow at each end** | widens to an 11 point pill track, no arrows |
| Pointer alone over a hidden bar | nothing | nothing |

The sizes, the arrows and the timing are constants of the engine's: changing them takes a patch of
Chromium. Drawing our own bar over the view instead would cover only the page's own scrolling, not a box
inside the page. A style sheet cannot do it: the engine takes none at a user's rank, and a
`scrollbar-color` of ours at the author's rank would beat a site's own bar styles.

A site's own styles stand: `::-webkit-scrollbar` draws the site's bar, which takes room as in any browser,
and `scrollbar-color` colors the overlay bar. A page can tell that its bars take no room, as in a browser on a
Mac with overlay bars, and nothing else.

**Check.** `crates/web-cef/tests/scrollbars.rs` (its first lines say how to run it) reads real pages' pictures
and widths: light, dark, a dark page that says no scheme, both kinds of site styles, boxes both ways round,
a right-to-left page, a sideways one and another site's frame. No workflow runs it yet.

## In React

A page is an object, and a view shows it (`@rouge-kit/web`; the design is
[proposals/web-view-component.md](proposals/web-view-component.md), of which this is a first part).

```tsx
// Outside the layouts that show it: a store of tabs, or the component above them.
const page = openWebPage({ address: "https://example.org/", onClosed: () => remove(tab), onNewPage: offer });

const { address, title, pending, canGoBack } = useWebState(page);
<IconButton icon={arrowLeft} label={t`Back`} isDisabled={!canGoBack} onPress={() => page.back()} />
// The same live page in either place: history, scroll place and a half-written form go along.
return isSideways ? <SideTabs><WebView page={page} label={title} /></SideTabs>
  : <TopTabs><WebView page={page} label={title} /></TopTabs>;
```

| Name | What it is |
| --- | --- |
| `openWebPage(options)` | A page that lives until `close()`. Options: `address`, `profile` ("Profiles"), `isTransparent`, `onNewPage`, `onClosed`. |
| `useWebPage(options)` | The same, closed when the component goes away; a changed `address` navigates. |
| `useWebState(page)`, `page.state` | The page's state, the first redrawn on change. |
| `<WebView page={page} label={…}/>` | Shows the page. It also takes `hasFreeStrokes` (below), `className`, `style` and `testID`. |
| `page` | `go(address)`, `back()`, `forward()`, `reload()`, `stop()`, `close()`. |
| `fakeWebPage(state)` | A page with made-up state and no engine; a view of it shows an empty place. |

The state: `address` (the document on screen; the one asked for until the first), `pending` (what `go` asked for
that is not there yet, `{ address, isFromPerson }`), `title`, `isLoading`, `canGoBack`, `canGoForward`,
`error` (`{ address, reason }`: the page itself failed to load, below), `life` (`live`, `crashed`, `closed`)
and `isAnswering`.

- **`error` is there for as long as the engine's page about the failure is what the page shows**, also after it
  is hidden, moved to another view or taken from an offer. `address` stays the last document's meanwhile (a
  first address that failed: `about:blank`, or the one that the page was opened at), so an address bar shows
  `pending?.address ?? error?.address ?? address`.
  - A page that was never opened, because it may not be or the engine did not start, has it too, with nothing on
    screen.
  - It ends when another document is there. A newer failure takes its place.
  - `back`, `forward`, `reload` and `stop` leave it until then. It is undefined while a `go` is on its way, and
    there again if that comes to nothing and the engine's page is still shown.
  - A failure that the engine shows no page about sets none: the document stays what it was.
  - An address that is too long, or a profile too many, was never opened: `error.address` is empty.
- **`pending` ends** when the page shows another address, when a loading ends, when a load fails, and when the
  app asks for something else. An address that a later `go` replaced on its way, arriving or failing, does not
  end the later one's. It is only ever the app's own words, so a bar that shows it shows nothing of
  the page's.
- **One page is in one view at a time.** Of two views of a page the newer shows it, and when that one goes the
  one before shows it again. The other is an empty box meanwhile.
- **A page that no view shows** keeps running and draws nothing: the engine is told that it is hidden, so it
  stops its animation frames and slows its timers as a browser does for a hidden tab. It has no keyboard, and
  loses an open list. Its last picture stays until it is shown again. A move from one view to another in one
  turn does not hide it.
- **`close()` is for good.** A page that closed itself is the same: `life` is `closed`, `onClosed` is called
  once, and nothing that is asked of it is done. Its views are empty.
- **What a page opens** comes to `onNewPage` as an offer with `address`, the opener's `profile`,
  `isFromPress` (the engine's word), `accept(handlers)` and `decline()`. Without an answer inside the
  handler, the offer is refused. A second answer throws. Offered are `http`, `https` and `about:blank`.
- **Until accepted**, a page loads without drawing and keeps its opener (`window.opener`). It can start a
  download and open another tab. That tab must itself be accepted before it can open any more. After the
  handler returns, the page reports its downloads and offers in order. A page that closed itself meanwhile
  already has `page.state.life === "closed"` at acceptance. Leave that tab hidden. Its `onClosed` comes once,
  after the held events. Declining the page declines its held events too.

### Downloads

Give `onDownload` to `openWebPage`, `useWebPage` or `offer.accept`. Inside that handler, call `download.save(path)`
once to accept, or `download.cancel()` to decline. Returning without an answer or omitting the handler declines.
A later `cancel()` stops a transfer until the file starts to be published. Closing the source page does
not cancel the download.

- `download.profile` is the profile of the page that started the download, even if the app switched profiles.
  `address` and the suggested `name` come from the engine. Treat them as display data and never make a path
  from them.
- The app supplies an absolute path in a folder it can already write. The engine gets a fresh file in a
  private folder alongside it. On success the framework links the completed file into place, so an existing
  name is never replaced. A file system without hard links cannot take the file this way.
- `await download.result` gives `"saved"`, `"canceled"` or `"failed"`. A destination already in use, an
  interrupted transfer or an engine that stops during it means `"failed"`.
- The app's greeting advertises `downloads`. An older engine offers none, and a newer one refuses downloads
  and early nested offers when the app lacks that capability.

With the native module built for web and `KIT_WEB_ENGINE` set to the pinned engine,
`node packages/web/test/download.mjs` in `kit/` runs a loopback server and checks both event orders.
One response finishes before the app accepts the page. For the others the server withholds the end
of the file until the source tab has closed, and checks for a disconnect on cancellation or refusal.

### A view with an address

`<WebView src>` is the older form: a view with a page of its own.

`<WebView>` (`@rouge-kit/web`, `packages/web/src/webView.tsx`) takes, for `src`, these props and no others:

| Prop | What it is |
| --- | --- |
| `src` | The first address, not the present one (below). Changing it navigates. |
| `profile` | Where the page keeps cookies and site data ("Profiles"). Default `profile("default")`. It cannot change. |
| `isTransparent` | The page's own background shows through where it is transparent. |
| `hasFreeStrokes` | A sideways stroke that the page has no use for goes on to what is around the view ([A sideways stroke](#a-sideways-stroke)). |
| `label` | The accessible name. Default "Web page", in the person's language. |
| `className`, `style` | The look of the box around the page. By default it fills its parent (`w-full h-full`): put it in a box of the size wanted. |
| `testID` | |
| `ref` | A `WebViewHandle`: `navigate`, `back`, `forward`, `reload`, `stop`, `eval`. |
| `onStateChange` | The address, title, whether it is loading, and whether it can go back or forward (`WebViewState`). |
| `onFirstFrame` | Milliseconds from opening the view to the first picture of the page given to its surface. |
| `onLoadError` | An address that failed to load, and why. |

**The first picture.** The app’s own background shows until the page paints. The engine can send an
empty canvas before that, even after it has reported the title. The view passes over those pictures.
A page that paints only white or black, or leaves its background transparent, counts just the same.
The callback fires once per view, when its surface has received the page’s first main picture. A popup
cannot trigger it. A page can still be loading when it first paints.

In the main document the engine asks for two successive animation callbacks in its own script context.
The browser can draw between them. The engine then asks for a fresh picture, even on a still page.
If the document or a reply never arrives, it asks for the picture a second after loading ends. A new
document cancels that recovery.

**`src` is the first address, not the present one.** A page goes on by itself: by a link, a redirect, a
script. Show the address that the view reports, and never give it back as `src`: each step of the page would
then be a visit of the app's too, and one that is told late takes the page back. The app's own visits are calls:

```tsx
const page = useRef<WebViewHandle>(null);
const [address, setAddress] = useState(HOME);

<Address>{address}</Address>
<Button onPress={() => page.current?.navigate(HELP)}>Help</Button>
<WebView ref={page} src={HOME} onStateChange={(state) => setAddress(state.url)} />
```

A new `src` is a visit also when it is the address that the view reported last. Leaving that one out would
hide a real case: the address changes only when the next page answers. An app that shows B, asks for C and
goes back to B before C came would be left with C, as the view still reported B. And it would not make the
loop above right, only rarer. The same `src` again is no change, so it is no visit: ask with `navigate` or
`reload`.

**A page that stopped, or does not answer, is shown under a notice** (`webViewNotice.tsx`): "This page
stopped." or "This page is not answering.", and a Reload button, over the last picture. Its look is a
proposal. The rest of the window goes on, and the keyboard is the app's again, so Tab goes from the page to
Reload. The notice of a page that answers again goes by itself.

A site that a person's press opens is the next page of the same view in the `src` form.

What the page says is asked for by JavaScript when it gets to it (`webHear`), so an app that is busy is not
sent more than the limits above.

**A `data:` page follows no link to a place in itself**: with the real engine on Linux the press reaches the
page and nothing moves. The same page from a server goes there. An app that shows such links serves the page.

`packages/web/test/web_page.py` checks a real page: selecting by a drag, copy, cut and paste, what may not
reach the clipboard, and a link in the page. It needs the real engine, so it is no part of the workflow.

The part `web-view` checks this with real input (`packages/web/test/web_view.py`), over the stand-in engine,
and `packages/web/test/page.test.mjs` the object alone. With the real engine, which no run of the workflow
has, `packages/web/test/web_real.py` checks that history, scroll place and a typed form survive a move, and
that a hidden page draws nothing and runs on.

## Threads and processes

- Chromium's own processes: GPU, network, storage, one renderer per site, utilities. Each is
  `kit-web-engine` again, started with switches that say which.
- The engine's program runs Chromium's message loop on its first thread. All that comes over the
  line is done there, and what Chromium draws, says and asks for is sent from there.
- The app hears the line on a thread of its own and hands each picture to its surface there. On
  macOS the IOSurface is kept, not copied: we retain it and mark it in use
  (`IOSurfaceIncrementUseCount`) until the renderer releases the frame. Chromium does not
  always wait for that mark: now and then it hands over a buffer we still hold an earlier frame
  on. Such a frame is copied (one GPU blit into a pool of our own) instead of kept.
  `KIT_SURFACE_COPY=1` copies every frame, for comparison.
- Navigation, history and scripts can be called from any thread (JavaScript's).

## Running it

```sh
crates/web-cef/fetch.sh               # the pinned distribution, checked, into build/cef
export CEF_PATH=…/cef_binary_…        # printed by fetch.sh; read when building
cargo build --release -p kit-web-cef -p web-probe
cp target/release/kit-web-engine "$CEF_PATH/Release/"     # it finds the engine's files beside itself
export KIT_WEB_ENGINE=$CEF_PATH/Release/kit-web-engine    # how an app finds the engine's program
target/release/web-probe show         # the browser-like scene; `measure` runs the measurements
cargo test --release -p kit-web --test first_picture -- --ignored --nocapture
```

The probe itself needs no engine to be built. The React demo (`apps/web-demo`) needs the native module built
with `--features web`.
Building the Embedded Framework's wrapper library needs CMake and Ninja.

On Linux, under our compositor with no screen: `python3 -I tests/tools/web-probe/run-linux.py check`
(its first lines say how; `scales` in place of `check` looks at the pictures and the input at every screen
scale). The distribution's `Release` and `Resources` folders must be laid into one, with the engine's program
in it, and `CEF_PATH` names that one.

### Running it on macOS

The demo, from `kit/`, after `tools/yarn install` and with the Node we ship first on `PATH`
(`tests/ci/node-mac DIR` fetches it in a workflow's job):

```sh
crates/web-cef/fetch.sh               # the pinned distribution, checked, into build/cef
export CEF_PATH=…/cef_binary_…        # printed by fetch.sh; read when building
cargo build --release --locked -p kit-web-cef --bin kit-web-engine
cp target/release/kit-web-engine "$CEF_PATH/Release/"     # it finds the engine's framework beside itself
KIT_ADDON_FEATURES=web crates/node-host/build-addon.sh    # the native module, with web views
cd apps/web-demo && yarn build
export KIT_WEB_ENGINE=$CEF_PATH/Release/kit-web-engine    # how the app finds the engine's program
WEB_DEMO_URL=http://127.0.0.1:8000/first.html WEB_DEMO_SIDE=http://127.0.0.1:8000/beside.html yarn start
```

`WEB_DEMO_URL` and `WEB_DEMO_SIDE` are the two pages' first addresses. Without them the demo opens public ones.
`KIT_WEB_ENGINE_ERRORS=1` lets the engine's own errors through.

As a hosted job these commands are one script, given to `tests/tools/remote start --hosted --rust --macos`
([remote.md](remote.md)). It takes about 10 minutes, nearly all of it for the two builds.

A check drives the demo in two ways, and `packages/components/test/mac_input.py` has both:

- **The demo's own controls**, through the inspect socket: `act` on `back`, `forward` or `reload`. The tree has the
  address as the value of `address`, the title as a text, and an arrow that has nowhere to go as `disabled`.
- **The page**, by a click or a key posted through the system at a point of the element `page`. The tree does not
  go into a page, so a check knows where its own page has its link.

An address and a title come before the page's first picture, by some seconds at the engine's first start on a
machine. A check that takes a picture waits for the picture: the demo writes "first frame … ms" beside the title.
`snapshot` has the pages in it, and so has a picture of the window (`packages/components/test/macpicture.swift`).

## Linux: what a test on real hardware must check

- Does the engine deliver `OnAcceleratedPaint` with dmabuf planes (`shared_texture_enabled`)
  on the GPU at hand, under Wayland, and with which format and modifier?
- Does Rune's Linux surface import those planes (Vulkan external memory, or GL with
  EGL_EXT_image_dma_buf_import_modifiers), and is its one copy per frame visible in frame time?
- Who waits for whom: the planes are valid for the callback only; is the copy done before the
  callback returns, or does it need a sync file?
- Colour (the colour chart page), device scale 1 and 2, resize, popups, as on macOS.
- Without a GPU the engine falls back to software frames (`OnPaint`, BGRA bytes), which the
  surface already takes.

## What is missing

- **Linux on a graphics card.** Frames reach the window as the card's own buffers, without a copy. A frame may
  tear, and at 120 pictures a second our window does not draw every one (`docs/proposals/web-view-frames.md`).
- **A view of more than 16,384 points a side** (Linux): the engine does not paint fewer pixels than points, as
  it is told to: such a view gets no new picture.
- **Windows.** Not started (shared D3D11 textures; Rune's surface has them).
- **Focus leaving the page.** Tab cycles inside the page: the Embedded Framework's off-screen
  mode did not ask us to take focus back in our tests.
- **Accessibility.** The page's accessibility tree is not delivered to ours.
- **Profiles** cannot be listed or removed, and nothing of one can be cleared.
- **Drag and drop, context menus, file choosers, dialogs (`alert`), permissions, download progress.**
- **Of the design's page object** (section 8, first version): the lists of the visits back and forward and
  `back(steps)`; `icon`, `progress`, `origin`, `security`; a `pending` address for what the page itself starts;
  `refused`, `stays`, `endsAt`; `onVisit`; questions; a still picture for
  `fakeWebPage`; the Rust form. `src`'s `eval` is still there.
- **Input methods.** Text that is written already is not taken back to be composed again (T2303). A script in a page
  sees the composition and the input, and no key press for them, where a browser tells it of one.
- **Frame pacing.** The engine draws at the rate we set (60 by default), not in step with our
  display; external begin frames would tie the two.
