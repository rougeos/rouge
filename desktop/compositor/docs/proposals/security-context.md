# Which app is asking: sandboxed clients and the table of globals (T609)

**Sections 1 and 2 are built** (`src/sandbox.rs`, `src/globals.rs`; the step `sandboxed`), with every app offered what it was
before until the owner has answered. Sections 3 and 4 are not. The facts were read in our code, in Smithay and
wayland-backend at our pins, and in Flatpak 1.18.6's public source; Flatpak itself was not run.

## 1. How a client is known

The compositor offers `wp_security_context_manager_v1`. Before a sandbox starts an app, it hands us a listening
socket with the sandbox's name, the app's id and the instance's. We write these into each connection that arrives
there. No request can change them, so they hold for the client's whole life.

| Kind of client | How it is known | Counts as |
| --- | --- | --- |
| **Shell** | the compositor made the connection and started the process (`is_shell`) | the desktop's own piece |
| **App** | it came through a sandbox's socket | the app id the sandbox gave |
| **Person** | anything else on the ordinary socket | the person, and no app in particular (D183) |

- **An app can fake none of it.** The app id its window claims stays a claim. Where the two differ, the sandbox's
  counts (T511, T613).
- **A program with no sandbox can fake all of it.** So a context only takes rights away: it never gives more than the
  person's own programs get.
- **An app installed under one of our ids** is not told apart until T527's check at the app's start. No rule says
  "ours only" before that.
- **A client without a context** is a person's program. That is right for Files, Settings and a terminal, and wrong
  for an app that reached the ordinary socket. Section 4 closes those ways.
- **A connection is no proof that the app is alive.** Flatpak leaves its socket's file behind, and a person's program may
  connect there: it then has less than it had.

A missing, overlong or malformed id (anything but printable ASCII with no space) is no id, and the client is still an app. The protocol's code is ours: the library's
takes the connections itself, and all of ours are taken by one source. An app's share of connections, and what its
buffers hold, count for all its processes and sandboxes together, by the sandbox's name and the app's id. A person's
program can claim an app's id and use its share up: it is in no sandbox, and can do worse.

## 2. The table of globals

One list in one file (`src/globals.rs`): each global and its rule. It is asked when a client is told of the globals and
again at the bind, so a hidden global cannot be bound by guessing its number. A global that is not listed goes to the
shell only. The list is asked in the one place every global passes, so it does not matter which of them Smithay takes a
filter for.

| Global | Offered today | Who ruled for apps |
| --- | --- | --- |
| `wl_compositor`, `wl_subcompositor`, `wl_shm`, `xdg_wm_base`, `wl_seat` | to all | the owner, D190 ("Wayland is given"), as this page reads it: no window without them |
| `zwp_linux_dmabuf_v1` | to all | the owner, D190: the graphics card |
| `rouge_material_manager_v1` | to all | the owner, T609 |
| `xdg_activation_v1` | to all | the owner, T511: every app may ask, under the rule of the person's last press (`docs/activation.md`) |
| `zwlr_layer_shell_v1`, `rouge_painter_manager_v1` | to the shell | the coordinator: never to apps |
| `wl_data_device_manager` (clipboard, drag and drop) | to all | asked back by the owner: a task of its own (1) |
| `ext_data_control_manager_v1` (what is copied, with no window) | to all but apps | nobody: not offered to them (T1008) |
| `zwp_primary_selection_device_manager_v1` | not made | the owner, T609: "No." (2) |
| `zwp_pointer_gestures_v1` | to all | the owner, T609 (3) |
| `wp_presentation` | to all | the owner, T609 (4) |
| `wl_output`, `zxdg_output_manager_v1` | to all | the owner, T609 (5) |
| `wp_fractional_scale_manager_v1`, `wp_viewporter`, `wp_cursor_shape_manager_v1` | to all | the owner, T609 (6) |
| `zxdg_decoration_manager_v1`, `org_kde_kwin_server_decoration_manager` | to all | the owner, T609 (6) |
| `rouge_window_shape_manager_v1` | to all | the owner, T609 (6) |
| `wp_security_context_manager_v1` | to all but apps | the protocol |

Nothing that reads the screen, injects input, manages outputs or locks the session is offered to anyone. The rule "the
person's yes" waits for the permission dialog (D143). A client gets the list once, so a yes would count from the
app's next start.

**What the owner was asked** (D184), and answered on 2026-12-23. May every app, with nobody told:

1. read what was last copied, while its window has the keyboard?
2. read text that is only selected, never copied (the middle-click paste)?
3. know that one or two fingers rest on the touchpad, while the pointer is over it (it stops a glide)?
4. know exactly when its frames reached the screen (video players use it), under section 3?
5. know the screen's size in millimeters, resolution, scale and connector? (The make and model say "Unknown".)
6. choose its own window's cursor, frame and corner shape, and draw at the screen's exact scale?

The answers: (1) asked back, how a paste works on Linux, and goes on as a task of its own; (2) no; (3), (4) and (5) yes;
(6) yes, a cursor of an app's own as little as possible.

## 3. Frame times must not tell how long a blur took

| An app is told, today | When | Does a blur's length show? |
| --- | --- | --- |
| the frame callback | right after the draw (before this change), stamped with that moment | **Yes.** CPU painter: all of it (T530 measured 3 ms at scale 1, 15 at 2). Graphics card: the time to send the commands, or the whole frame where the driver has no usable fence |
| the presentation time | the hardware's time of the refresh | only as a whole refresh missed |
| the same, if the hardware gives none | when we handle the event | **Yes** |

What changes:

1. **Callbacks go out when the pass begins,** before anything of it is composed, to the surfaces the last frame showed
   and to those that never had one.
2. **A surface that a frame uncovers** gets its callback one refresh after the pass began.
3. **A missing hardware time** is the time the pass began, never "now". The headless screen does the same.

It changes the pacing of every app, ours included. The figures before and after are in the README ("When a client may draw
again"): an app that needs more than the compositor leaves of a refresh misses far fewer, and one that draws all the
time and fast sees a press later by what the compositor's drawing takes.

What stays, accepted by the kit coordinator:

- **A refresh missed because of a blur** shows to every app. T530's limits bound it.
- **Any reply.** The compositor is one thread: while the CPU painter blurs, replies wait, and an app can time them.

Both tell when something behind changed and how large the area was, which is what the owner accepted. They do not tell
what is there: the CPU blur's own loops do the same work whatever the pixels are. For a graphics card that is not known.
It would have to be measured on real hardware: one blur's time over flat, busy and noisy pictures of the same size, on
each maker's card.

## 4. The task for area `os`

> **Image: an app reaches the compositor through its sandbox's context, and in no other way**
>
> Flatpak 1.18.6 uses the protocol by itself: it passes `org.flatpak`, the app's id and the instance's. Our build has
> it on. Both were read, not seen running. If the compositor does not offer it, Flatpak silently gives the app the
> ordinary socket. If the set-up fails, the app gets no display.
>
> - [ ] In the image, `flatpak run` and the Flatpak portal's sub-sandbox each give a client with the app's id.
> - [ ] The ceiling refuses `inherit-wayland-socket`, which can hand on a connection with no context.
> - [ ] No file permission the ceiling allows reaches the ordinary socket.
> - [ ] What an app is offered equals the table (T611).
> - [ ] T527's check at the app's start is in before any "ours only" rule.
> - [ ] A dev container given the display (spec 05) gets a context. Proposed by the OS coordinator, not decided: the name
>   `com.rougeos.DevEnvironment`, with the environment's name as the app's id.

Each X11 app's own X server (D196) must connect with that app's context: part of the X11 work.

## 5. The checks

The stand-in sandbox is a mode of the check's client (`examples/probe-client.rs`): it makes a context and starts a second
client in it. Headless, both renderers, each check seen to fail first.

1. The app is known by its sandbox's id while its window claims another, also after the context's maker has gone. Once
   the sandbox closes its end, no new connection is taken.
2. What a shell piece, an app and a person's program are offered each equals the table. A global not listed fails.
3. An app that binds a hidden global by its number is refused. An app is not offered the manager.
4. No id, an overlong one, control characters: still an app, with no id, escaped in the log.
5. Connections until the file descriptors run out: the compositor goes on, on both sockets.
6. With every frame made to take 40 ms, a callback comes when the pass begins and the presentation time is of then, also
   for a surface shown for the first time.
