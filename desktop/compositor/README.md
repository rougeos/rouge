# rouge-compositor

Rouge's Wayland compositor, on [Smithay](https://github.com/Smithay/smithay). This is its first
stage (task T236): one output and the windows of our own apps, run as the session's one
compositor, by `rouge-session@USER.service` ([spec 34](../../specs/34-session.md) sections 2 and 3).
The plan it follows is section 4 of [kit/docs/on-our-image.md](../../kit/docs/on-our-image.md);
the earlier proof it reuses is spec 02 section 10.1 (branches `spike/compositor` and
`spike/compositor-gpu`).

It is its own Cargo workspace with its own lock file. It is not a member of `kit/`'s workspace and
shares no build with the renderer.

## What it does

- **Two backends.**
  - The screen (the default) takes the seat from logind through libseat's logind backend (it sets
    `LIBSEAT_BACKEND=logind` itself when nothing else is set; there is no seatd). It finds the seat
    by the session's `XDG_SESSION_ID`, and opens no device itself.
  - It drives the first card with a connected connector, and the first connected connector on
    that card at its preferred mode.
  - When that card is taken away (the firmware's framebuffer, when the real driver arrives late), it
    ends with an error that names the card, exit 1, and its unit starts it again on the card there
    is then. It does not go over to another card while it runs. A start that finds no card at all
    waits 10 s at most for one (T1511; the trial: `test/handover/handover-trial.py --gone`, on a
    virtual card).
  - Frames are driven by page flips. A frame is drawn only when something changed (a commit, the
    pointer, a window moved), so an idle desktop draws nothing and does not wake.
  - Input comes from libinput: keyboard, pointer and scroll. Key repeat is the client's job; the
    seat tells clients the delay and rate (600 ms, 25 a second). Ctrl+Alt+F1 to F12 switch virtual
    terminals through logind. While a piece of the shell says `keys = system`, the system keys
    (volume, the screen's and the keyboard's light, the media keys) go to that piece's feed, not to
    a client, and the compositor repeats a held level itself at the same delay and rate (T555).
    While a piece has the launcher, Command-Space shows its panel and reaches no client (T972).
  - **The keyboard's layout** (T1774, `src/layout.rs`) is the person's own, else the computer's. The
    person's is `/run/rouge/keyboard/<uid>.json`, `{"layout":"ch","variant":"fr"}` (D421; the base
    system writes it, 4 KiB at most), read at the start and at each change. The computer's is
    `X11Layout` and `X11Variant` of the system's `org.freedesktop.locale1`, the first of each, compiled from `/usr/share/X11/xkb`
    alone, and followed as it changes. Model and options stay. Until the service has answered, the
    keymap of `XKB_DEFAULT_*` holds; when what it says cannot be used, the last one does, with one
    line in the log for each kind of trouble. A computer's keyboard that is taken back (an empty
    layout) is none here too. A keymap that the seat does not take is tried again at the next
    reading of a source. The person's folder is the only one watched once it is there, and one that
    cannot be watched is still read at the start (T1824). The check's `ROUGE_KEYBOARD_REFUSE`, with
    test input on, names a file while whose being there no keymap is taken. **It is asked only in a session's start**, which is
    `NOTIFY_SOCKET` set (a `Type=notify` unit): a unit that runs the compositor for the sign-in screen,
    the first-start setup or a session has to be one. The service's address is the system bus's
    (`DBUS_SYSTEM_BUS_ADDRESS` if set).
  - A pause of the session (a switch to another virtual terminal, a sleep) gives the screen and
    input back. A frame in flight is dropped with it. At the return (T443), the compositor takes
    the screen back, draws a whole frame at once, and then opens the input devices, which can take
    longer than many frames. It writes one line when the screen is taken back, which also says
    whether the kernel's state of the screen still matches ours (else the first frame sets the
    mode). Then one line once the first frame is on the screen, with the time since the return and
    the steps before it: the card taken, the frame queued, the input devices opened. A first frame
    whose page flip never completes is given up after a second ("page flip lost"), like any frame,
    and drawn again.
  - The login service says that a session is in front just before it gives the card back, and the
    card refuses what is asked of it in between. So the compositor first asks the card whether it is
    its own, every millisecond, for up to 200 ms. When a frame is refused all the same, the kernel's
    state is read again: the other session may have ended meanwhile, which turns the screen off, and
    only a full commit turns it on again (T1324).
  - Started behind another session (T1324), it gets ready there. It opens the card, makes its
    renderer, reads the connector and its mode, and says `READY=1` as usual. The output's buffers
    and the first test of its setting wait until the session comes to the front: a card may refuse
    them to a session that is behind. So do the input devices: one opened behind is dead. The
    scene is the picture of the output's first commit, so there is no black in between.
    - A setup that fails then is tried four times in 1.4 s. After that the compositor ends with the
      reason as its error, and exit 1.
    - Started in front, a card that refuses ends it at once. It waits only if the login service's
      record says that the session went behind meanwhile.
    - The check is a trial run by hand (`test/handover/handover-trial.py`): it needs two sessions
      and a card, which the headless check has not.
  - On a screen it starts locked, and the password is checked only in a session of our own sign-in: elsewhere
    give it `--start open` (below, "The lock").
  - Scrolling (D200, T369; `src/scroll.rs`): every scroll goes through one function, and a
    client is sent `wl_pointer.axis` in surface points. A finger's movement on a trackpad is
    multiplied by `gain * v / (v + v_half) * (1 + (top - 1) * v² / (v² + v_grow²))`, where `v`
    is the fingers' speed over the last 40 ms, in libinput's units a second (a trackpad reports
    about 10.5 of them a millimeter of travel, at every speed). The first part damps slow strokes
    (`v_half`: the speed given half the gain; 0, the gain at every speed). The second makes fast
    ones go further than the finger moved, as a flick does on macOS (T404): the factor grows
    toward `gain * top`, half of the growth at `v_grow`, squared so that it stays out of slow
    strokes; `top` 1 is no growth. The default is T404's curve, gain 1, `v_half` 130, `top` 2.5
    and `v_grow` 5000: a slow stroke (10 mm/s) gets 0.45 of the points libinput gives, an
    ordinary one (70 mm/s) 0.88, a brisk one (190 mm/s) 1.13 and a flick (480 mm/s) 1.71, toward
    2.5. The owner tried it on the laptop and found fast scrolling better (relayed, 2026-12-22:
    "Fast scrolling: yes better."); before it the default was linear, gain 1, `v_half` 0 and `top`
    1, the points libinput gives. A wheel's clicks, a continuous source and the stop at the end
    of a finger scroll are sent as they come. Change the values on a running session through the
    control socket (`set_scrolling`, below; the control socket must be on, as in the test image's
    session), for example back to linear:

    ```sh
    python3 -c 'import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.sendall(sys.argv[2].encode()+b"\n"); print(s.makefile().readline())' \
      "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control" '{"cmd":"set_scrolling","gain":1,"v_half":0,"top":1}'
    ```

    The values last until the compositor stops; `"gain":"default"` alone puts the default back.
    The slow end is still the owner's to settle by trial on the hardware (T369, T404).
  - One scroll distance in every app (T755, D222; `src/toolkit.rs`): each toolkit moves its content
    by its own multiple of what it is sent, so a finger's scroll is divided by that multiple, after
    the curve above. This is the one place that says which toolkit a client uses and its factor
    (measured in [docs/toolkits.md](docs/toolkits.md)):

    | The client's process has mapped | Is | Divided by |
    | --- | --- | --- |
    | `libgtk-4.so*` | GTK 4 | 2.5 |
    | `libgtk-3.so*` | GTK 3 | the window's height to the power 2/3, over 10; from 3.4 to 7.9 |
    | `libgtk-3.so*` and `libwx_gtk3*` | wxWidgets | the same, in steps of a quarter point |
    | `libQt6Widgets.so*`, with or without `libQt6Quick.so*` | Qt Widgets | 6 (a list, which moves by whole rows, then goes 15% less far) |
    | `libQt6Quick.so*` without Widgets | Qt Quick | 1 (it drops the first three frames of each stroke, so 100 points move it 88) |
    | `libxul.so` | Firefox | 4 |
    | `chrome_100_percent.pak` | Chromium, Electron | 12 |
    | `libqqc2desktopstyleplugin.so` (KDE's desktop style for Quick's controls) | Qt Quick in KDE's style | 1, with the wheel's angle beside the distance: 2 for each point (`axis_value120`) |
    | `libQt6WebEngineCore.so*` without that style | Qt's web pages | 6 |
    | both Qt libraries and `libQt6QuickControls2.so*` without the two above; `libcef.so` (our own web views); or none of these | unknown | 1: nothing is changed |

    - The mark is the file's name, never its folder or the app's name. A browser that also maps GTK
      is the browser.
    - KDE's style for widgets, Breeze, asks for Quick's library, so KDE's apps of widgets map both.
      Quick's controls tell a program written in QML from them. Some apps of widgets move their
      content by a multiple of their own: with the 6, Kate goes 0.7 of the distance, Dolphin 1.4,
      Okular and Gwenview twice it (4, 8, 12 and 13 times without).
    - KDE's scroll views in QML read the wheel's angle and bare lists the distance, so both are sent
      ([docs/toolkits.md](docs/toolkits.md), "Programs in QML"). Each stop to such a client follows
      eight frames of half a point, forward and back in turn, 16 ms apart in their stamps:
      without them a cut glide runs on by 800 points.
    - GTK 3 does not count beside `libdecor*` or `libSDL*`: libdecor maps it to draw a title bar for a
      program that draws its own content (SDL's do). That program is unknown.
      wxWidgets (`libwx_gtk3*`) maps SDL too, to play sounds, and its windows are GTK 3's (T1844). So does
      GIMP, whose image library (`libgegl-0*`) loads plugins that need SDL (T2091).
    - wxWidgets counts a scroll in whole 120ths of a wheel's click, 12 to a point, and drops what is left
      of one at each movement. A slow scroll moved its own widgets less far, or not at all. It gets
      whole steps of three of them, and the rest with the next (T1881;
      [docs/toolkits.md](docs/toolkits.md), "wxWidgets").
    - The steps are of the app's own points, also in a window shown at another size.
    - It is read from `/proc/PID/maps` once for a client, before its first window's first configure,
      on a thread of its own. The window waits for it 100 ms at most; later than that, the client is
      unknown for as long as it lives.
    - An app can only lie about itself, and only its own scrolling changes.
    - Touchpads only: a wheel's click and a continuous source are sent as they come, to every app.
    - What it does not cover: a program that draws its own scrolling in a toolkit's window (a
      terminal, an office suite) gets that toolkit's factor all the same. The factors were measured
      up and down, and are used across too. Qt 5 was not measured, so it is unknown.
    - `windows` on the control socket says each window's `toolkit`.
  - One glide in every app (T755, D222; `src/glide.rs`): our own apps glide by themselves after a
    flick, from the scroll and its stop. For an app of a toolkit in the table above, the compositor
    glides: after the lift it goes on sending the finger's scroll along the same curve as our apps'
    ([kit/docs/scrolling.md](../../kit/docs/scrolling.md), "As a native Mac list"), one step a
    refresh, and holds the stop back until the glide is over. An app of an unknown toolkit gets the
    stop at the lift, as before, and glides by its own rules or not at all.
    - The curve, its launch and which lifts glide are in `desktop/touchpad/glide`, plain arithmetic
      with no dependency, held to the framework's recorded cases.
    - To a toolkit, a stop while its content moves is a flick, and it glides on by itself. So how the
      stop comes depends on what ends the glide (measured, [docs/toolkits.md](docs/toolkits.md)):

    | What ends it | What the app gets |
    | --- | --- |
    | it ran out | the stop, at once |
    | two fingers put down on the touchpad | the stop at once, then the hold that says fingers rest there |
    | the pointer leaves the window, whatever moves it, or a grab takes it | the stop at once, then a hold of one finger for 100 ms |
    | a key that goes to the app, a button, a wheel | nothing more, so its content stands; the stop 300 ms after the last movement |
    | any of these in GTK 3, wxWidgets and Firefox, which the hold does not stop, or not always | the stop 300 ms after the last movement; none if the pointer left |

    - One finger that rests, or that moves the pointer over the same window, does not end it, nor do
      three, nor a mouse: as in our own apps.
    - A lift too slow to glide gets its stop 300 ms after the last movement too, or the toolkit might
      glide by rules of its own.
  - Fingers resting on a touchpad (T449; `src/scroll.rs`, `Holds`): libinput's hold gesture
    (fingers down without moving, which it reports about 40 ms after they land) is forwarded as
    the pointer-gestures protocol's hold (`zwp_pointer_gestures_v1`, version 3, Smithay's), begin
    with its finger count and end with its cancelled flag, to the pointer's focus. That is how an
    app stops a glide when fingers come down on the pad; our apps stop one for two fingers, not
    for one (`kit/docs/scrolling.md`).
    - Only holds of one or two fingers are forwarded. Three and more stay with the compositor,
      whose own gestures they are (T629).
    - Two fingers that spread, close or turn (T1025) are forwarded the same way, as the protocol's
      pinch: its begin, its changes (the scale since the begin, the turn and the travel since the
      last change) and its end, as libinput gives them. That is how an app zooms; our apps get it
      as `onZoom`. A pinch of three fingers or more is not forwarded, nor is any swipe.
    - One gesture at a time, a hold or a pinch: a client gets a begin, then exactly one end for it.
      Smithay keeps each client's gestures paired as the focus moves (a cancel when the pointer
      leaves the surface, and no change and no end with no begin), so a pinch never goes on in
      another window. The compositor keeps which touchpad's gesture is in progress, and the
      latest begin wins: any begin, from that touchpad or another, ends the gesture in progress
      (cancelled) and starts its own, so nothing waits on an end that never comes. A change and an
      end are forwarded only from the touchpad whose gesture is in progress. That gesture also ends
      cancelled when a grab starts (a move, a resize, a menu, a drag), when its touchpad goes
      away and when the session is paused; what the touchpad still says of it is dropped.
    - While a client's menu holds the pointer, a begin is not forwarded if the pointer's focus is
      another client's surface: a menu opened from the keyboard keeps the focus where the pointer
      rested, until it moves. Over the menu's own client, holds go on, so a long menu that glides
      still stops under resting fingers.
  - Touchpads (T370; `src/touchpad.rs`): tap to click, tap and drag, natural scrolling and
    disable while typing are applied through libinput to every touchpad (a device libinput can
    tap on): at start, and to one plugged in later with the values in force then. By default
    tap to click, natural scrolling and disable while typing are on and tap and drag is off, our
    choice for every touchpad whatever libinput's own default for it (the reasons are beside
    `Settings::DEFAULT`; a proposal, the owner's to settle). Tap to click is on because the owner
    asked for it. Tap and drag is off because with it on every single tap waits for a possible
    second touch before its click: the owner found taps late on the laptop and better with it off
    (2026-12-21). Natural scrolling is on because our apps' scrolling is designed for it, and
    disable while typing against a palm on the pad. Tap and drag is off whenever tap to click
    is. Change them on a running session through the control
    socket (`set_touchpad`, below), the same way as `set_scrolling`, for example
    `{"cmd":"set_touchpad","tap_to_click":false}`. Today they are forgotten when the session
    ends and every session starts from the defaults; keeping a person's choice comes with the
    Settings app (T372).
  - `--headless` is an output with no screen, drawn into a buffer of its own, paced at 60 Hz. It
    is for checks.
- **Drawing.** OpenGL ES through EGL on a GPU. When the only EGL device is a software one (a VM),
  or there is none, it draws with pixman (see "Software rendering" below); that is its own
  decision, from the device it is given, and the session passes no flag for it. On the screen,
  OpenGL ES draws into GBM buffers and pixman into dumb buffers (linear by definition: a plane
  that names no modifiers, as virtio-gpu's, makes GBM allocate with an implicit one, which pixman
  cannot map). linux-dmabuf (version 4, with default feedback naming the render node) is offered
  only on a GPU with a render node, headless too (without it a client's window is drawn in software
  on a machine that has a card); on software paths clients get shared memory only, because the
  proof found Mesa crashing when dmabuf is offered on llvmpipe.
- **Display scale** (T292; [the proposal](docs/proposals/display-scale.md), D205, D208; in
  `src/scale.rs`). The output has a scale: device pixels a point.
  - The default comes from the screen's density (D208): the step whose points per inch are nearest
    to about 125 on a laptop's own panel (eDP, LVDS, DSI) and about 110 on any other screen. The
    physical size is the connector's, which the kernel reads from the EDID. The steps are 1, 2
    and 3 for now; the quarter steps come with the scales between 1 and 2 (stage 2).
  - With no physical size (a projector, a VM, an EDID that gives only an aspect ratio), or one that
    cannot be a screen's (under 50 or over 700 pixels an inch, or width and height disagreeing on
    the density by more than a sixth), the default is 1. The log says what the default was made
    from, and so does the control socket's `scale`.
  - `--scale F` sets it at start, `--scale auto` (the default) takes the default. The control
    socket's `set_scale` changes it at run time (below).
  - A scale below 1 that would make the output larger than 8192 points a side (or the renderer's
    largest texture, if lower) is refused: by `set_scale`, with the reason, and at the start (the
    scale is then 1, and the log says why). At 0.25 a 4K screen would be 15360x8640 points, and a
    maximized window that draws at 1 would ask for a buffer of half a gigabyte. A scale of 1 or
    more is never refused for this: the output is then no larger in points than in pixels.
  - What a client sees: `wl_output.scale` (the next whole number) and xdg-output's size in points;
    each surface's `wl_surface.preferred_buffer_scale` (wl_compositor is offered at version 6 for
    it; the next whole number) and `wp_fractional_scale_v1`'s preferred scale (the exact scale, in
    120ths), from the surface's creation and at each commit; toplevels' bounds, configure sizes of
    maximized and fullscreen windows and layer surfaces' sizes in points. A surface that becomes
    the cursor, or a drag's icon, is told when it does. At a change of scale every surface with a
    role is told (windows shown or waiting, their subsurfaces, layer surfaces, the cursor's surface,
    a drag's icon); one with no role yet is told at its next commit.
  - The output's size in points is its pixels divided by the scale, rounded up (Smithay's space):
    1920 at 361/120 is 639 points, so a fullscreen window reaches the right and bottom edges in both
    ways. Smithay's layer map rounds the same size to the nearest (638), so a layer anchored to all
    edges leaves a strip of 1 to 3 pixels at the right at such a scale; to fix with the layer map, not
    here (the check prints it).
  - A buffer drawn at a lower scale than the output's is enlarged by the compositor: by repeating
    its pixels when every surface shown is enlarged by a whole number (each pixel becomes an exact
    block: sharp-edged, and nothing is gained by smoothing a pixel that maps to a whole block),
    else smoothed (linear): at a fractional scale, a buffer at 2 on a screen at 3, a viewport that
    enlarges (a video). The renderer takes one filter a frame at our pin, so it is chosen from the
    surfaces each pass draws, smoothed if any needs it: every window and layer with its
    subsurfaces and popups (a covered one too: the safe side), and a client's cursor only where it
    is drawn (in the output's pass, when ours is not drawn instead). A surface's enlargement is
    what it samples of its buffer (a viewport's source) against the pixels it covers. When the
    choice changes, the output is drawn whole with no damage history (a buffer age of 0; on a
    screen, its buffers made again), and so is the shrink way's picture, so that no part kept from
    an earlier frame has the other filter's pixels. A buffer drawn for the exact scale (its buffer
    scale, or a viewport) is shown one for one. On pixman the outermost pixels of a smoothed one are
    drawn apart, each from the buffer's nearest: Smithay's painter reads clear outside a buffer, and
    they came out too dark (`RoundDraw::draw_to_ends`, T904).
  - Everything of our own follows: the frame's pieces are asked of the painter at the scale (so its
    1 pt line is the nearest whole number of device pixels, D205), the shadows, the hit regions
    and resize bands (in points), the built-in pointer (drawn at the next whole number), the
    pointer's position.
  - **Two ways for the scales between whole numbers**, to be compared on a real screen (D208 leaves
    the choice open). At a whole scale they are the same.
    - *Exact* (the default; the proposal's (d) with (e1)): every surface is told the exact scale
      (`wp_fractional_scale_v1`) and the scene is composed at it. A client that draws at it is shown
      one for one; one that knows only whole scales is told the next whole number and shrunk. Our
      frame's pieces are asked at the exact scale. A window's content is placed at its surface
      origin rounded to a pixel, and is as many pixels as its buffer (Smithay's rule). Every part of
      the window's frame (its bar's pieces, the line, its shadow, its corners, the cuts of its
      surfaces, its dark layer) and its popups are placed by one rule from that same pixel, each
      edge from its distance in points to the origin rounded half up (`frames::snap`), so the bar
      meets the content and its pieces meet each other, a popup meets the window where it does in
      points, and the window is the same picture wherever it sits (T352). A subsurface is placed by
      Smithay's own rule (its offset and its size rounded apart), which can leave its far edge a
      pixel off a part of the frame at a fractional scale. Two
      windows side by side may overlap by a pixel at 1.5 (never a gap), and overlap or leave a gap
      of a pixel at 1.25 and 1.75: a window's place is in whole points. Places held in device
      pixels would close that; they are not built on purpose until a feature places windows edge
      to edge (the proposal's 6.4, with a worked example).
    - *Shrink* (the macOS way, the proposal's (b1)): every surface is told the next whole number
      above the scale (2 for any scale between 1 and 2), the scene is composed at that number into a
      picture of its own (an OpenGL ES texture, or a pixman image over memory kept by the
      compositor), and that picture is drawn shrunk to the screen with the renderer's linear
      (bilinear) filter, one tap. The pointer is drawn after, at the screen's resolution (a client's
      cursor surface is told the screen's scale, not the whole number). The
      picture and its damage are kept between frames: a commit that changes nothing, or of a
      surface that is covered, draws nothing, and the picture is drawn into the screen only where
      it changed. Frame callbacks and presentation feedback go to the surfaces composed into it as
      in the exact way. Its size is the screen's in points (in whole 120ths, rounded up) times that
      number: at 2560x1600 and 1.6, 3200x2000 (26 MB); at 3840x2160 and 1.5, 5120x2880 (59 MB),
      each besides the screen's own buffers. What it costs in time is measured by the check's
      `scale_cost` (below), on the build machines' software renderers only. It applies only above
      1, and only while the picture is at most the renderer's largest texture (OpenGL ES's
      `GL_MAX_TEXTURE_SIZE`) and 16384 pixels a side, and `64 << 20` pixels (67,108,864, 256 MiB)
      in all: past that (an 8K screen at a scale just above 1) `set_scale` refuses the shrink way,
      and a start asking for it is drawn the exact way, the control socket's `scale` saying why
      (`way_note`). If the picture still cannot be made when drawing, the way becomes exact for real:
      every surface is told, `scale` says it and why, and nothing is tried again at each frame.
      Nothing a client sends changes that size; it depends on the screen and the scale.
    - `--scale-way exact|shrink` sets it at start; `set_scale` with `way` switches at run time,
      without a restart: every surface is told the scale it is now to draw at and the output is
      drawn again.
  - **Nudging** (D208, the proposal's (e1)): a step is moved to the nearest scale, in 120ths and
    within 8% of it, at which the screen is a whole number of points each way (on 2560x1600: 1.5
    becomes 1.6, 1600x1000 points; 1.25 stays, 2048x1280). The control socket's `scale` lists the
    25% steps from 1 to 3 nudged for the screen (`steps`); `set_scale` nudges when asked
    (`"nudge": true`). The default is picked among whole steps for now (an interim choice, kit
    coordinator, 2026-12-21): the nudged quarter steps of D208 become its candidates once the owner
    has compared the exact way and the shrink way on a real panel. So a 13-inch 2560x1600 panel
    starts at 2.
  - A change at run time is whole before the next frame, so no frame mixes scales, in this order:
    a move or resize held by the pointer ends, and popups are dismissed (each would otherwise be
    configured again at every change); the output's scale; every surface told its scale, before
    any configure; the cursor; layer surfaces laid out again; toplevels' bounds, then maximized and
    fullscreen windows fitted again (one configure each); the other windows placed again from
    their homes (next item), all kept in reach; the pointer kept on the same device pixel (inside
    the output's far edges); the output drawn again in full. A client's last buffer is shown at
    its own scale until it draws a new one, so nothing goes blank. The cascade keeps each window
    inside the usable area while it fits, at a fresh start too.
  - **Windows after a change** (T361, T956). A window's *home* is the place and size it had before a
    change first fitted it, with the usable area it was in; a maximized or fullscreen window's
    home is its saved place, not the output. At each change a window is fitted from its home, not
    from what the last change left: each side keeps the home's length if that fits the place
    area, else it is the area's less 8 points at each end, but never less than the smallest size
    its client said it takes (a new window's rule, T299, T956), and the
    compositor asks the window for that size when it is not the one it has (in the change's one
    configure, with the bounds, which are then never less than that size: told less, an app that
    keeps within its bounds would shrink at the next configure that asks for no size). It is placed where a fresh start would place a window of the
    home's size if nobody has moved or resized it since it was placed (its step in the cascade is
    kept while it does not fit, so that it goes back to it); else at the home's place, at the same
    fraction of the room around it. Then it lies whole in the usable area, its bar included, or,
    on a side whose smallest length is longer than the area, starts at the area's start, so that its
    title bar is in reach (T956); a window the person had hung over an edge is brought inside too,
    and is back over it when the area it was in is back. So a window
    fitted at 1.5 is back at its place and size at 1, and of a window of which only one side
    fits, that side is back. A window taken out of a mode goes to its home fitted the same way.
    The home goes when the person moves or resizes the window (where they put it is its place from
    then on), when it is unmapped, and when its client takes a size of its own: once the size asked
    is acknowledged, a size that is not, on each side, between the one asked and the one it had
    (a client that cannot shrink as far still counts as following). A usable area that changes
    for another reason (a reserving piece of the shell that comes or goes) leaves the homes as they
    are; when it changes, a window nobody has moved or resized that is no longer inside it (its
    bar included) is placed again, once, by the same rule: the cascade from its home's size if
    that fits (moved in, its size kept, no configure), else the fitted size at the area's top left
    (one configure). That is what brings the first windows above a strip whose zone comes after
    READY was sent at the bound (seen on a laptop's cold start, the strip's first frame at 5.5 s).
    A window the person moved stays where they put it, even behind the strip (whether it should
    move too is the owner's question), and a window still inside gets nothing. Nothing moves back
    when a zone shrinks or goes.
- **GTK's apps drawn smaller** (T761, decision D235; `src/app_scale.rs`; what the trial showed is in
  [the report](../docs/proposals/gtk-three-quarters.md)): F, three quarters, of their size.
  - Which: those whose toolkit is GTK 4 or GTK 3, wxWidgets with it (T755's answer), if the session's
    switch names that version, the file `rouge-gtk-style` in `XDG_RUNTIME_DIR`. It is there once these
    apps' text was raised for it ([gtk-style.md](../portal/docs/gtk-style.md)). No switch: nothing is
    scaled, as now.
  - The app keeps its own points: it opens at the size it wants and is told a scale of F times the
    screen's. Its window is that many times smaller in ours. A buffer drawn at the scale told covers
    its pixels one for one, so an app that draws at any scale (GTK 4) is as sharp as by itself. One
    that knows whole scales only (GTK 3) is shrunk, smoothed.
  - F is moved to the nearest the protocol can say, in 120ths of a scale: at 1.25, 0.75 is told and
    drawn as 113/150.
  - All of it is converted at the window's edge: sizes asked and answered, the least and largest
    size, bounds, the geometry, popups' places and the area they are kept in, the pointer, scroll
    distances (a wheel's steps are left as they are) and gestures. Inside the compositor a window is
    in our points as any other. Smithay's client scale (`set_client_scale`) is not used: it leaves
    out xdg-shell and the fractional scale, and rounds a surface to whole points of ours.
  - The factor belongs to the client: every window and popup of its connection has it. It is set when
    its toolkit is known, before the first configure, and by the switch as it was when it connected.
    An app whose toolkit is known too late is not scaled.
  - Filling windows (maximized, fullscreen) are asked for a size rounded up; what is over, less
    than a point, is cut at the area's edge.
  - `windows` on the control socket gives `factor`, and `own`: the size in the app's points.
  - Not done: a touch screen and text input (the compositor has neither yet; each needs its places
    converted with the factor, at the same edge), pointer constraints (not offered), the corners of
    a scaled window with a server frame on the software renderer (not looked at since they are cut
    another way there, T563).
- **The hand-over from the start-up picture** ([spec 35](../../specs/35-early-picture.md)
  section 3). The DRM device is opened without resetting its connectors
  (`DrmDevice::new(fd, false)`). The connector keeps the CRTC already driving it. Nothing is
  committed before the first frame, which is drawn in full: today, the wallpaper. The
  pixel-identical first frame and the fade are a later stage.
- **Protocols**: compositor, subcompositor, shm, xdg-shell (toplevels, and popups with grabs),
  seat (keyboard, pointer), data device, viewporter, fractional scale,
  presentation time, cursor-shape and xdg-decoration, plus xdg-output; layer-shell for the
  shell's processes only (below, and "Security notes").
  - There is no primary selection (the owner, T609): text that is only selected is given to no
    app, so a middle click does not paste it. Nor is there a data-control protocol, which would
    give a client what is copied without its window having the keyboard. What is copied is given
    right after a press ("Security notes", T781).
  - xdg-decoration answers client-side unless a client asks for server side: then it gets our
    frame (below, "Server frames"). A client that asks client side, or never binds it, draws its
    own. Smithay at our pin sends the decoration's configure only
    when the mode changes, so a second request for server side gets the toplevel's configure alone.
  - KDE's older server-decoration protocol (`org_kde_kwin_server_decoration`, Smithay's), whose
    default mode is server: GTK 3 asks for a server frame only through it (with `GTK_CSD=0`). A
    window that asks for server side through it gets exactly the frame of xdg-decoration; one that
    asks for client side, or releases it, draws its own. Tried with zenity on our image: the frame,
    its shadow and its corners, GTK drawing only the content.
  - Presentation time reports the page flip's time from the kernel (vsync, hardware clock); on the
    headless output it reports the time the frame was drawn.
  - A popup's grab is given only for the client's own recent key press or click (GTK names a
    key's release: it counts while its press does; a button's release never), on a popup
    whose root is shown; a refused grab dismisses the popup (`popup_done`).
  - A window's popup is kept within the usable area, the output less what the shell's pieces
    reserve (the bar, a dock), as windows are placed: a menu that would reach under the bar
    slides or flips off it, by the popup's own positioner rules, as a menu does on macOS. A
    layer surface's popup (the bar's own menus) is kept within the whole output (T535).
- **The wallpaper** (T810; `src/wallpaper.rs`): the compositor draws it itself, under everything,
  from the first frame. No program runs to show it (the one that did took about 183 MB).
  - **What it shows** today is the desktop's gradient: `#3d4a5c` at the top left, `#5b4a6b` on the
    line through the two other corners and `#8a6a52` at the bottom right, mixed in sRGB. These are
    the colors and the rule of the program it replaces (`kit/apps/shell-background`), which the
    check compares. A chosen picture is the task's second part.
  - **How it is drawn**: one opaque picture at exactly the pixels the scene is composed in, so it
    is copied and never scaled. It is made at the first frame, and again only when that size
    changes: another mode, or the shrink way turned on or off or at another whole scale. An exact
    change of scale keeps it.
  - **Memory**: one copy, the renderer's (the card's on OpenGL ES, pixman's own there): 4 bytes a
    pixel, 16 MB at 2560x1600. The shrink way composes at the next whole scale, so its copy is
    larger: 29 MB there at 1.5.
  - **In the scene** it is the lowest thing: a window's material blurs it like anything else
    behind it, the rounded corners are over it, and a full-screen window hides it. A piece on the
    background layer that covers the display hides it too, so an older image's background program
    still works over it, and shows the same picture.
  - **Its color** is the mean of the whole picture, averaged in light (`#5f5064` for the
    gradient). The compositor keeps it for the tint of windows (T816); no client is told it. The
    control socket's `wallpaper` says it, where that socket is on.
  - `--wallpaper none` shows the plain color instead (`BG`): it is for checks that read a color
    behind windows.
- **The desktop's rounded corners** (task T431; `src/corners.rs`; the canvas's look in
  `kit/docs/screen-corners.md`). Off by default: with the radius at 0 nothing of it is in the
  scene, and the picture is the one without it, byte for byte. When on:
  - **The area** they round is the output less the space reserved at its top edge (the bar), with
    the output's own sides and bottom: a strip or a dock at the bottom is inside it and cut by its
    bottom corners. With nothing reserved at the top, the area is the whole output, so they can be
    tried before there is a bar. Its end edge can be moved in (below).
  - **The curve** is the design's continuous corner, the same function as a window's (the shader
    of `render.rs`, `sd_continuous`; a unit check holds the two together), at the radius in the
    output's pixels, at any scale and either way of drawing it, on both renderers.
  - **How they are drawn**: one small picture a round corner (a square of 1.25 times the radius
    and a pixel), black with an alpha of one less the curve's coverage, over the scene. On what is
    under it, that is the picture a cut gives, on pixman and OpenGL ES alike. The pictures are
    made once for a radius and a scale, and kept: they are drawn again only where something under
    them changed, and are moved with the area. Turning them on or off draws the output once in full
    (every element below them moves in the scene's order); frames after that are not whole ones.
  - **Where in the scene**: above the windows, their shadows, the background and bottom layers
    and the top layer's other surfaces; under the top layer's surfaces that reserve the top edge
    (the bar, with its menus), the overlay layer and the pointer. A full-screen front window is
    drawn whole, with no corners (`drawn` false). So is the lock's cover.
  - **Input is unchanged** by a corner: a press in its black reaches what is under it.
  - **Set on a running session** through the control socket (`set_desktop_corners`, below): the
    radius in points (0 to 64; 0 or `"default"` is off) and `"all"` four corners or the `"top"`
    two. There is no session configuration for it yet: its home is the desktop's settings when
    they exist, read here as the touchpad's and the scrolling's will be.
  - **In pictures**: the control socket's `picture` has them (the checks need them there). A
    person's screenshot should not, when there is a way for a person to take one; not built.
  - **Known limits, accepted for now**: a window's menu or popup that opens under a corner is cut
    like its window. In the shrink way on pixman the picture's right and bottom edges land up to
    a pixel and a half from where OpenGL ES puts them (seen by the check, with or without the
    corners; not traced).
- **The desktop's end edge** (T1731; `src/edge.rs`; why it is so is in
  `kit/docs/proposals/notifications-and-controls.md`, section 7): the desktop's program may have the end
  edge of that area moved in, to have a surface of its own beside it, and gives it back. `end` is the
  right side today, whatever the language; a language that is written from the right will want the other,
  and nothing is built for it.
  - **Nothing on the desktop changes**: windows, wallpaper and dock keep their places and sizes, and are
    seen as far as the edge. No window is told, resized or drawn anew. Beside the edge it is black, with
    the surface over it. It is on the main screen; the others have no part in it.
  - **The surface** is the one whose namespace the piece's file gives (`area`), made by that piece's
    process that runs now. Another client's of that name is an ordinary one. A second one of the process
    takes the first one's place, which is told `closed`. It lies at the screen's end, under the bar down
    to the bottom, whatever edges and output it asks for, as wide as it asks to be, half the screen at
    most. It has that place, its size, its scale and its frames also while the edge is away, but is not
    seen, not under the pointer and not given the keyboard then, and a popup of its is over at once.
  - **The movement** is the standard Move, 0.4 s in and 0.3 s back, a step a refresh of the screen's.
    Turned round on its way it goes on from the place and the speed it has. The surface does not move:
    the edge uncovers it, at its full size from the first frame. With reduced motion the edge is there at
    once.
  - **The lines** are on the piece's feed. It says `{"area":"in","end":392}`, the points from the screen's
    end (half the screen at most), and `{"area":"back"}`. Its state line carries
    `"area":{"end":392,"backs":2}`: where the edge is or goes, 0 for away, and how many asks are over.
    While it is away, `"why"` says why the last one is: `asked`, `press`, `desktop`, `keyboard`,
    `lock`, `fullScreen`, `surface` or `screen`. A state is never dropped, and the latest replaces one not yet
    sent. An ask that came to nothing is seen in that `backs` went up and no line had the edge in before.
  - **An ask waits** until the surface has a picture, asks for the keyboard exclusively and is on the top
    or the overlay layer. A press takes back one that waits, and does what it does.
  - **A press** beside the edge reaches the surface, or nothing where the surface is not. One on the
    desktop or on another screen gives the edge back and does nothing else, as with a menu. The bar, the
    overlay layer and their menus are reached as ever, and so are the surface's own, which are seen whole,
    also over the desktop. Moving and scrolling over the desktop reach the windows as before.
  - **The keyboard** is the surface's while the edge is in, but for a menu of the bar's while it is open.
    Then it goes back to the window that had it, and to nobody if nobody had it. An app's open menu closes
    as the edge goes in; the program's own are the program's to close.
  - **What gives it back** besides the program and a press: a surface that takes the keyboard exclusively,
    the launcher at its key among them (`keyboard`); the lock and the main screen that goes, both at once;
    a window over the whole screen, at once; the surface, when it goes or is not ready any more, and the
    program that ends or is not heard any more (`surface`). While one of the first four lasts, an ask is
    over at once. The volume and the other system keys leave the edge as it is. It never waits for the
    program: one that hangs is seen until a press on the desktop, and no longer.
  - **What it costs**: a frame draws what lies between the old edge and the new, and the corners. What
    is beside the edge is in the scene all the time and says of itself which part is seen, so that
    nothing in front of the windows comes, goes or hides them (`docs/proposals/frame-cost.md`).
  - **Known limit**: a material of the surface's is not drawn. Behind it is black.
- **The focused window, for the shell's pieces** (T431; `src/feed.rs`): a menu bar learns which
  app is in front, its app id and its title, from a descriptor only the pieces that ask for it get
  (`feed = yes`; `ROUGE_SHELL_FEED`, lines of JSON; who can read it and what it says are in
  "Security notes").
- **The lock** (T1360; `src/lock.rs`, `docs/proposals/lock-and-sign-in.md`). Whether the screen is locked is a
  state of the compositor and of nobody else: open, locking (1.2 s), locked, opening (1 s).
  - **It holds from the order on**, not from the end of the move. No client gets a key, the pointer or a
    gesture (but the program that draws the locked screen, below, the pointer). Each one's keyboard and pointer are taken, its menu is closed, its drag is cancelled, the move or
    resize of a window ends, and no activation token from before opens anything.
  - **A key or a button that is down** as it locks, or is pressed under the lock, is nobody's from then on, also
    when it is let go after it. Of a modifier the window is told that it is up.
  - **The keyboard comes back** as the lock opens, to the window that had it, or to the layer surface that asks
    for it. What opened meanwhile is under the windows that were there, without it.
  - **What still works**: the keys of the system (volume, brightness) and Ctrl+Alt+F1 to F12.
  - **The cover** is a plain color, a padlock and the password's field, drawn by the compositor. It comes and goes on the
    compositor's own clock, whatever the clients do. While locked the desktop is not drawn at all, so nothing
    of it can be seen through anything, and no frame is drawn while nothing changes.
  - **"Locked" is said** (the log's line, `shown` in `lock_state`) once a frame with the cover alone was on the
    screen.
  - **Every start on a screen is a locked one**, after a crash too, but for one with a permission to open.
    That is the file `permit` in the folder `$CREDENTIALS_DIRECTORY`: the word `none`, or one decimal number,
    the microseconds of `CLOCK_BOOTTIME` until which it is good.
    - It is read once, at the start, and used the first time that the session comes to the front.
    - An order to lock and a sleep end it. One that is more than 60 s ahead, or is neither, is left aside with a
      line in the log.
    - What the compositor starts does not get the variable.
  - **A person locks it** with Control-Command-Q (Ctrl+Super+Q; `is_key` in `src/lock.rs`, with any keyboard
    layout: where no key types q without a modifier, it is the key where the American layout has it,
    `latin_letter` in `src/layout.rs`), or from the menu of
    the piece whose file says `may_lock = yes` ("Security notes"). The order is taken only while the password can
    be checked. Else nothing could open the screen again: it stays open, and the log says why. Under the lock it does
    nothing: it ends no check. A sleep and another session in front ask nobody.
  - **Before a sleep** (T2204; `src/login.rs`, `Comp::sleep_coming`) it is locked at once, with no move. The
    compositor holds a "delay" line on sleep at the login service all the time, and lets it go once every lit screen
    has shown the cover alone (at once with no screen lit, or with another session in front), after 2 s at the most.
    Past that limit the state is locked all the same: only the cover is drawn, and until the screen takes a frame an
    old picture may show at waking. With the line gone and the cover shown nothing is drawn, until the login service
    says that the machine is awake or a device is used, whichever comes first; who asked for a frame hears once a
    second that it may draw. A right password after a sleep opens once the next line is held, after 1 s at the most.
    A refused line is asked for again every 5 s.
    A session that started open (`--start open`) is locked by a sleep where the password can be checked then, and
    else stays open, with a line in the log.
  - **The menu's order needs a press on that piece**: the person's last one has to have gone there, and it gives one
    order. So a piece that orders again and again does not lock the screen each time it has opened. A press that no
    device made (a screen reader's action) does not count yet: such a person has the key.
  - **Not yet**: waits after wrong passwords (step 4 of the page), a lock program in the image (step 5: `kit/apps/lock`)
    and the moves of the approved look (step 9). Nothing writes the permission yet either (T1306). So until then the
    test session starts with `--start open`: an order or a sleep locks it, and the control socket opens it too.
  - **The program that draws the locked screen** (T2218; `src/lock_program.rs`, whose top has its line and its rules;
    `docs/proposals/lock-line.md`) is the piece whose file says `lock = yes`, one alone. Its surfaces are over the
    cover, and the lock needs nothing of it: where it is missing, dead, late (1 s) or put aside (Escape three times), the
    cover is seen from the next frame on, and the password is typed on.
    - It is told the lock's state and how many characters are typed, 13 at most, and never which. It has no keyboard and
      no word that opens the screen. Return and a menu's keys it gets only after a press on it, once for each, and
      while it is what is seen. A Return ends its menu, so at worst one is lost to it: the next is the password's.
    - What it may not say ends it, as a window of its does, and 5 s without an answer. It is started again as any piece.
    - Before a sleep, and before the screens go dark, its picture without the time has to be on the screen, or the
      cover, which it is after 0.3 s. Then what it drew before is not shown again afterwards: it has an old time on it.
    - It is offered fewer globals than any other piece (`OF_LOCK` in `src/globals.rs`).
  - **Several people signed in at once** (T1939, D252): designed, nothing of it built.
    [docs/proposals/several-people.md](docs/proposals/several-people.md) has the change from one to another, what a
    desktop behind may do and costs, and the pieces in order.
- **The password** (T1516; `src/password.rs`, `src/check.rs`; the page's sections 5 and 6). What is typed under the
  lock opens it, once the account service has said that it is right.
  - **Typing**: a dot for each character, 13 at most. Backspace takes the last one, Escape all, Return asks. In a session of
    class `greeter` (`XDG_SESSION_CLASS`, read once at the start) there is no field until there has been a check once: the
    padlock stands alone and what is typed is not kept. Dead keys
    and Compose sequences give what the system's own table says for the session's language, or `en_US.UTF-8`'s where
    it has none for that. A file of the person's own (`~/.XCompose`) does not count here, as the sign-in screen cannot
    read it. What is typed and then left alone goes after 60 s. It is 1,024 bytes long at most: a character with no
    room is not taken.
  - **Where it is**: in one block of memory, made at the start, which is never moved, is locked in memory, is in no
    core dump and is empty in a child process. It is sent from there, in one piece, and is zeroed at once. So it is at
    Escape, at a sleep, with another session in front, as the lock opens, at the end, and in a panic of the thread that types. It
    is in no log, on no feed and in no answer of the control socket. Its length is told to the program that
    draws the locked screen alone, 13 at most. (In a build for the tests, whoever may ask the control socket can count
    it: `told` of `lock_state` goes up with each character. No other build has that socket.)
  - **The compositor's memory is shut on a screen** (`shut_memory` in `src/main.rs`: `PR_SET_DUMPABLE` 0): no other
    process of the person may read it or attach to it, as the libraries that a key passes through zero nothing.
    **It leaves no core dump there either**, and a debugger, a profiler and a count of its memory (`smaps`) need
    root. Without a screen it stays open.
  - **The check**: a connection to `/run/rouge/accounts-check`, opened at the start and kept
    ([spec 26](../../specs/26-account-service.md), 18.4). There is a check once the service has said
    `{"answer":"ready"}` on it. A lost connection is opened again after 1 s, then after twice as long each time, up
    to 60 s, and at once at a Return.
  - **The signs** in the field: a clock while it is checked, and where the service asks for a later try; a cross
    for a wrong one; an exclamation mark where it cannot be checked now, and after a check whose connection was lost,
    until the next key. While it is checked only Escape is taken.
  - **An answer counts for the check that runs, and for no other.** Escape, a sleep, another session in front, and
    45 s without an answer end a check: its connection is closed and the next one is opened, so what the service still
    says of it goes nowhere.
- **Nobody at the screen** (T2205; `src/unused.rs`). The person's time is `lockAfter` in
  `~/config/desktop/screen.json` (30 to 86400 seconds, or `"never"`; not there, and anything else, is
  600), followed while the compositor runs.
  - 15 s before it the screens dim to half, in 1 s (at once with reduced motion). The first touch takes
    the dim away and goes where it was meant.
  - At the time the screen locks and goes dark. Where the password cannot be checked it goes dark and
    stays open. An app that keeps the screen on (below) holds the dim and the lock.
  - A locked screen, however it was locked, goes dark one minute after the last input.
  - **Dark** is each screen's CRTC inactive, with its mode, connector and picture kept, once the cover
    is what is on it, or the lock program's picture without the time. Nothing is drawn meanwhile. Making a CRTC inactive and active again was tried
    on one card with one HDMI screen (T2205).
  - **The first input on a dark screen only lights it**: a button or a touchpad's scroll or gesture
    reaches nobody, the pointer stays. A key reaches no app either; on a locked screen it is typed
    into the password's field. A lid, a new screen, a wake and the session's return light it too.
  - **Lit again** with a picture drawn then, in the commit that makes the CRTC active, so that none
    from before the dark is shown. All CRTCs go dark in one commit.
  - **A monitor that leaves the bus when dark** (DisplayPort) reads as a pulled cable: with more than
    one screen, today's code moves its windows to the main one. Not handled yet.
- **The shell's processes.** The desktop's own pieces (background, menu bar, dock, overlays,
  notifications, the launcher) are separate processes drawing layer-shell surfaces, so that none
  of them can take the compositor down. The compositor starts each one itself: `--shell
  <command line>`, repeatable, run by `/bin/sh -c 'exec <command line>'`.
  - Each gets a connection the compositor makes (a socket pair): the compositor keeps one end as
    that client's connection, marked as the shell's, and hands the other to the child as
    `WAYLAND_SOCKET`. The descriptor is made inheritable in that child only, after the fork, so
    no other process the compositor starts gets it. There is no path another process could open,
    and no pid, executable or name is checked: a client is the shell's because of how it
    connected.
  - The child gets the compositor's environment (the session's), plus `WAYLAND_SOCKET`, and
    `WAYLAND_DISPLAY` for anything it starts that is an ordinary client. Its signal mask is the
    default, and it gets SIGTERM if the compositor dies without its clean exit.
  - Its own children do not get the mark: the Wayland client library takes `WAYLAND_SOCKET` out
    of the environment and makes the descriptor close-on-exec when it connects. A shell process
    that starts something before it connects, or that makes the descriptor inheritable again,
    hands that child its connection; that cannot be prevented from the compositor's side, and is
    the shell process's responsibility.
  - A shell process that exits, is killed or cannot be started is started again after 100 ms. If
    it ends again it waits twice as long each time, 30 s at most, and is never given up (T809; an
    app's unit does the same, T693). Once it has run for a minute, its next end counts as a first.
    At the session's start, a piece that keeps ending holds `READY=1` to its 2 s bound: the bound
    is there for that.
    Each end is one log line, with how it ended, its last line of standard error and the wait.
    Exit status 69 (`EX_UNAVAILABLE`, as ours for "the seat cannot be taken") means "do not start
    me again" (a kit app that asked for a shell surface where none can be had): it is left stopped
    at once. Its standard error goes to the compositor's log a line at a time, at most 1000 a
    second, and it is read a part a turn: one that writes without end holds nothing up. The windows and the
    other shell processes are not touched at any step.
  - While a shell process is away, the exclusive zones of its layer surfaces are held: windows
    keep out of where its bar was, a window maximized in the gap fills only what is left, and
    nothing moves when it comes back. A held zone is released when a surface of the same
    namespace (kit's `ShellSurface` name: "menu-bar", "dock", ...) is back with an exclusive
    zone, or when the process is left stopped (then windows are laid out again, once). A surface
    its process destroys on purpose takes its zone with it at once.
  - On the compositor's clean exit, each gets SIGTERM, then SIGKILL after 1.5 s.
- **The shell's pieces from folders** (task T253; spec 02, "How the compositor learns its shell
  pieces"). Which shell processes to start is declared one file a piece, in two folders read at
  start, lowest first, both root's:

  | Folder | Whose | Written by |
  | --- | --- | --- |
  | `/usr/share/rouge/shell.d/` | the image's | the element that installs the piece (made at build time by kit's CLI from the app's `package.json`) |
  | `/etc/rouge/shell.d/` | the machine's | the machine's administrator |

  Nothing under the user's control is read: a user replacing a piece of the desktop is a later
  feature, through a setting the system mediates, not a folder.

  - A piece is a file `NAME.shell`. `NAME` is the piece's name: letters, digits and `-`, at most
    64, and by convention the shell surface's name (kit's `ShellSurface` `name`, the layer
    surface's namespace: `background`, `menu-bar`, `dock`), so that the logs name one thing one
    way. Files with another ending are not read.
  - A good file in the machine's folder replaces the image's file of the same name. A file that
    is empty (nothing but spaces, tabs and line ends) removes the piece of that name; the log
    says so when there was one. A bad file changes nothing: the image's good file of that name
    stays. A file of comments only is bad ("no `command`"): it does not remove.
  - The format: one `key = value` a line; blank lines and lines starting with `#` are ignored;
    UTF-8, at most 4 KiB. Blanks are spaces and tabs only, in splitting and trimming (no other
    Unicode space). The keys:

    ```
    # /usr/share/rouge/shell.d/panel.shell
    command = /usr/lib/rouge/apps/panel/bin/panel --shell
    order = 10
    ```

    - `command` (required): the program and its arguments, split on spaces and tabs, run as is
      (no shell: no quoting, no variables, no `~`). The program is an absolute path; it is
      resolved (links followed), and the resolved file must be a regular file that this user can
      execute (`access(X_OK)`: a root program of mode 0700 is a bad file, not three failed
      starts), and, in the two default folders, root's and writable by nobody else. The resolved
      path is what runs. The arguments are not checked: on our image the apps live under
      `/usr`, which is read-only and signed, so a path an argument names is as trusted as the
      program.
    - `order` (optional, digits only, 0 to 999, default 500; `+10` is bad): pieces start in
      increasing order, and by name when two are equal.
    - `reserves` (optional, `yes` or `no`, default `no`): the piece keeps space from windows (an
      exclusive zone: a menu bar, a dock, the development strip). The session's start waits for
      that space to count (below, "The session's side"). kit writes it with `kit-react
      shell-piece --reserves`; `--shell-reserving CMD` is the same for a command line.
    - `shows` (optional, `yes` or `no`, default `yes`): `no` says the piece makes no surface (a
      service that only listens), so the session's start does not wait for it; it is started and
      started again as any other. Not with `reserves = yes`, a `launcher` or an `area`, which are
      surfaces (T1505). A piece that says `no` and shows a surface all the same is served as any other.
    - `feed` (optional, `yes` or `no`, default `no`): the piece is handed the focused window's
      feed (below, "Security notes"). Only a piece that shows the app in front asks (the menu
      bar); kit writes it from the app's declaration (`readsShellFeed`). A `--shell` command never
      has it: it has no file to ask in.
    - `keys` (optional, `system` or `no`, default `no`; needs `feed = yes`): the piece is told of
      the system keys and of Caps Lock on its feed, and while it is declared those keys reach no
      client (below, "Security notes"). Only the menu bar asks (T555).
    - `awake` (optional, `yes` or `no`, default `no`; needs `feed = yes`): the piece is told on its
      feed which apps keep the screen on, can stop one there, and can hold the screen on for the
      person for a while (below, "Keeping the screen on"). One piece has it, the first that asks:
      the desktop's one program, for its Control Center (T868). While none has it, no app keeps the
      screen on.
    - `apps` (optional, `yes` or `no`, default `no`; needs `feed = yes`): the piece is told on its feed
      how each app is, and may have one asked whether it answers, or a program ended, there (below, "How
      each app is"). One piece has it, the first that asks: the desktop's one program (T662).
    - `launcher` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's
      that is the launcher's panel, `com.example.Shell.launcher` say (letters, digits, `.`, `-` and
      `_`, at most 128). It is kept off the screen and shown at the launcher's key (below, "The
      launcher's panel"). One piece has it, the first that asks; another starts without, in one line
      of the log.
    - `area` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that
      lies beside the desktop's area when the piece has its end edge moved in, on its feed (above, "The
      desktop's end edge"); written as `launcher`, and not the same name. The piece also says there
      whether motion is reduced. One piece has it, as with the launcher.
    - Anything else (an unknown key, a key twice, a missing `command`, an `order` out of range, a
      program as above that does not pass, a file that cannot be read, a symbolic link, a pipe or
      anything that is not a regular file, a file over 4 KiB, a `.shell` name that is not UTF-8
      or not a valid name) makes the file bad: it is logged in one line, naming the file and
      why, and skipped; the other pieces start. A folder that is a symbolic link, or whose
      listing fails part way, is said so in one line.
  - How it is read: the folder is opened with `O_DIRECTORY | O_NOFOLLOW` and checked with
    `fstat`; each file is opened from it with `openat(O_NOFOLLOW | O_NONBLOCK)`, checked with
    `fstat` on that descriptor and read from it, at most 4 KiB + 1 bytes. So no symbolic link is
    followed, there is no window between the check and the read, and a pipe or a file that lies
    about its size cannot hang the compositor or fill its memory. Under `--shell-folders` the
    owner rule is off; the rest is the same code.
  - A piece is started with the same rules as `--shell`: its own connection, layer-shell, started
    again each time it ends, exit status 69 to stay stopped, its space held while it is away.
    Unlike a `--shell` line, it gets a clean environment: `HOME`, `USER`, `LOGNAME`,
    `XDG_RUNTIME_DIR`, `XDG_SESSION_ID`, `XDG_SEAT`, the user's four base folders
    (`XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME`), `LANG`, `LANGUAGE`,
    `PANGO_LANGUAGE`, `KIT_LANG`, every `LC_*`, `TZ` and `DBUS_SESSION_BUS_ADDRESS` from the compositor's, `PATH=/usr/bin`, and
    the two Wayland variables; nothing else (no `NODE_*`, `LD_*`, other `KIT_*`, `XDG_DATA_DIRS` or
    `XDG_CONFIG_DIRS`), so that a variable planted in the session's environment cannot run code
    in a process with shell rights. The four base folders are passed because on our image the
    person's folders are not at the defaults (the session sets them; the home itself is
    read-only), so a piece without them cannot find its cache or settings; and they give a
    foreign process nothing it did not have, since they only name folders of the person's that
    it could already write. The list grows on request. Every shell process, pieces and
    `--shell` lines alike, has standard input from `/dev/null`; standard output is the
    compositor's (the journal), standard error is read into the log a line at a time (a line
    over 4 KiB is logged cut).
  - A child that started is never abandoned: if its watch, or its connection, cannot be set up,
    it is killed and reaped and the start counts as failed; if its error output cannot be read,
    our end is closed so it cannot block on it; if its restart cannot be scheduled, it is left
    stopped, its held space released, and the log says so. The end of the socket pair handed to
    it is moved above descriptor 2 if it landed on 0 to 2.
    The folders are read once, at start: a change takes effect at the next start of the
    compositor.
  - `--shell CMD` stays and adds to the list, after the pieces (for tests). `--no-shell-folders`
    reads no folder (the headless checks, which must not start a machine's pieces);
    `--shell-folders DIR[:DIR...]` reads those folders instead, lowest first (the checks).
  - **Security reading.** The files are read by the compositor, which runs as the user, and a
    piece is a program started with shell rights (layer-shell, and later privileged protocols:
    surfaces over everything, the keyboard while shown) in the user's session. So only root may
    say what they are. A folder in the user's home would turn "an app with access to the home
    folder" into "a program with shell rights" at the next sign-in, a way around the rule that no
    app can take over the desktop (spec 15); so there is none. In the two default folders, a
    folder or a file that is not owned by root, or that anyone but root can write (group or
    others' write bit), is logged in one line and skipped (the whole folder if it is the
    folder). This does not apply to `--shell-folders` (the checks' temporary folders) or to
    `--shell`: both come from the compositor's own command line, which is the unit's.
  - **What the trust rests on.** The two folders and their parents are root's on our image, and
    `/usr` is read-only and signed. On our image `/etc` is rebuilt from the image at every start,
    so a file in the machine's folder lasts until the next restart; the image's folder is the one
    lasting place. What this code does not defend: whoever can change the compositor's own unit
    or its command line (`--shell`, `--shell-folders`) has the shell's rights already; that is
    the session's matter (spec 34), not the compositor's.
- **Layer surfaces** (shell processes only): anchors, margins and sizes as asked; the four
  layers in order (background and bottom under the windows, top and overlay over them); an
  exclusive zone takes its strip from where windows go: a new window is placed, and a maximized
  window fills, what is left, and maximized windows follow when a zone comes or goes. Keyboard
  interactivity: `none` never gets the keyboard; `on_demand` gets it on a click; `exclusive` (on
  the top and overlay layers) takes it while it is there, a click on a window does not take it
  back, and when it goes the keyboard returns to the window that had it. One output: a layer
  surface asking for another output gets this one.
- **Windows.** A new window is placed on its first commit with a buffer. It is centered in the
  output less the layer surfaces' exclusive zones, and later windows cascade from there by the
  first step no shown window holds (a closed window frees its step); one
  opened maximized fills that area. A window that fits has its whole frame, bar included, kept
  inside that area, the cascade stopping at its edges, and is never resized for it. One whose
  first size does not fit is never held back: it is shown at once at the area's top left (8 points
  in where its fitted size leaves room) and sent one configure for the fitted size, each side on
  its own (a side that fits is kept; one that does not is the area's less 8 points at each end, the
  bar counted, but never less than the smallest size the client said it takes, T956); it shrinks if it obeys and stays as placed if not. The fitted size stays pending
  until the client acknowledges a configure carrying it, so a configure sent or held back meanwhile
  carries it too; later configures do not repeat it (T299). The size a person's resize gave a window,
  or the one it was given back from maximized, stays in its configures while its client keeps the
  size it answered with (a terminal's is a whole number of cells, T1067); once it has left that for a
  size of its own, they ask for none (T983). When the area is shorter than a bar and a point, the output is used
  instead. Its first configure tells it that area's size less 8 points at each end as its bounds, less
  the bar when it asked for a server frame: the size a window too big is fitted to, so that an app
  that keeps within its bounds clears the bar and the dock (T668). It gets the keyboard (unless a menu
  or a move holds the input), and is raised and focused on click: a press on an inactive window's
  own surface is sent to its app first, while the window is still inactive, and the window comes
  forward at that button's release; at once if the app answers the press with a popup grab, a move
  or a resize, and never if it starts a drag with it (the first click, D213, T275's C1). A popup the
  pressed window asks for while the button is down is an answer too once it is shown, with no grab:
  a browser's page menu takes none (T1555). One asked for before the press, another window's and
  one first shown after the release are not. What cannot be told from a menu: a slider's value
  bubble, or a tooltip the app first asks for after the press. The window then comes forward with
  the button still down, not at the release, and stays in front if the person goes on to drag. Our bar,
  the app's drag region and the Control-Command chord raise at the press. A press on the desktop,
  where no window, frame or shell piece is, or on the background piece, takes the keyboard from
  the windows and shows them inactive, raising nothing, as a click on the desktop does on the Mac
  (T560; `desktop_press`): their apps close their open menus. Nothing then has the keyboard until
  a window is pressed (the first click) or opens. Smithay, at the pin in `Cargo.toml`, calls
  `focus_changed` when the keyboard's focus is set and never when it is unset, so `desktop_press`
  calls it itself: without that the feed kept the last window's name and the selections and popup
  serials kept its client (T560). Read this again at each move of the pin. A press on a shell piece that never takes the
  keyboard (the bar) leaves the focus where it is, as the Mac's menu bar does; one that takes it
  takes it, as before. A null buffer unmaps it until
  its next first buffer. A window moves and resizes by its own requests (xdg_toplevel's move and
  resize, from a press on its own title bar or edge). Maximize fills that area, without raising
  or activating a window in the background.
- **The pointer's cursors** (task T312, D83, [docs/cursors.md](docs/cursors.md)): our set, drawn by
  the painter at the output's scale and asked by name, placed by its hot spot; a shape a client
  names, or a near one of ours (the table there), or the arrow; over our frame's edges their resize
  shape, and over no client's surface the arrow; a resize grab's edge and a move's arrow; the
  spinner cursors turning at the display's rate from the painter's spinner sheet; at scale 1, 1.5
  and 2, each checked; a client's own surface
  cursor as it is, unless it is a picture from our cursor theme, which is drawn as our cursor of
  that kind (T106, D218, `--cursor-theme`); and without a painter, the built-in arrow.
- **A window handled without its app** (task T120, D202, [docs/window-frames.md](docs/window-frames.md)).
  A window is moved from its frame, and from the drag region its app declared, which the
  compositor handles itself, so both work on a window whose app reads nothing. There is no key
  chord for moving a window (D202). A window whose app is not answering (below) is darkened, with
  a turning spinner over it (the painter's, or a still ring drawn in code), and a press anywhere
  in it moves it (taken out at the first motion when maximized; nothing when fullscreen); our own
  bar stays live, keys still queue to the app, and its content gets no pointer events until it
  answers again. Reduced motion holds the spinner still.
- **Reduced motion** is the person's choice as the desktop's program says it on its feed, at its start and
  at each change: `{"motion":"reduced"}` or `{"motion":"full"}`, from the piece whose file gives an `area`
  (T1731). It holds for everything the compositor moves, and stays when the program ends. Until it is
  said, `ROUGE_REDUCED_MOTION=1` in the environment does.
- **Ping and pong.** The compositor pings a window's client when the person acts on it (a press,
  a key to it, a move or resize request, a close), at most once a second a client (`PING_EVERY`),
  one ping at a time. No pong within 3 s (`PING_DELAY`, a default awaiting the owner) marks the
  client *not answering*, in the log and in the control socket's `windows` (`answering`); its
  pong unmarks it. If the compositor itself looks for the pong more than 0.5 s late
  (`OWN_LATENESS`), the client has the time once more, and no third time, as what held us up may have held it
  up too. A client that destroys the `xdg_wm_base` it was asked through has answered: it runs, and no pong can
  come there any more.
  An app is also pinged at a launch that names it and at the shell's word ("How each app is",
  below). Its look and its input are in "A window handled without its app" above; Force
  Quit is stage 5.
- **The painter** (task T120, stage 2 (i); the protocol in
  [protocols/rouge-painter-v1.xml](protocols/rouge-painter-v1.xml), all of its handling in
  `src/painter.rs`). One of the shell's processes paints the small pictures that frames, shadows,
  corners and cursors are made from, and hands them over as shared-memory buffers; the compositor
  copies each at once into a store keyed by the painter's *set* (its name for its look), and
  switches to a new set all at once, when every piece in use has come. Until a piece comes, and
  whenever a painter fails or goes, the compositor draws its own fallback, made in code (a plain
  light bar with square top corners, a gray disc for a button, no title, a plain shadow), and a
  painter that goes leaves its set on screen.
- **Shadows and rounded corners** (task T120, stage 2 (ii); `src/frames.rs`), from the painter's
  pieces, for a window that has declared a corner radius (for now only through the check's
  `test_radius`: the shape protocol is stage 4) and is not maximized or fullscreen. The shadow is
  the painter's nine-slice picture for the active or inactive state, placed as far outside the
  window as the painter says: each is asked with room for the design's largest reach,
  `SHADOW_REACH_MAX` (59 points, the active window's token: `0 18px 41px`; T329, T155), and for
  the corners' whole curve (`corner_run`: 1.25 times the radius, and the line's outside it; with
  less, the painter's corner is squashed and the line stands off the window there, T622), in the
  protocol's 512 pixels a side (every radius the protocol takes, 32 points, at scale 2). The active
  window's is blurred so widely that a small box casts it too weak: its picture holds 60 points of
  the window inside each corner and room for the blur's end past the reach (`SHADOW_INSIDE`,
  `SHADOW_FADE`, T832; at scale 2, 509 pixels a side), or what fits above scale 2, and the curve
  alone for a window under 120 points high or wide. Without a shadow piece (none yet, no painter,
  one refused, or a radius and scale over the bound), a plain shadow made in code, 16 points deep,
  with the design's line one point wide just outside the edge (T622), which is in the piece too: a
  window is never left without one. Either is clear where the window
  covers the whole pixel, so that a see-through window does not show it: the one made in code
  (T1021), and the painter's, which is painted under the window too and is cleared as it is cut
  (T1048). The picture's corners are drawn pixel for pixel
  at any scale, and its edges, stretched along the window, are read inside their ends, so that they
  meet with no step (T622, T795). The corners (T377, T563) are the same on
  both renderers:
  - The window's surfaces (its subsurfaces too) are cut to its rounded rectangle as they are
    drawn (`src/render.rs`, `Rounded`): the design's continuous corner (a superellipse spanning
    1.25 times the radius, as `corner-continuous` draws it), at the radius times the scale in the
    output's own pixels, anti-aliased, whatever the buffer (shared memory, dmabuf, through a
    viewport) and whatever the scale. Only the squares at the corners are drawn that way, and the
    painter is not asked.
    - On OpenGL ES a shader cuts them, in the frame's own pass; nothing is copied.
    - On pixman, which cannot clip by a shape, what is redrawn in a corner is first drawn into a
      small picture at the output's pixels, multiplied by the same curve's coverage, and put in
      place. The picture is no larger than what is redrawn there, and it is not kept. OpenGL ES
      does the same if its shader does not compile.
    - In a corner, only the surface that is seen is cut: a surface is not drawn where one of the
      same window in front of it is opaque. Two translucent surfaces over each other in a corner
      are each cut, so their edge there is a little darker than one surface's would be. What is
      opaque in front is kept as at most 32 rectangles a window, none inside another, so that a
      client's number of surfaces costs linear work; past that, a surface is cut as if nothing
      were in front of it.
    - A stuck window's dark layer is drawn outside the corners, and in them by the same program
      over what it draws, so that the corner is cut once.
    - A change of the cut (the window's geometry, its radius) damages the old and the new
      corners' squares, not the whole output. A window that starts or stops being cut is drawn in
      full once.
    - Limits: a buffer of `wp_single_pixel_buffer` would be drawn as a solid colour, which the
      program does not cut; the compositor does not offer that protocol (`src/state.rs`). An
      external texture (a dmabuf that only the GPU's external sampler reads) takes the same
      program's external variant in Smithay, which the headless check cannot reach: only a real
      GPU can show it.
  - The control socket's `windows` answer gives, for a window with a shape object,
    `radius_drawn`: the radius its corners were drawn with in the last frame, 0 where they were
    square.

  Subsurfaces outside the window's geometry are cut away on a framed window; its popups are not
  cut.
- **Server frames** (task T120, stage 3; `src/decorations.rs`), for a window that asks for them
  through xdg-decoration. A title bar 28 points high (`BAR`) is drawn above the client's surface,
  from the painter's pieces: the bar's start, its middle (stretched) and its end, three buttons on
  the left in the classic order (close, minimize, zoom), and the title, each for the active or
  inactive state; a held button shows its pressed piece. Until a piece comes the fallback made in
  code is drawn (a plain light bar and gray discs, paler on an inactive window so that the window
  with the keyboard shows even with no painter), so a frame is never missing; a title has no
  fallback, so with no painter there is no title text (the compositor draws no text).
  - *Geometry.* The client's surface is the window's content, and everything the protocol speaks
    of is the content: `x`, `y`, `width`, `height` in `windows` are the content's, and `frame` is
    the whole frame, the bar included (its `y` is 28 points higher, its height 28 more). A new
    window is placed with its whole frame centered, so the bar is on the output. A maximized
    window's content fills the usable area less the bar, and the bar sits at the area's top. The
    place and size saved when a window is maximized are its content's, and are given back when it
    leaves the maximized state (for a client drawing its own frame, the place only: it chooses its
    own size, as before).
  - *Input.* The compositor answers every press on a frame itself, and the client sees none: a
    drag on the bar moves the window; a press in the band along its rounded outline (the bar's
    top 3 points included) resizes from that edge or corner (below, "Where a window resizes"); a
    double press on the bar (within 0.5 s) zooms it, or back; a button acts on a release inside it, and a release elsewhere does
    nothing. Close asks the app to close; minimize waits for the dock (D202): it is drawn
    disabled (its inactive piece, on an active window too) and takes no press; zoom maximizes and
    back. The pointer over a frame is the
    compositor's, so no window under it gets enter or motion.
  - *Hidden and shown again.* A client may hide its window with a commit of no buffer and keep it. What it asked
    for last, through either protocol and also while it was hidden, stands as the window is shown again.
  - *When the app does not answer*, moving, resizing and zooming still work, since they are the
    compositor's alone (the client's surface keeps its old size until it answers). Close on a
    window marked not answering is only logged; Force Quit is stage 5.
  - *Shadow and corners.* The frame's radius is ours, not the app's: `FRAME_RADIUS` (18 points,
    the design's window radius, as a shaped kit window's) in `src/decorations.rs`, the one place
    to change it (a painter's set may carry it later; the bar's start and end pieces are as wide).
    The painter's shadow goes around the whole frame, bar and content, for the
    active or inactive state; the bar's top corners are cut through the painter's corner mask, and
    the content's bottom corners as for a rounded window (`src/frames.rs`). A maximized window's
    frame is square and has no shadow. Until the mask and the shadow come, square, with the shadow
    made in code.
- **A window's shape** (task T120, stage 4, the compositor's half; `rouge_window_shape_v1` in
  [protocols/rouge-window-shape-v1.xml](protocols/rouge-window-shape-v1.xml), all of its handling
  in `src/shape.rs`). Offered to every client, it describes only the client's own window: its
  corner radius (0 to 32 points; the compositor cuts the corners and gives it the painter's
  shadow), its drag region (a press there is the compositor's move, a double press zooms; the
  client sees no press), the place of the compositor's own close, minimize and zoom buttons,
  drawn above the content and hit before it, and whether it is drawn light or dark (version 2,
  T812): the painter is asked for the window's shadow, line, buttons and bar in that appearance,
  and what is made in code in their place follows it. It also says which buttons are drawn disabled
  (version 3, T858), and that the window shows by itself that its app does not answer (version 4,
  T662): both in [docs/window-frames.md](docs/window-frames.md). All apply at the toplevel's commit, relative to
  the window geometry's origin, and are taken against the geometry as it is when used (the drag
  region intersected with it, the controls' block, 54 by 14 points, clamped inside it, and none
  for a window smaller than the block). Coordinates beyond ±65536 are brought into that range where
  they enter, and sums with them are done in 64 bits. The drag region takes the primary button
  alone, with no other held and no grab in progress, and a popup above it wins. The radius drawn
  is bounded by half the window's smaller side; an explicit 0 is square. A shaped window also gets
  the resize band around its outline, at its own radius (below, "Where a window resizes").
  Maximized: no radius or shadow, the buttons and the drag region still work; fullscreen: none of them. A window with a server frame ignores its shape,
  but for the appearance, which its bar and shadow follow, the disabled buttons and its own mark. The
  shape is the toplevel's: it is cleared with it. The bounds (a radius above 32, a region of more
  than 64 rectangles, an appearance, a control or a mark that is none of its own, a second shape object, a request after the
  toplevel is gone) are protocol
  errors, logged in one line.
- **The material: a blur behind a surface** (task T530, D226's look; `rouge_material_v1` in
  [protocols/rouge-material-v1.xml](protocols/rouge-material-v1.xml), the requests in
  `src/material.rs`, the drawing in `src/blur.rs`; the design in
  [docs/proposals/blur-behind.md](docs/proposals/blur-behind.md)). Offered to every client, it
  marks up to 16 rectangles of one of its own surfaces (a toplevel, a popup, a layer surface) as
  the material, pending until the surface's commit. Behind them the compositor draws a blur of
  what is behind the surface, 30 points of deviation with the saturation raised 2.4 times, cut to
  the rectangles' corners and to a shaped window's outline; the client draws its own translucent
  tint over it. The deviation and the saturation are the compositor's: a client asks for no size
  or strength. The manager's `state` event tells whether the blur is offered, so that a client can
  paint the material's opaque form when it is not (`set_material` on the control socket turns it
  off, and a renderer that cannot make the blur's programs turns it off itself). Offered is not
  drawn in every frame: past the caps below, a part is the tint over what is behind while they are full.
  - Where several parts or the window's outline meet, each pixel is covered once: its share is
    o·(1 − Π(1 − cᵢ)), the parts' coverages cᵢ joined and then cut by the outline's o, on both
    painters (on OpenGL ES, every part at once in one pass at the edges, at most 16). The
    straight edges sit on whole pixels (the one rule of `frames::edge`), so two parts side by side
    meet with no seam at any scale; only the curves are anti-aliased.
  - Materials are decided back to front: one in front blurs the new picture of one behind it in
    the same frame. A material in front does not hide what is behind it from the one behind: the
    one behind is blurred whole, a cost bounded like any other.
  - The decision is a pure function of the frame's scene (`src/schedule.rs`): which materials are
    admitted (`admit`), and whether each keeps its picture or is blurred (`decide`). Across
    frames only each admitted material's picture, with what it was made from, where and when what
    is behind it changed and when it last moved, and the blur's health are kept. Nothing is put
    off to a later frame.
  - What a place looks like behind a material does not depend on where the material is: the
    region a blur reads lies on a grid of the output's, a texel of the filter's deepest step (32
    pixels at scale 1 and 1.5, 64 at 2), on both painters (T1512).
  - OpenGL ES: a dual filter (down then up by halves, as many levels as the deviation needs),
    then the saturation, drawn live, also while a window moves. While only a material's place or
    size changes, over things at rest, one wider picture is made and each frame draws its part of
    it, so that a drag makes one or two blurs and not one a frame (T1512). It is the box grown on
    every side for as long as its blur costs at most two of the box's, up to the whole output.
    What changes behind is blurred in the frame that shows it, the box alone; the next wide one
    comes once nothing has changed for 100 ms. Half a second after the last move the box is
    blurred alone again, and the wide picture goes. One blur is one piece of work for
    the graphics card (the material's stats, `pieces`): what is behind is drawn as a frame of the
    library's, and the filter's steps are GL calls of our own that go with the next one (T1507).
  - pixman: the same blur on the CPU. While the compositor's grab moves a window whose picture
    only moved (same size and mask) and whose last blurs took more than a quarter of a frame
    (`FREEZE_OVER_MS`, 4 ms, their median), the picture is kept frozen, moved with the window;
    let go, it is made again in the next frame. Decided in each frame from that frame and the
    picture's own record.
    The blur is made a row at a time (T1061): a blur of a 980x600 window takes 5 to 7 ms at scale 1
    on a hosted runner (20 to 25 before), so more windows stay under the 4 ms and are dragged live.
  - A blur is kept and made again only when what is behind it changes where it is read; at rest
    nothing is drawn. Whether it changed is one walk of the elements behind, however many of
    them commit.
  - A blur that fails draws its material without in that frame. A frame with any failure counts
    once; three such frames in a row turn the blur off and the clients are told, once. One blur
    is tried again after 10 s, the wait doubling at each failure up to 5 minutes (schedule.rs,
    `Health`). The check's `set_material` `fail` makes every blur fail, and its `retry_ms`
    shortens the first wait; its `steps` draws every fill (below) with its corners in steps.
  - **What a blur costs** (T1563) is measured, off until asked. `card_times` on the control socket
    reads the card's time for each step (`src/card_times.rs`, timer queries, never waited for),
    the drawing thread's CPU and the start of a pass to the card's fence; `set_material`'s
    `reblur` turns the kept picture off, so that every frame drawn blurs. `test/blur-trial.py`
    runs both with something moving behind a large window, against a running session or a
    headless compositor of its own, and prints one table. On a card that draws in tiles a query
    round one step may mislead: the table holds the steps' sum against one query round the whole
    pass. A software painter's times say nothing about a card.
- **The material's fill** (task T816; `set_fill`, version 2 of the same protocol; `src/fill.rs`).
  A client may leave the color over its material to the compositor: it tells the color and its
  opacity, and paints nothing there. The compositor draws it over the blur and under the surface,
  cut as the material is.
  - It is tinted by the wallpaper's color: 30% of the way in hue and chroma, in Oklab. The fill's
    own opacity is kept, and its lightness but for what sRGB cannot show. So windows follow the
    wallpaper, and no client is told its color. A client's own picture of its surface does not
    have the fill in it.
  - It is drawn in every frame its surface is, whatever the blur does: off, failing, past its caps,
    or none (fullscreen, where the fill is over black). The client painted nothing there, so a
    fill left out would be a hole. It is kept with the surface's state: a client that is slow or
    stopped keeps its fill, in the new tint too.
  - A new tint is in the next frame, on every window, with no fade.
  - On OpenGL ES the corners are cut by the blur's program. On pixman they are small pictures,
    made when the color or the shape changes. Where they are not cut (no program, a picture that
    waits its turn or is past the bounds), the window's corners are in steps, one row of pixels
    at a time and never outside its curve, and the material's own are square.
  - What the window's mode shows of a larger buffer is cut straight, for the fill and the blur: a
    part keeps its own round corners and gets none where it is cut (`PxPart::cut`).
  - The color is the mean of the wallpaper the compositor draws (`src/wallpaper.rs`), and there is
    no tint with no wallpaper. The check gives another with
    `{"cmd":"set_tint","color":"#ba6047"}` on the control socket, `null` for none.
- **How a popup leaves** (T769; `rouge_popup_exit_v1` in
  [protocols/rouge-popup-exit-v1.xml](protocols/rouge-popup-exit-v1.xml), all of it in
  `src/leaving.rs`). A popup holds the keyboard and the next press until it is destroyed, so a
  client cannot keep one for the time of a fade. It destroys it at once, and the compositor shows
  its last picture for a moment more. Nothing finds that picture under the pointer. A menu that a
  press outside dismisses leaves the same way, from the next frame, before its client has
  destroyed it.
  - A client asks for it on the popup's surface, when it opens one: `standard`, or `fade` for less
    motion. What was asked last holds when the popup goes, and `none` takes it back.
  - `standard` is the standard exit (D229): the spring of 0.2 s with no bounce, to 96% of the size
    about the popup's middle, over in a quarter of a second. `fade` stays in place, 180 ms, and is
    what every popup gets with reduced motion.
  - The picture is the popup as it was: its surfaces as last committed, its fill, its material with
    the blur of the last frame. It is a copy, so no buffer of the client's is kept.
  - It keeps the popup's place in its window and moves with it. It is over the popup it opened
    from, and under the window's other open ones.
  - Not in this version: a popup of a layer surface (the bar's menus) goes at once.
  - `{"cmd":"leaving"}` on the control socket tells what is leaving and what the pictures cost;
    `{"cmd":"hold_leaving","ms":53}`, with test input on, holds each at that moment.
- **How a window enters** (T1116; `src/entering.rs`, the design in
  [docs/proposals/window-motion.md](docs/proposals/window-motion.md)). A window fades in as it grows from
  96% of its size about its middle, in 250 ms: the standard entrance (D229), which the owner chose for
  windows. It is the desktop's own, for every app, and also for a window that its app hid and shows again.
  - The window is open from its first picture for everything else: it has the keyboard, takes presses at
    its place, and its app is told of frames.
  - The whole window moves as one picture, the blur behind it made once, for its place at rest.
  - Its first frame is drawn one refresh along the way, so no frame is without it. A slow frame skips
    part of the way and makes it no longer.
  - At once: a full-screen window, one under a full-screen window, one that comes while the screen is
    locked, and what is past the bounds.
  - Closed on the way, it leaves from where it is, at the speed it has.
  - While a screen's desktops move (T629, `src/row.rs`) none of its windows enters or leaves: each
    desktop is one picture then. What is on its way as the row begins is at its end at once.
  - With `ROUGE_REDUCED_MOTION=1` it fades in place, 150 ms.
  - The headless backend shows windows at once, so that a check's picture is of the window. With
    `ROUGE_COMPOSITOR_TEST_ENTERING=1` they enter there too. `entering` and `hold_entering` on the
    control socket are the check's.
- **How a window leaves** (T1116; `src/leaving.rs`, the design in
  [docs/proposals/window-motion.md](docs/proposals/window-motion.md)). A window that goes is seen for
  a moment more, as its last picture, with the same fade as a popup's `standard`. It is the desktop's
  own, for every app: no client asks for it, and none can refuse it.
  - The window is gone at once for everything else: the keyboard goes on, a press reaches what is
    behind it, and its app's buffers are let go.
  - The picture is the whole window as it was, with its frame, corners, shadow, material and popups.
    It is taken as the app destroys the window, or just before the commit that takes the window's
    picture away, as a terminal closes.
  - It lies where the window was, over the window that was right behind it. A window that opens or
    comes forward meanwhile is in front of it. Shown again by its app, the window is there at once and
    the picture ends.
  - At once, with no picture: an app that was killed (its surface is gone with it), a full-screen
    window, one of a screen whose desktops move, and one that the last frame did not show at its place.
  - With two screens it leaves on the one that shows most of it.
  - As the screen is locked, what is still leaving is let go.
  - With `ROUGE_REDUCED_MOTION=1` it fades in place, 180 ms.
  - On pixman a large picture is made at its size of the moment, and then faded over the screen:
    scaling and fading in one takes it more than twice as long.
  - `leaving` and `hold_leaving` on the control socket are for windows too.
- **Where a window resizes** (T448; `src/grips.rs`, one pure function, `grip`, that decides both
  the cursor shown and the resize a press starts; the study, the measurements and the pictures in
  [docs/proposals/resize-grips.md](docs/proposals/resize-grips.md)). For a server-framed window
  (radius `FRAME_RADIUS`) and a shaped one (its own radius); a window that draws its own frame
  gets none.
  - The band is measured from the outline a person sees (the design's continuous corner, the curve
    the window is cut with): along every edge, the bar's top included, from `inside` points inside
    the outline to `out` points outside it.
  - Each corner's square, `corner_reach` along each edge from the rectangle's corner (the curve's
    span, 1.25 r, at least `corner_min`; at most a third of the side, never less than the span), is
    the diagonal: from `corner_inside` points inside the curve to `out` past it, and the whole
    notch between the curve and the rectangle's corner, so that a corner pushed into the screen's
    corner can still be taken at its tip.
  - A press in the band resizes, inside the window too: the client gets a leave as the pointer
    enters it and no press or release (as macOS, Windows, KDE and GTK do). A frame's buttons and a
    shaped window's are hit before it; the framework's toolbar controls are clear of it (a unit
    test and the `grip_band` check read their places from the framework's sources).
  - A maximized window has no grips (its bar is its bar to its edges); a fullscreen one no frame.
  - The values, all changeable on a running session with `set_grips` (below, "Control socket"),
    the defaults in `Grips::DEFAULT`:

    | Value | Default | Where it comes from |
    | --- | --- | --- |
    | `out` | 4 points | macOS 27.0.1, measured in the macOS test VM: about 3.5 outside an edge; a half point more for a trackpad |
    | `inside` | 3 points | the same measurement: 3 inside an edge |
    | `corner_inside` | 6 points | macOS's corner reaches about 7 inside its curve; 6 keeps the framework's toolbar end control (8 points from the top and the end) 1.25 points clear at its smallest size |
    | `corner_reach` | `"curve"`: 1.25 r, 22.5 points at r 18 | macOS's diagonal stops at 16 points, before its curve ends; ours covers the whole curve |
    | `corner_min` | 12 points | a square or small corner's diagonal (other systems: 16 to 36) |

    The other systems' values, from their documentation and sources, are in the proposal: none
    reaches as far out as the 8 points beyond the rectangle that the first round used.
  - To see them while tuning, `{"cmd":"set_grips","show":true}` tints every window's grips (edges
    blue, the diagonal orange; `src/grips_show.rs`), each pixel asked of the same function; off at
    every start and in every picture check but its own. It is drawn over the window's own popups,
    which take their presses first: over a popup, the tint shows a grip that a press there does not
    reach.

- **A dragged window resists where it lines up** (T451; `src/align.rs`, two pure functions called
  by the move and resize grabs; the study of macOS, the measurements and the settled cases in
  [docs/proposals/window-alignment.md](docs/proposals/window-alignment.md)). Not a pull and not
  tiling: when an edge of the window being moved comes into line with something, the window stops
  there for `hold` points of the pointer's further travel, then goes on.
  - The lines: another window's facing edge where the two overlap on the other axis (stopping `gap`
    short of it), another window's same-side edge only when the two already touch, and the edges
    of the usable area and of the screen. The frames count, bar included, never the shadow. An edge
    covered by a window above it does not count; a maximized or fullscreen window gives no lines
    but covers. An output's edge where another output joins it is not a line.
  - No pull: a window is only stopped when a step would land on or cross a line, never moved
    toward one. A drag that starts on a line does not hold there, and a window that a fast drag
    left exactly on a line goes on freely; a pointer that arrives slowly, stops on the line and
    goes on is held.
  - It lets go when the travel past the line goes over `hold`, when the pointer is faster than
    `pass_speed` (over its last 50 ms, the press counting as its first sample, two samples never closer than
    20 ms; a sample older than 100 ms is not used, so a jump at once after the press reads as fast,
    and a careful start or a jump after a pause as slow), or while Alt (in Option's place) is held. Travel back lets go at once.
  - After letting go the window goes on from the line and does not catch up: the pointer stays
    ahead on the bar by what the hold took, at most `hold` outside the frame. Released while held,
    it stays on the line. Each axis holds on its own, so a corner holds on both.
  - Resizing by an edge or a corner: the moving edge holds the same way, then comes back under the
    pointer at once. Travelling back during the hold, it stays on the line until the pointer is back
    at it. It is judged on the size the compositor asked, not on what the client committed.
  - Limits: a client that sizes itself in steps (a terminal's character cells) lands near the line,
    not on it. Moving by the keyboard does not exist; a zoom by the bar does not drag.
  - The values, changeable on a running session with `set_alignment` (below, "Control socket"),
    the defaults in `Align::DEFAULT`:

    | Value | Default | Where it comes from |
    | --- | --- | --- |
    | `hold` | 32 points of the pointer's travel (0: off) | macOS 27.0.1, measured in the macOS test VM: 33 to 34 |
    | `pass_speed` | 250 points a second (0: speed never passes) | macOS always held at about 100 points a second, passed at 500; in between it varied |
    | `gap` | 1 point between two windows that meet (none at the screen's or the usable area's edges) | macOS 27.0.1, measured: 1 between windows, 0 at the screen's side |

  - To try them, in a terminal of the session (the control socket must be on, as in the test
    image's session). Each command answers with the values in force; each takes effect at once,
    keeps the others, and lasts until the compositor stops:

    ```sh
    align() {
      python3 -c 'import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.sendall(sys.argv[2].encode()+b"\n"); print(s.makefile().readline())' \
        "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control" "$1"
    }
    align '{"cmd":"alignment"}'                          # the values now, and the defaults

    # How much resistance: drag a window slowly across another's edge.
    align '{"cmd":"set_alignment","hold":16}'            # lighter
    align '{"cmd":"set_alignment","hold":48}'            # firmer
    align '{"cmd":"set_alignment","hold":32}'            # the default

    # Whether a quick drag passes: throw a window across the same edge.
    align '{"cmd":"set_alignment","pass_speed":400}'     # only a faster drag passes
    align '{"cmd":"set_alignment","pass_speed":0}'       # no speed passes, only Alt
    align '{"cmd":"set_alignment","pass_speed":250}'     # the default

    # The space between two windows that meet: rest one against the other.
    align '{"cmd":"set_alignment","gap":0}'              # they touch
    align '{"cmd":"set_alignment","gap":1}'              # the default

    align '{"cmd":"set_alignment","hold":0}'             # no resistance at all, to compare
    align '{"cmd":"set_alignment","default":true}'       # everything back
    ```

- **What is drawn and hit follows the decoration mode a client committed.** A server frame, the
  buttons, the drag region and the radius read the decoration mode the client acknowledged and
  committed (`decorations::decorated`), never the one only asked for: a client asked to change that
  does not commit keeps what it had. Maximized and fullscreen are the window's mode, below.
- **The window's mode** (task T263, `src/mode.rs`; docs/window-frames.md): normal, maximized or
  fullscreen, with one saved place and size, changed only by the compositor, at a request it grants
  or at the person's act, and never at a commit. A client's acknowledge and commit only decide when
  its buffer's size follows: until then a fullscreen window's smaller buffer is centered on a black
  backdrop (the window's: presses there reach no client, the default pointer), and a too-large one
  is cropped (to the output, the usable area, or the saved size after leaving). A fullscreen window
  in front is above the top layer and below the overlay one; its popups are above it. The person
  can always take a window out of fullscreen without the app (the way out, `mode::take_out`; for
  now reached only by the interim gesture in "Developer notes"): it ends every grab, brings every
  fullscreen window out, and flags them with the windows under the pointer and with the keyboard:
  each is then refused fullscreen until the person presses in it, and for ten seconds no other
  window may cover the screen unless the person has pressed in it since. A reserved key for it
  comes with the shortcuts.
- **Frames always come back.** A failed render, a failed page flip, or a flip whose completion
  never comes (watched for a second) do not leave the output waiting: the frame is dropped,
  clients have had their frame callbacks at its start, and the next frame is tried again later,
  after a pause that doubles with each failure up to a second. One case is not dropped (T588): when the frame's draw
  fails on one element, the frame is drawn again at once, once, whole, without that element. On
  the CPU painter a client's shm buffer is read at each draw, not copied at commit, and a read
  that faults (its pool's file cut under it) fails that draw and ends the client, as the library
  does. In that frame the client's surface shows nothing and what is behind it shows; from the
  next, the client is gone. A failure outside any element's draw, or a second one, is dropped as
  above. A frame with nothing wrong pays for a list of the elements as they are drawn and for
  noting which one is being drawn: not measurable (whole frames of eight windows, medians of
  200, as they are and watched, the check's `unreadable` step: on the remote build machine
  0.094 and 0.093 ms on the CPU painter, 1.208 and 1.206 ms on OpenGL ES; on a hosted arm64
  runner 0.225 and 0.226 ms, 1.880 and 1.891 ms). The screen's draw paths take the same cure;
  they are compiled, but no check draws them until a real screen runs it. The frame log counts
  these frames (`spared`), and the log says so at first and then at each power of two. A frame with nothing to draw is paced at the output's
  rate, so a client that commits without damage cannot make the compositor spin. A surface shown
  nowhere (covered) gets its frame callbacks once a second, also on an idle screen. One that only
  a material's blur shows is not covered: it is told of each frame, and its feedback is
  `presented`, like one on the screen (T1514; `render.rs`, `seen_through`: what the blur of each
  material the pass shows draws of what is behind it, so nothing hidden there by an opaque window
  or out of its reach). It does not keep the screen on by that. A surface's
  presentation feedback is `presented` in the frame that first shows its commit, `discarded` when a
  later commit replaces it first or a flip is lost; a commit without damage, or one under other
  windows, draws nothing, so its feedback waits for the next frame drawn or the next commit.
- **When a client may draw again** (T609). Frame callbacks go out when a frame's pass begins, before
  anything of it is composed (where the pass waits, below, at the refresh), so a client draws its next frame while the compositor draws this one,
  and its callback does not tell how long that takes (a blur behind another's window). A surface that
  a frame uncovers gets its callback one refresh after that frame's pass began. The presentation time
  is the hardware's; where there is none (a virtual screen, the headless one) it is when the pass
  began. Known limit: one card's driver was seen to answer the first flip after a pause at once, so that
  frame's time is up to a refresh early, though marked as the hardware's; from the second frame on it is
  the refresh's (T972). What it gives, on the headless screen, with a client that draws at each callback (5 s a row,
  60 Hz, two runs each on an arm64 build machine, a test's added time to each frame,
  `ROUGE_COMPOSITOR_TEST_DRAW_MS`):

  | The compositor draws for | The client draws for | Refreshes missed of 300, after the draw / before it | Press to screen, mean ms, after / before |
  | --- | --- | --- | --- |
  | nothing | 4 ms | 0, 0 / 0, 0 | 46, 44 / 44, 43 |
  | 3 ms | 4 ms | 0, 0 / 2, 0 | 39, 39 / 46, 44 |
  | 3 ms | 10 ms | 33, 24 / 2, 0 | 46, 45 / 45, 44 |
  | 3 ms | 14 ms | 90, 87 / 2, 6 | 62, 60 / 45, 46 |
  | 8 ms | 4 ms | 8, 6 / 0, 0 | 37, 35 / 44, 44 |
  | 8 ms | 10 ms | 133, 136 / 0, 0 | 66, 67 / 45, 44 |
  | 14 ms | 4 ms | 129, 133 / 3, 15 | 61, 66 / 44, 48 |
  | 14 ms | 14 ms | 183, 189 / 54, 61 | 73, 75 / 51, 56 |

  A client that draws fast loses what the compositor's drawing takes, because it looks at its input
  that much earlier; one that needs more than what is left of the refresh misses far fewer. Only a
  window that is drawing all the time waits for callbacks: one at rest draws at once on a press,
  before and after alike.
- **The thread that draws asks for a fast core** (T1513, `src/session.rs`, `ask_for_speed`). It rests until
  something moves and then has to be quick at once; by its past the kernel would take it for a thread with
  little to do, and a processor with slow and fast cores would run it on a slow one. So at its start it asks
  for at least half the fastest core's speed, once, for itself alone: other threads and the programs it
  starts do not inherit it. It counts only while the thread runs, so nothing is spent at rest. It needs no
  privilege, only a kernel built with `CONFIG_UCLAMP_TASK`; any other refuses, which the log says once.
  - **The whole speed while pictures follow each other** (T1591, `src/speed.rs`). Half puts the thread on a
    fast core and leaves its clock to the kernel, which may run it lower than a moving picture wants. So a
    picture drawn within 300 ms of the one before asks for the whole, and 300 ms with no picture gives it
    back to half. A picture alone, such as a text cursor's blink, asks for nothing.
  - One call each way for one movement, and one timer that is gone at rest. One thread draws all screens, so
    there is one state. A kernel that refused at the start is not asked again. The control socket's `info`
    tells it (`speed`).
- **The thread that draws asks for short turns** (T1577, `src/session.rs`, `ask_for_short_turns`). With every
  processor busy, a thread that wakes waits for the kernel's next tick. The kernel lets it cut in on a running
  thread whose time slice is longer than its own, so it asks for a slice of 0.3 ms. That alone does little: the
  kernel also has to run a woken thread at once (`preempt=full` on its command line), which the image sets.
  - The slice is no larger share of the processor, only the same one in shorter turns. It needs no privilege,
    and other threads and the programs it starts do not inherit it.
  - It is a request of its own: the one for a fast core is refused whole by a kernel without that option.
  - `chrt -p` with the thread's id shows it. A kernel before 6.12 has no slice to set.
- **A pass draws as late as its own work allows** (T1390, `src/pace.rs`). A pass that drew at the
  refresh had nothing of what a client draws in answer to it, and that came to the screen a whole
  refresh later than it could. So the refresh and the pass come apart. At the refresh the clients are
  told that they may draw. The pass draws later: before the next refresh by what a pass may take,
  with 2 ms to spare, in eighths of a refresh.
  - What a pass may take is the longest of the last 120 that drew, the card's work included, but for
    the single longest: a window that opens costs one long pass, and counted it would take the wait
    away for two seconds.
  - At once, as before: at rest, with no time of the screen's own, before 8 passes are measured, and
    where passes are so long that nothing could be left to wait for. What is asked for after the
    planned instant is drawn at once too.
  - A picture that came a refresh late for having waited makes every pass draw at once for 1 s. Where
    that happens again soon after, for twice as long each time, up to 60 s, with 1 ms more to spare.
  - What the wait tells a client (the point of T609): by trying when a commit still makes a refresh
    it can find the instant, and so what a pass may take, to within an eighth of a refresh (2.1 ms at
    60 Hz). Without the rounding it could find it as finely as it can time its own commits. It is the
    longest pass but one, of others' windows too.
  - The control socket's frame log says `waited`, `late`, `pace_wakes`, `worst_us`, `wait_us` and
    `whole` (the last passes' time, the card's work included).
  - Measured on the headless screen with refreshes of its own (`ROUGE_COMPOSITOR_TEST_FLIPS`, the
    check `late_pass`), pixman on a hosted arm64 runner, 60 Hz, 10 s a row, one run, one window that
    changes at each refresh, `ROUGE_COMPOSITOR_TEST_DRAW_MS`; press to screen is 100 presses at
    times of no rule (a fixed interval falls into step with the passes and measures that):

  | The compositor draws for | The client draws for | Refreshes missed of 600, before / with | Press to screen, mean ms, before / with |
  | --- | --- | --- | --- |
  | nothing | 4 ms | none / none | 42 / 25 |
  | nothing | 10 ms | none / none | 42 / 25 |
  | nothing | 14 ms | none / 1 | 41 / 26 |
  | 3 ms | 4 ms | none / 1 | 42 / 28 |
  | 3 ms | 10 ms | none / 3 | 42 / 24 |
  | 3 ms | 14 ms | none / none | 42 / 41 |
  | 8 ms | 4 ms | none / none | 43 / 25 |
  | 8 ms | 10 ms | none / none | 42 / 41 |
  | 8 ms | 14 ms | none / none | 41 / 41 |
  | 14 ms | any | none / none | 40 to 42 / 41 |

    A client that needs more than what is left after the wait is told late in some refreshes and not
    in others, and can lose a few. The real machines have not been measured, and the 2 ms are a guess
    until they have.
- **The pointer.** Our vector set when there is a painter (above, and
  [docs/cursors.md](docs/cursors.md)); without one, a plain built-in arrow (`src/cursor.rs`) for
  every shape a client names. A client's own cursor surface is drawn instead when it sets one, if
  it is no larger than 256 logical pixels a side, made of at most 32 surfaces, and still alive (its
  hot spot follows the buffer offsets it commits, wl_surface.offset, as wl_pointer.set_cursor
  says: task T382);
  otherwise the arrow is drawn. A picture from our cursor theme is drawn as our cursor of that
  kind (task T106, docs/cursors.md); the cursor debug mark shows which way each was taken.
- **What is dragged** (T1393, `src/drag.rs`): the picture an app gives its drag
  (`wl_data_device.start_drag`'s icon) is drawn under the pointer and over everything else, from the
  drag's start to its end. Its top left is at the pointer, moved by the app's `wl_surface.offset`
  at each commit from then on. It is at the screen's scale and the app's own factor, takes no input,
  and is told it is shown as any surface is. It may have subsurfaces, within a cursor's two bounds
  (32 surfaces, 1024 points from the pointer); past them none of it is drawn. Its size has no bound:
  it is there only while the button is held. An app that destroys its data source has cancelled the
  drag (what a toolkit does at Escape), and the pointer's grab is ended; the screen's lock ends it
  too. Checked by `drag_picture`.
- **A drag from inside an open menu** (T1551; `drag_asked` in `src/state.rs`). The library starts a
  drag only for the serial of the pointer's current grab, and an open menu's grab has an earlier
  press's. So a later press, still down, on the surface the drag names, is given a grab of its own
  before the library sees the request. The menu keeps the keyboard and is not closed by us; when the
  drag is over, one still open takes the pointer again, so that a press outside closes it. The same
  holds for a drag begun with the press that opened the menu. A request that no press or touch
  answers, or one that names a press sent to another app, is told so: its source is cancelled. Checked by `menu_drag` (a finger's grab is not: the
  check has no touch).
- **Escape ends a drag of data** (T1523), whichever app began it and whichever has the keyboard: it
  is cancelled, so the source is told so and the window under the pointer has its leave and no drop.
  The key is the compositor's: no app is sent its press or its release, so it closes no menu or
  panel. With Command, Control or Option held it is not this key. The button still down starts
  nothing, no other drag either, and its release goes to nobody. A move or a resize of a window is
  no drag of data: Escape goes to the app with the keyboard, and the window goes on moving.
  Checked by `drag_picture`.
- **The session's side.**
  - When `NOTIFY_SOCKET` is set (a `Type=notify` unit) to an absolute path or an abstract name,
    the compositor first listens on its socket. Then it runs `systemctl --user set-environment
    WAYLAND_DISPLAY=wayland-N`, which has 5 s to answer, and starts the shell's processes (the
    pieces from folders and `--shell`). On a screen `XDG_SESSION_ID` goes with it: the person's
    manager outlives a session, and the next one has another id (T1324).
  - It never waits for the service manager (T1739, `Manager` in `src/session.rs`). While that one's socket is
    full, what it was to be told is told again with the next word, or 100 ms later: of each name the last word.
    The log says so once. If `READY=1` cannot be told at all, the compositor ends.
  - On a screen it says `STATUS=shown N` once a frame is on the screen (T1276, T1934): at the first
    page flip that completes when the session starts in front, and again after each return (for a
    session started behind, when the screen is first set up, its first picture with it). N is one
    higher each time, whichever screen is first. The account service waits for it before it ends
    the sign-in screen, so nothing else writes `STATUS` after it: the text `listening on
    wayland-N` of `READY=1` is left out when a frame came first. Checked by `test/shown-check.py`.
  - It sends `READY=1` once every shell process it waits for (all but a piece with `shows = no`)
    is in, or 2 s after its start (`READY_BOUND` in
    `src/shell.rs`), whichever comes first (task T351). Why: `READY=1` is what lets
    `graphical-session.target` start, and with it the units that open the session's first
    windows. A window is placed against the layer surfaces' exclusive zones as they are when it
    first commits; if a zone comes later (past the bound, as on a laptop's cold start), a window
    nobody has moved that is then no longer inside the usable area is placed again once (the
    display scale part, "Windows after a change", T361). When `READY=1` was sent as soon as the socket
    listened, the play image's first two windows were placed before the strip had its zone and
    sat partly behind it.
  - When a shell process is in:
    - one that reserves space (`reserves = yes`, `--shell-reserving`): when one of its layer
      surfaces holds a non-zero exclusive zone in the layout, so that the usable area has changed
      for it. Its first commit does not count: a kit shell surface sends no zone until it has
      laid itself out, after its first frame (measured: the first commit and the first two
      buffers carry none, the zone comes on the third commit). Binding the painter's global does
      not count for it either. In the play image's start on the Mac VM, where the strip's
      first frame came about 1.4 s after the compositor's start, this moves `READY=1` from about
      0.45 s to about 1.4 s;
    - any other: when its first layer surface's first state is committed (its exclusive zone
      then counts, before any buffer), or when it binds the painter's global (the painter has no
      surface of its own).
  - One that is left stopped (it asked not to be started again) is no longer waited for. One that
    keeps ending is waited for up to the bound. There, a warning names each process still waited
    for, and why (no layer
    surface or painter's global yet; or it reserves space and has no zone yet). So a piece that
    declares `reserves = yes` and never sets a zone holds every start to the bound. So does a
    piece that makes neither a layer surface nor binds the painter's global, unless its file
    says `shows = no`: that one is not waited for, and named in no such warning.
  - A piece that reserves space without saying so is in at its first commit, before its zone:
    windows opened at `READY=1` may be placed against the whole screen, and stay where they are
    when its zone comes (a window is not moved when a zone appears later).
  - The log names the usable area in `READY=1`'s line, and in a line each time the layer
    surfaces' zones change it ("the usable area is now"), so a session's log says whether the
    first windows were placed before a zone counted. While `READY=1` waits, each commit of a
    shell process's layer surface is logged with its buffer, its zone and the usable area after
    it.
  - With no shell process to wait for, `READY=1` is sent at once. Nothing changes for a window opened later,
    and no window is held back: an app that connects before `READY=1` is served as usual.
  - On SIGTERM (or SIGINT) it leaves its loop and exits 0, so `rouge-session stop` leaves the unit
    inactive, not failed; a crash or a kill still shows as a failure. Clients are disconnected,
    the seat is released, and the Wayland socket, its lock and the control socket are removed.
    In a session SIGHUP is taken and dropped: a session's end sends it beside SIGTERM (T1324).
    Headless, it ends the compositor as it ends any program.
  - After a kill, `wayland-N` and its lock stay behind. At start the compositor says so in its log
    and takes the same name back, since no one holds the lock.
  - The control socket's file goes on every way out but SIGKILL: at a clean exit, at a panic's
    unwinding, and at a death by a fault, an abort or a signal whose default ends the process
    (SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGABRT, SIGQUIT, SIGHUP, SIGSYS; the file is removed if it is
    still ours, then the process dies of the same signal). After a SIGKILL the next start takes the
    file over when no one listens there, and the session's stop hook removes it (T303).
  - The unit's `ExecStopPost=` takes `WAYLAND_DISPLAY` out again; spec 34 (section 3, item 3)
    gives that to the unit, not to the compositor, so that it happens after a crash too.
  - It leaves, exiting 0 with its sockets removed, when logind removes its session or starts
    closing it (spec 34 section 3). The session is `XDG_SESSION_ID`, else the user's display
    session (letters, digits, `-` and `_` only); the compositor watches logind's record of it in `/run/systemd/sessions` with inotify,
    as `sd_login_monitor` does.
  - When it cannot take the seat at start (no logind session, or libseat refused), it exits with
    status 69 (`EX_UNAVAILABLE`, shown by systemd as `UNAVAILABLE`) and says why. Any other failure
    exits 1, a bad command line 2.
- **When nobody is using the machine** (T764, `src/idle.rs`):
  - A piece of the shell can ask to be told once nobody has used the machine for a time it names, and
    again at the first input (`ext_idle_notify_v1`, version 2). Dimming and locking are for the pieces
    that ask: the compositor only tells. Sleeping is the login service's, which is told too (below).
  - There are two kinds of request. The ordinary one is held back while something keeps the screen on,
    as a film does. The other counts input alone (`get_input_idle_notification`), for what should
    happen during a film too, such as the keyboard's light going out.
  - The time counts from the last input, or from the request when that is later. A piece that wants
    another time destroys its request and makes a new one.
  - What counts as input is every event of every device: keys (those the compositor keeps included),
    buttons, motion, scrolling, a touchpad's gestures and resting fingers, touch, a tablet. So do a
    lid that opens and a laptop folded back from a tablet.
  - What does not: a key that is held and repeats, a device plugged in or out, a lid that closes, a
    laptop folded into a tablet, and a window that moves or opens under a still pointer. A game controller is not known to the
    compositor: a game has to keep the screen on.
  - The session's return from another console is no input either, since a service can bring it back
    with nobody there. While another console is shown, this session has no input and its pieces are
    told so after their time.
  - Once nothing keeps the screen on any more (below, "Keeping the screen on"), the whole time starts
    again, so that a film that ends does not darken the screen at once on whoever watched it.
  - A film never wakes: one that starts with nobody there tells nobody that someone is back.
  - Asleep, the clock stands still, and waking tells nobody anything: the first input does. A piece
    that wants to know that nobody came makes a new request at the wake.
  - One timer serves all requests. It wakes the machine only to tell a piece that nobody is there:
    never while someone types, and never once everyone has been told.
  - It is offered to the shell's pieces only (below, "Security notes").
- **The machine sleeps by itself** (T1552, D430, `src/away.rs`): the login service puts it to sleep 2 minutes after
  every session said that nobody is there.
  - The compositor says so of its session once nobody has used the machine, and nothing has kept the screen on, for
    the time in `/run/rouge/sleep/idle-after` (or the file that `ROUGE_IDLE_AFTER_FILE` names): one line, a whole
    number of seconds, or `never`. The first input takes it back.
  - The base system writes that file, and puts a new one in its place when the charger comes or goes or the setting
    changes. A new time counts from when it comes. What was said stays said until somebody comes.
  - No such file, or another word in it, is `never`, with a line in the log.
  - After a wake that nobody follows it says so at once, also with `never` and while a film is on, so that the
    2 minutes count from the wake. A sleep that was called off is no wake.
  - It says at its start that somebody is there. One that hangs cannot take its word back, so its unit is watched
    while it says that nobody is there, and only then (`WATCHDOG_USEC`): after 5 minutes without a sign of life,
    of which there is one a minute, the service manager ends it and starts it anew.
- **Keeping the screen on** (T868, D241, `src/awake.rs`):
  - Any app may ask for it, with a surface (`zwp_idle_inhibit_manager_v1`). It holds only while the last
    frame showed that surface and the session has the screen. Hidden, covered whole, or gone, it
    holds nothing. One point of it left to see is seen.
  - It holds only while the person can be told of it and stop it: while a piece with `awake = yes` runs,
    is heard, and has read what it was sent. So nothing holds between two of its starts, nor before it
    has read its first state, nor once it has left its feed unread for 5 s, until it has read all of
    it. A request of the shell's own pieces needs no such piece.
  - Which app it is, is never the app's own word. In a sandbox it is the id the sandbox gave. A program
    outside one is the app its unit is named after, if the image has a desktop entry of that id: the
    unit it ran in when it connected (`app-ID.service`, `app-ID@….service`, `app-ID-….scope` or, for
    all that is in it, `app-ID.slice`, each with or without a launcher's name before the id). So what is
    started in a terminal is the terminal. Anyone else is not counted, and the log says so once for a
    connection.
  - The piece's state line carries `"awake":[{"id":"org.example.Video","stopped":false}]`: each app whose
    request holds now, or would if it were not stopped. It is the whole list at each change.
  - The piece says back, one line each, `{"awake":"stop","id":"…"}` or `{"awake":"allow","id":"…"}`. There is
    no answer but the next state line. A stop for an app that asks for nothing now, or has just gone, does
    nothing. An app that is stopped can be allowed at any time.
  - **The person's own hour** (the Control Center's "For 1 hour"): the piece says
    `{"awake":"hold","seconds":3600}`, and 0 to end it. An hour is the most that is taken. The compositor
    keeps the end, on the clock that counts sleep, so that it comes though the piece has gone; the state
    line says it while it runs, `"awakeUntil":1767040860000` (milliseconds since 1970). It names no app
    and needs no piece that shows it. Behind the lock, and while the session does not have the screen, it
    holds nothing, and afterwards what is left of it holds again. A closed lid and Sleep win. It ends with
    the session.
  - A stop is for the app, not for a window: it holds for all of its windows and connections, until the
    person allows the app again or the last connection of the app to the desktop has gone. Nothing else
    is looked at: an app that closes everything and comes back has quit, for the person, and if it asks
    again it is in the list again. A new connection that is taken before the end of the old one is seen
    keeps the stop, one taken after it does not. A stop outlives a restart of the piece.
  - One app has 64 surfaces that ask, at most; one more is not counted.
  - **An app that asks through the portal** (T1119) names no surface. The portal's service says which app
    it is, over `rouge_awake_v1` ([protocols/rouge-awake-v1.xml](protocols/rouge-awake-v1.xml)), and it
    counts while the last frame showed any window of that app. The rest is the same: one line in the
    list for both ways of asking, and one stop.
    - The service gets no answer, and what it said ends with its connection.
    - 1,024 such requests at once from one client; one more, and an id that is no app's, count for
      nothing. An app in a sandbox is not offered this.
  - It is about the screen only. A closed lid and the person's own Sleep win, whatever an app asked.
- **How each app is** (T662, `src/apps.rs`; the design is
  [app-states.md](../../kit/docs/proposals/app-states.md)), for the piece with `apps = yes`:
  - Its state line carries `"apps":[{"id":"org.example.Mail","windows":2,"answers":true}]`: every app with a
    connection here, whether it has a window or not. Which app it is, is found as above.
  - What is in no app's unit is a program by itself, one for each process, and is in a second list while it
    has a window: `"programs":[{"program":3,"app_id":"…","title":"…","windows":1,"answers":true}]`. The number
    is ours and never given again; the two strings are what its window in front claims. So is a program outside a
    sandbox whose windows all claim another app id than its unit's: a copy started in a terminal is not the
    terminal. At most 64 are told, the oldest first, and the focused one with them.
  - The focus says which of them it is: `"id"` or `"program"` beside the claims.
  - An app whose sandbox gave it no id, or one that is none, is in neither list, and its window has neither word.
  - **An app that opens** has `"opening":{"since":8123456,"late":false}`, with or without a connection. It
    begins with a token that opens something (`docs/activation.md`) and names the app
    (`xdg_activation_token_v1.set_app_id`), if the app has no window. `since` is in milliseconds of
    `CLOCK_MONOTONIC`. It ends as a window of the app shows, or one that took the token. After 10 s it ends
    by itself, or is `late` if such a window was made since it began and still waits to be shown.
  - One more token for that app gives it its 10 s anew, with a new `since`. If programs of the app connected
    since it began and the last has gone, it ends 1 s later, unless one connects again: some programs look at
    the display once, from a connection or a process of its own, before they really start.
  - A token of an app in a sandbox names nobody. 64 launches are known at once, and one of the shell's
    never goes for another's.
  - **Whether it answers** is the ping's word (above, "A window whose app is not answering"). An app is also
    asked as a token names it, and when the piece says so: `{"apps":"ask","id":"…"}` at a press on its icon or its
    menu, `{"apps":"ask"}` once a second while a list of the apps is open. The compositor has no timer of its own
    for it.
  - One with windows is asked, and judged, through the connections that have one, and each has to answer. One with
    none is asked through all of them, and one that answers is enough: there may be another that nobody reads.
  - A connection that only opens is not asked: it came less than 10 s ago, or has a window that never showed, made
    less than 10 s ago or since a launch that still goes on.
  - **A program is ended** with `{"apps":"end","program":3}`: SIGTERM, and SIGKILL 2 s later if it still runs,
    through the kernel's descriptor of the process, taken when it connected. It is the program that opened the
    connection: one that hands it to another is ended in its place. No app is ended here: those go through the
    person's service manager.
- **The control socket** is a development and test tool, off unless `--control` is given. It is
  `$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control`, made with mode 0600 (a `--control-path` outside
  `XDG_RUNTIME_DIR` is refused), and its start is logged as a warning:
  while it is on, any process of the user can read the screen without the user seeing it, which
  a guarantee of the product forbids ([spec 15](../../specs/15-desktop-guarantees.md)). It will
  not be on in the product in this form: reading the screen there needs a broker that asks the
  user. It speaks JSON lines, one request and one answer a line, and only reads: nothing in this
  stage injects input or changes the desktop, except `set_scale` (the display's scale, until there
  is a setting for it; the framework's checks use it too), `set_scrolling` (how far a finger's
  travel scrolls, the same), `set_touchpad` (the touchpads' settings, the same) and
  `set_desktop_corners` (the desktop's rounded corners, the same). Any process of the user can so make
  the compositor lay out and draw everything again as often as it asks: that is accepted, as it
  is the same user, the socket is mode 0600, and the product session never passes `--control`
  (the test image's session does). `frame_cost` says what a frame is made of (T1567; off unless
  asked, and it changes nothing drawn): `{"cmd":"frame_cost","mode":"pixels"}` counts the pixels
  of each element from then on, `"times"` our own time in each step of a pass, `"off"` ends
  either, and without `mode` it answers what was counted, with the layouts the screen's buffers
  may have. `test/frame-cost.py` reads it over nine scenes, headless or with `--read SECONDS`
  against a running session ([docs/proposals/frame-cost.md](docs/proposals/frame-cost.md)). With
  `ROUGE_COMPOSITOR_SCANOUT` set (off without it), an app over the whole screen is shown from its
  own picture (the same page); `test/scanout-check.py` checks it on a virtual card, with a build of
  the feature `scanout-check`. With `ROUGE_COMPOSITOR_SCREENS=all` (off without it), every
  connector with a monitor is a screen, side by side, the built-in panel first at the start, and
  screens come and go with their monitors; the last one to go stays for apps, dark
  ([docs/proposals/several-screens.md](docs/proposals/several-screens.md)); `test/screens-check.py`
  checks it on virtual cards, the lock on screens that come and go included (the same feature; no
  password can be typed there). It is a step of the workflow's `scanout` job (137 s with 162 checks,
  2026-12-26). The step ends green where no virtual card can be made and nothing was checked: read
  its line in the job's summary (`UNJUDGED`), not its color. The lights of Caps Lock and Num Lock go to
  every keyboard (T1795), also one connected later; `test/lights-check.py` checks them on such a card with keyboards
  made in software (uinput) and the console's keyboard switched off, a step of the same job. The check's `test_click`, `test_key`, `test_motion`,
  `test_scroll`, `test_axis` (one axis frame sent as given, past the feel: the toolkit check's,
  `test/toolkits/`, docs/toolkits.md), `test_hold`, `test_pinch`, `test_focus` (the keyboard on a window by its id, mapped or not) and
  `test_idle` (how often the timer for an unused machine woke, how many requests there are) and
  `test_units` (which unit programs are in and where apps are looked up, for `src/awake.rs` and `src/apps.rs`) and
  `test_lookup` (what is under the pointer, found the quick way and the long one, over the whole output) answer only on
  the headless backend started with `ROUGE_COMPOSITOR_TEST_INPUT=1`. `test_token` (an activation
  token for a press made there, so that a check's window opens in front) answers on every headless one.

  | Request | Answer |
  | --- | --- |
  | `{"cmd":"info"}` | pid, Wayland socket, backend and renderer, output (name, size, refresh, scale), whether dmabuf is offered, `grabs` (whether the pointer and the keyboard are grabbed) |
  | `{"cmd":"windows"}` | each window: id, title, app id, mapped, x, y, width, height, focused, `factor` and `own` (an app drawn smaller, above: its factor, 1 for any other, and its size in its own points), `untouched` (nobody has moved or resized it since it was placed: a change of scale places it again), `attention` (it asked to come forward with a token that opens nothing), `toolkit` (which one its client uses, or `unknown`), `dialog` (`parent`, the window it is a dialog of; `modal`; `held_by`, the dialog that holds it: ids or null) |
  | `{"cmd":"picture"}` | a header line `{"ok":true,"width":W,"height":H,"bytes":N}`, then the output as a PNG of N bytes; the client writes it where it wants |
  | `{"cmd":"display_properties"}` | Read only (T537; `src/display_props.rs`): `connectors`, each with its `name` (as `Interface-N`), `id`, `state`, `size_mm`, `properties` (each `name`, `kind`: boolean, range, signed range, enum, bitmask, blob or an object's kind; its `value`; the `range` of a range, the `choices` of an enum; a blob by its `size` only; `mutable` and `atomic`), `edid` (decoded below; null without one) and `crtc` (the CRTC driving it, null when none: `id`, `ours` when the compositor drives it, its `properties`, and its `primary_plane` with `id`, `ours` and `properties`); and `active` (whether the session holds the screen now). No probe is forced and nothing is set. `edid`: `size`, `version`, `checksum_ok`, `input` (`digital`; from EDID 1.4 `bits_per_color` and `interface`), `srgb_default`, `chromaticity` (`red`, `green`, `blue`, `white` as CIE 1931 x and y, to 1/1024), and `extensions`: a CTA-861 one with its `blocks` (`colorimetry`: the wide colour spaces it takes, among BT2020RGB, BT2020YCC, DCI-P3, opRGB and the YCC ones; `hdr static metadata`: its `eotf` list, SDR, PQ or HLG, and `max_luminance_cd_m2`, `max_frame_average_cd_m2`, `min_luminance_cd_m2` when stated; `hdmi vendor`: `deep_color_bits_per_pixel`), any other by its `tag` only (DisplayID is not decoded); `error` for what a short or broken blob does not hold. Headless, and while the thread for several screens is at work (the card is not read then): `connectors` empty and `why` |
  | `{"cmd":"scale"}` | `outputs`: for each output its name, `scale`, `scale_120`, `way` (`exact` or `shrink`), `drawn_at` (the scale composed at and told to clients), `whole` (what whole-number clients are told), `way_note` (why the way in force is not the one asked, when it is not), `size` in pixels, `logical` size in points, `usable` (the area windows are placed in, the reserving pieces left out: x, y, width, height in points), `pointer` (where it is, in points), `steps` (each 25% step from 1 to 3 and the scale offered for it on this screen), the `default` and `why`, `physical_mm` and `internal` |
  | `{"cmd":"set_scale","scale":1.5,"way":"shrink","nudge":true}` | the output's scale changed now: a number from 0.25 to 8 (kept in 120ths), or `"default"`; `way` (optional) `exact` or `shrink`, and alone it switches the way at the same scale; `nudge` (optional) moves the scale to the nearest the screen divides by (an output with no size is refused); `output` may name the output (there is one). Answers `scale` and the output as `scale` does; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"lock"}` | the order to lock. Answers as `lock_state`. While the screen is locked it does nothing, as a person's order does. Where `unlock` is refused, it needs a password that can be checked, as that does too |
  | `{"cmd":"lock_state"}` | `lock`: its `stage` (`open`, `locking`, `locked`, `opening`), `shown` (whether it may be said that the screen is locked), `in_front` (whether the session has the screen) and `may_open` (whether a permission to open is still kept) |
  | `{"cmd":"unlock"}` | opens it as the right password will. Refused unless the compositor was started with `--start open`, or has test input on |
  | `{"cmd":"touchpad"}` | the touchpads' `settings` (`tap_to_click`, `tap_and_drag`, `natural_scrolling`, `disable_while_typing`), their `default`, and `devices`: each touchpad's name and what the settings did on it (`applied`: true taken, false refused by libinput, null not offered) |
  | `{"cmd":"set_touchpad","tap_to_click":true}` | any of the four set now (true or false), on every touchpad, or `"default":true` alone for the defaults. Answers as `touchpad`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"scrolling"}` | how a finger's travel becomes scroll distance: `gain`, `v_half`, `top`, `v_grow` (speeds in libinput's units a second), the `default` of each, and a note on the units |
  | `{"cmd":"set_scrolling","gain":1,"v_half":130,"top":2.5,"v_grow":5000}` | any of them set now, the others kept: `gain` above 0 and at most 10, `v_half` from 0 to 10000 (0: the gain at every speed), `top` from 1 to 5 (1: no growth), `v_grow` above 0 and at most 20000; or `"gain":"default"` alone for all the defaults. Answers as `scrolling`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"grips"}` | where a window's frame resizes it (above, "Where a window resizes"): `out`, `inside`, `corner_inside`, `corner_reach` (points, or `"curve"`), `corner_min`, all in points, the `default` of each, and whether they are tinted (`show`) |
  | `{"cmd":"set_grips","out":4,"inside":3,"corner_inside":6,"corner_reach":"curve","corner_min":12}` | any of them set now for every window, the others kept: `out` from 0 to 16, `inside` from 0 to 12, `corner_inside` from 0 to 24, `corner_reach` from 0 to 64 or `"curve"`, `corner_min` from 0 to 64; or `"default":true` without them for the defaults. `"show":true` (with either, or alone) tints every window's grips where a press resizes it, the edges blue and the corners' diagonal orange, each pixel asked of the rule; `"show":false` takes it away; off at every start. The cursor over a still pointer follows at once; held until the session ends, not saved. Answers as `grips`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"alignment"}` | how a dragged window resists where it lines up (above, "A dragged window resists where it lines up"): `hold` (points of the pointer's travel), `pass_speed` (points a second), `gap` (points), the `default` of each, and a note on the units |
  | `{"cmd":"set_alignment","hold":32,"pass_speed":250,"gap":1}` | any of them set now, the others kept: `hold` from 0 to 200 (0: off), `pass_speed` from 0 to 5000 (0: speed never passes), `gap` a whole number from 0 to 4; or `"default":true` alone for the defaults. A drag in progress takes them at its next motion; held until the session ends, not saved. Answers as `alignment`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"desktop_corners"}` | the desktop's rounded corners: `radius` in points (0: off), `corners` (`all` or `top`), the `area` they round (x, y, width, height in points), whether they are `drawn` now (false when off or under a full-screen window), `square_px` (each round corner's square, a side in the output's pixels at its scale, to crop a picture of exactly them), `made` (how many times their pictures were made), `scale` and `radius_max` |
  | `{"cmd":"wallpaper"}` | what is behind everything (above, "The wallpaper"): `shows` (`gradient` or `none`), its mean `color` (null with none), the kept picture's `size` in pixels, how many were made since the start (`makes`) and what the last took (`made_ms`) |
  | `{"cmd":"feed"}` | the focused window's feed: `built`, the state lines built so far, and the `pieces` that have one (never a line's text) |
  | `{"cmd":"launcher"}` | the launcher's panel: whether there is a `surface`, it is `ready`, it is `open`, a key `waits` for it, and its process was `ended` for having none; and `shown_us`, the last 64 openings in microseconds, from the key's own time to the refresh that shows the panel (headless: the refresh a screen would show it at) |
  | `{"cmd":"set_desktop_corners","radius":16,"corners":"top"}` | either or both set now: `radius` a whole number of points from 0 (off) to 64, or `"default"` (off); `corners` `"all"` or `"top"`. Answers as `desktop_corners`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"frames"}` | the frame log: frames drawn since start, empty repaints, page flips, `ready_ms`, `first_frame_ms`, `first_flip_ms`, `first_window_ms`, `first_window_frame_ms`, the last 64 frames as [ms since start, µs to draw], and `sharp`: the last frame's enlarging filter, sharp (true) or smoothed, for the output's pass and the shrink way's picture (null: not drawn or not known), and `damaged_px`: the pixels damaged in the frames drawn since start (headless only; the sum of each frame's damage rectangles) |

  On the screen, the picture is the scene drawn again in full with the screen's renderer into a
  buffer of its own. The screen's buffers belong to KMS. Headless, it is the buffer the frames
  are drawn into.

  A client of it cannot stop or hold the desktop: nothing is written with the socket blocking. An
  answer is queued and sent as the client reads it, one request is answered a turn of the event
  loop, and the next waits until the last answer is sent. At most four connections are open; a
  connection is closed after 30 s without a request, or when an answer is not all read within
  5 s. One picture is made at a time for all connections together (the others are told `busy`),
  and none while the session is paused.

## Security notes

What a client can and cannot do today:

- **A session's id opens nothing for another app** (T423, `src/sessions.rs`): the app is part of the key, and it
  is what the sandbox or the unit says. A program outside a sandbox can pose as any app (D183), and would find
  that app's places if it knew a session's id: 32 letters and digits from the kernel's generator, in no line of
  the log, and in the compositor's file and the app's own.

- **What an app learns of the last session** (T426, `src/waiting.rs`) is the names of its own windows, in a session
  whose id it has. Nobody but the piece with `restores = yes` learns which apps there were.
- **Who can say that the session ends** (T426, `src/ending.rs`): the person's own programs and root. It stops the
  record until 45 s after the last call, and starts no app meanwhile; it ends nothing. A program of the person's
  could do more by itself.

- **Who a client is** (T609, `src/sandbox.rs`). The compositor offers `wp_security_context_manager_v1`:
  a sandbox hands it a listening socket with its own name, the app's id and the instance's, and
  whoever connects there is that app for as long as the connection lasts, whatever its windows
  claim. A name or id is printable ASCII with no space, 255 bytes at most; anything else is none, and
  the client is an app with no id. Each of its connections keeps the instance it came through. A client on the ordinary socket is a program of the person's,
  and a process the compositor started is the shell's. A context only takes from what a client may
  do. `windows` says it (`sandbox`: `engine`, `app`, `instance`, or null).
- **What it is offered** is one list, `src/globals.rs`: every client, every client but an app in a
  sandbox, or the shell only, which is also the rule for a global that is not in the list. It is
  asked when a client is told of the globals and when it binds one. What an app may have is the
  owner's to rule (D184, `docs/proposals/security-context.md`); until then an app gets what every client
  got before, and only the security context's own global and the use of another
  app's window handle (T664) are kept from it. Nothing privileged is
  exposed: no screen capture (screencopy, image copy), no virtual keyboard or pointer, no input
  injection, no output management, no session lock.
- **Connections and descriptors** (T609, `src/clients.rs`). At its start the compositor raises its
  soft limit on open descriptors to its hard limit, 32,768 at most; what it starts gets the
  limit it had itself. A process has at most 128 connections through the Wayland socket, and an app in a
  sandbox 512 with all its processes and all its sandboxes; one more is closed at once. An app is
  counted by what its sandbox says, the sandbox's name and the app's id; with no id, each context is
  one of its own. A process is the one that connected: a connection it hands on counts for it still,
  and the kernel may give its number again once it has ended.
  An app has at most 256 sandboxes listened to, those with no id 256 together, of 1,024 in all; each
  is two descriptors that no client is counted for. A sandbox's end is known by a pipe (either end;
  Flatpak gives the writing one) or a connected socket: anything else is refused, with a line in the
  log. Whoever made the socket has it too, and is in no sandbox: it is set not to block before each
  accept, which leaves the moment between the two; and one that is shut down is let go.
  No connection is taken once only 256 descriptors are left (a quarter of
  a limit under 1,024): those are for what runs already and for the shell's pieces. Whoever
  connects then waits in the socket's queue, which is looked at again each second.
  A pool of shared memory is one descriptor of the compositor's, whatever number of buffers it has,
  and a buffer from the graphics card one for each plane, for as long as a client keeps them or a
  surface shows them. No number of them is refused in ordinary use; when only
  the 256 are left, the process or the app whose buffers hold the most is disconnected and told
  why, if they hold 1,024 or more (or a sixteenth of the limit). The log names it.
- **How long a person has been away** (T764, `src/idle.rs`) is private (D184). `ext_idle_notifier_v1`
  tells it, so it is offered on the shell's connections only: no app has it, in a sandbox or not,
  installed or in development, nor does a program that apps start. No line of the log and no request
  of the control socket says it.
- **Keeping the screen on** (T868, D241, `src/awake.rs`) is every app's to ask for, sandboxed too, and
  never unseen: it holds only while a piece can show which app does it and stop it (above).
  - The name is certain for an app in a sandbox. A program the person runs outside one can put itself
    in a unit named after any app (D183), and is then shown, and stopped, as that one. It gains nothing
    but the wrong name: what it asked for is what any app may.
  - The piece with `awake = yes` is the only one that can write to the compositor on its feed. What is
    read there can take from an app what it asked for, give that back, or hold the screen on for an
    hour at most (again and again, as the person asks), and no other request is known there. Anything else, or a line of more than 512 bytes,
    ends the piece's side for writing in one line of the log, and nothing read together with it is done.
    No app keeps the screen on then until the piece starts again, as nobody could stop it. 4 KiB are read
    in one turn of the loop at most.
  - A unit's name is read from the kernel for the process that connected, held by a descriptor
    meanwhile (`SO_PEERPIDFD`), so a process number used again names nobody.
- **How each app is** (T662, `src/apps.rs`) is told to one piece of the shell, by its file, and to no app: which
  apps run, and what a window claims, is private.
  - That piece may write three words on its feed, under the rules above. Two have an app asked whether it
    answers, at most once a second each, whoever asks. The third ends a program that the piece is told of: one in
    no app's unit, by our number, never by its own. It gives that piece no new power, as it runs as the person.
    The signal goes through a descriptor of the process, so never to another that has its number since. An app
    in a sandbox and one with a unit cannot be ended so.
  - A program outside a sandbox can name any app in its token. That app is then told as opening for 10 s, if
    it has no window, and is asked once whether it answers. Nothing is ended for it.
  - A program outside a sandbox can put itself in a unit named after any app (D183), and is then told as that
    one. What its windows claim can only take it out of its unit's app, into a program by itself.
- **A touchpad's hold** (T449, pointer-gestures, offered to every client): a client that asks for
  a hold object learns, while the pointer's focus is one of its surfaces, that fingers rest on the
  touchpad without moving, whether one or two, and when they lift or start to move (the event
  times are libinput's, in milliseconds). Scrolling does not tell that: a resting hand sends no
  scroll. Delivery follows the pointer's focus, which a grab or a pointer lock can keep on a
  surface the pointer is no longer over. While the focus is elsewhere the client gets nothing,
  and no client can cause a hold. Holds of three or more fingers are not sent to any client.
  A pinch of two fingers (T1025) is sent by the same rules, to a client that asks for a pinch
  object: how far the fingers spread, turned and moved, and when they lifted.
- layer-shell, with which a client can put a surface above or below every window and take the
  keyboard while it is there, is offered only on the shell's connections: those the compositor
  made itself for the processes it started (`--shell`). An ordinary client, connected through
  the Wayland socket or a sandbox's, is not offered the global at all. The command lines come from the compositor's own command line
  (the session's unit), never from a client.
- **The focused window's feed** (T431, `src/feed.rs`) is given to the shell's pieces that ask for
  it only: a piece from the shell's folders whose file says `feed = yes`. A piece without it, a
  `--shell` command and a client never have it. Each gets one end of a socket pair as an
  inherited descriptor, its number in `ROUGE_SHELL_FEED`, beside `WAYLAND_SOCKET`; the
  compositor keeps the other end. There is no path on disk and no request that gives it: an app
  connected through the Wayland socket, or any process the compositor did not start as such a
  piece, has no way to get it. Who may read it is decided by how the process was started, never
  by what a client says it is. The piece's launcher (kit's `launch.mjs`) marks the descriptor
  close-on-exec and removes the variable before any of the piece's code runs, so that an app the
  piece opens has neither.
  - It carries lines of JSON: `{"feed":1}` (its version), then the state at the start, then one
    line a change: `{"focus":{"app_id":…,"title":…}}`, or `{"focus":null}`. The window is the
    mapped toplevel the keyboard is on; a popup or a subsurface is its window's. A surface found
    to be a layer surface (a piece's own, or its popup) changes nothing; anything else the
    keyboard is on (a window not mapped, a surface of no known role) is no focus, and a window
    unmapped or gone is no longer the focus. A reader ignores keys it does not know.
  - While windows ask for attention (T511), the state line names their apps:
    `"attention":[{"app_id":…}]`, each app once, 32 at most. With no such key none asks.
  - **Of an app in a sandbox, the app id is its sandbox's** (T2065), here and in `focus`, whatever its
    window says. So it can show no other app's name. If the sandbox gave no id, or none that is one, the
    app id is empty and no name is shown.
  - **One app, one name, on purpose.** LibreOffice has desktop entries of their own for its Writer and the
    others, and its windows name them. The menu bar says "LibreOffice" for them all. To show such an entry's
    name, the entry found by the window's word would have to belong to the same Flatpak, and the list of names
    does not say whose an entry is.
  - The title, and the app id of a program in no sandbox, are what a client claims, not an identity: such a
    program can call itself any app. Control characters (C0 and C1), U+2028 and U+2029 and the explicit
    bidirectional controls (U+202A to U+202E, U+2066 to U+2069) are taken out, then a title is cut
    at 512 characters and an app id at 255. U+061C, U+200E and U+200F stay, on purpose: they are
    ordinary marks of right-to-left text and cannot reorder anything across an isolate, and the
    reader draws the string isolated. Nothing more is taken out: zero-width joiners and tag
    characters are parts of emoji, combining marks are text. The cut is by character, so it can
    end inside a cluster.
  - The feed reports what a bar shows: two windows with the same app id and title, one after the
    other, are no line. If a piece ever needs the window's identity, that is a new key.
  - Its cost is bounded by the compositor: a change of a window without the focus builds nothing.
    The focused window's changes go from the loop's idle when no line went in the last 16 ms,
    else once at the end of those 16 ms (a timer): a bar is told a single change with no delay,
    and never more than about 60 lines a second, however a client sets its title (MEASURE). The rest is bounded too: a
    Wayland request is at most 4096 bytes, so a title is, and finding the focus scans the mapped
    windows. The control socket's `built` counts the sends prepared from the idle, not the line
    of an attach.
  - A piece cannot write to it (its side is shut for writing, but for those with `awake = yes`,
    `apps = yes`, `restores = yes`, `may_lock = yes`, a `launcher` or an `area`) and cannot hold the compositor:
    nothing is written blocking, and a write never raises SIGPIPE (`send` with `MSG_NOSIGNAL`).
    The compositor's own queue for a piece is at most the rest of the line being sent (at the
    start, the version line) and the latest state not yet started; a newer one replaces it, and
    one the piece was last given is not sent again. "Latest" is the latest when the line is
    started: a state waiting for a full socket can go out before a newer one is offered from the
    idle, in order. The first state a piece reads is the latest at that moment. The socket's
    buffer holds what it already took; the first write holds two lines. A writable watch left
    after the state went back ends at the next writable event; while one is set, the loop's
    report of an error or a hang-up drops the piece's end, also with nothing left to write.
    Otherwise a piece that closes its end while it runs is noticed at the next line sent to it.
    Our end is shut down before it is dropped, so the piece reads end-of-file at once.
  - While the screen is locked the feed says `{"focus":null}` and sends no title, and nothing that is typed. Caps
    Lock is held back too, and told as it stands once the screen opens.
  - The piece with `may_lock = yes` (one alone; T1516) has `"canLock"` in its state line: whether an order to lock
    is taken now. It can say `{"lock":"now"}`, which counts once for each press of the person's on that piece. So what
    it can do to the person is to have the password asked for after such a press.
  - Its limit: a piece runs as the person's user, so another process of the same user that can
    inspect it (ptrace, its descriptors under `/proc`) could read the feed through it, as it could
    the piece's display connection. What it tells, the app and title in front, is what a window's
    own bar shows anyway.
- **The system keys** (T555, `src/feed.rs` and `key_input` in `src/state.rs`) go to a piece whose
  file says `keys = system` as well as `feed = yes`, on that feed. The line is the piece file's, so
  a client cannot ask for it; in the image only a file of the two root-owned folders can say it.
  `--shell-folders`, a developer's option, replaces those folders and their ownership checks:
  whoever sets the compositor's command line already owns the session. It is never filled from a
  file or a variable that a user's process can write, and the session's unit never passes it. A
  feed given that way carries the focused window's app id and title and Caps Lock, not only the
  keys. One piece has the keys: the first, in the order the pieces start, that asks; another that
  asks starts with its feed and without them, in one line of the log.
  - The kept keys are XF86AudioRaiseVolume, LowerVolume, Mute and MicMute, MonBrightnessUp and
    Down, KbdBrightnessUp and Down, AudioPlay, Next and Prev, decided by the key's first-level
    symbol: no modifier changes who gets one (Shift+Play is XF86AudioPause on the standard
    layouts, and still the bar's). No layout we know puts another symbol at the first level of
    those keys.
  - They are kept from every client while the piece that takes them runs with its feed open, or
    is between two starts (its first included). Once it is left stopped (it exited 69), or while
    it runs with its feed closed (it closed its end, or the compositor could
    not wait for it: the piece then lives on without a feed, and is not started again for it),
    they are the focused client's again, said in one line. With no piece that asks, they are any
    client's keys, as before.
  - A kept key gives no client anything: its press records no serial of input (the serial a
    client presents for a popup's grab or a drag) and pings no window, and its release is not
    forwarded either.
  - A release goes where its press went. Each press writes, for its key code, where it went
    (forwarded, kept as a VT switch, kept as a system key), over whatever an earlier press of
    the code left; the release takes that record, and a release with no record is forwarded. So
    a press and its release go the same way whatever changed between them: the piece giving the
    keys back or taking them, a keyboard unplugged, a release that never came. At our Smithay
    pin the seat itself absorbs a second press of a key it holds and a release of a key it does
    not, before our decision runs, so the record and the seat's held keys move together: after a
    keyboard is unplugged with a kept key held, the seat still holds that code, and the next tap
    of it is absorbed whole (a lost tap, never a stuck key). The record makes this hold whatever
    a later Smithay does. The same record
    decides the releases the compositor sends when the session pauses, for a kept VT key as for a
    system key; Caps Lock is read again after them.
  - A key held while the focus moves is in no client's keyboard enter: at our Smithay pin an
    enter lists only the keys that were forwarded, so a kept key needs nothing of ours there, and
    no client gets a press it never sees released. The headless check is the proof at the pin,
    and fails if a move of the pin changes that: it holds volume up, then moves the focus by a new
    window and by a press, and reads the keys each enter lists.
  - A key is one line, `{"key":"volumeUp","repeat":false}` (names: `volumeUp`, `volumeDown`,
    `mute`, `micMute`, `brightnessUp`, `brightnessDown`, `keyboardLightUp`, `keyboardLightDown`,
    `play`, `next`, `previous`). Key lines are events, not state: each goes, in order, at once,
    not held to the 16 ms of the state lines, and after the first state; a state line is the
    latest only, so a reader must not infer an order between a key line and a state line. A
    reader slower than 25 lines a second is broken, not a case to serve.
  - A held level repeats, from the compositor, after 600 ms and 25 times a second
    (`"repeat":true`); mute and the media keys do not repeat. A press that reached no open feed
    starts no repeat. The repeat ends at the release, at a press of another system key, when the
    feed that was told goes (a piece started again under a held key is told no repeat of a press
    it never saw; the key stays kept until its release), when a keyboard is unplugged, when the
    session pauses, and after 10 s in any case, in one line of the log: a level's whole range is
    about 4 s of repeats. The compositor sees the session's pause and activation (through
    libseat), not logind's sleep signal; a sleep that does not pause the session is what the
    bound covers. The check shortens the bound with `ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS`,
    which is read only with `--headless` and `ROUGE_COMPOSITOR_TEST_INPUT=1` (as the check's other
    knobs): the screen backend never reads it, so nothing a user's process sets changes the bound
    on the real session.
  - Not checked by a machine, so the laptop's trial does it by hand: the releases sent when the
    session pauses (hold a level key, switch to another virtual terminal and back: no repeat is
    left, the window under it got no release of that key, and the bar's Caps Lock is right), and
    a keyboard unplugged (hold a level key on an outside keyboard and unplug it: the repeat ends
    at once). The rule those releases share with the ordinary release is unit-tested
    (`state.rs`, `release_decision`); the screen backend's two paths that call it are not.
  - For a piece that does not read, at most 32 key lines wait; past that the oldest goes, in one
    line of the log until the piece's queue empties again. A key pressed while no such piece runs
    (between its starts) is lost: nothing but the levels' own services owns them, so nothing
    changes them behind the bar's back.
  - Two keyboards holding the same key: the input backend passes on only the first press and the
    last release of a key over all keyboards (`udev.rs`, the seat's count), so a kept key is
    pressed and released once. The check's test input (`test_key`) does not go through that gate;
    that is the test's own business.
  - The state line of such a piece also says `"capsLock"`, true while Caps Lock is on, as the
    keyboard holds it after each key. Caps Lock itself reaches the focused client as any key. A
    piece without `keys = system` has no `capsLock` and no key lines.
  - A piece hands the feed's descriptor to nothing it starts: kit's launcher closes it before the
    piece's code runs. A piece not built on the toolkit must do the same.
- **The launcher's panel** (T972, `src/launcher.rs`; why it is so is in
  `kit/docs/proposals/launcher.md`) is a layer surface of the shell that is always drawn. The
  compositor keeps it off the screen, and shows it itself at Command-Space: it asks nobody, so the
  panel is there at the next refresh and has the keyboard before the next key, also while the shell
  is busy. A frame already handed to the screen when the key comes stays for that one refresh, without
  the panel, or with it as it closes.
  - It is the surface whose namespace a piece's file gives (`launcher`), made by that piece's process
    that runs now. A client cannot ask for it, and another piece's surface of that name is an ordinary
    one. The panel of a process that ends is let go with it, whatever still holds its connection.
  - Kept off the screen, it is out of the output's layer map: not drawn, not under the pointer,
    never given the keyboard, not counted as seen. It is still told its size, the scale and that it
    is on the output, and it gets its frame callbacks, at most one a refresh and only for what it
    commits. So it can draw what changed before the key is pressed. Presentation feedback is answered
    `discarded`, and a popup is dismissed at once.
  - It stands in the middle of the display, whatever edges it asks for and whatever the bar keeps, at
    the size it asks for, or the display's where it asks for 0.
  - It is ready when it has a buffer, asks for the keyboard exclusively and is on the top or the
    overlay layer. The shell asks for no keyboard to have it taken away, and for it again when it is
    ready for the next time.
  - The key again, a press outside, the shell, the end of its process and another surface that takes
    the keyboard exclusively (a system prompt) close it, and its popups with it. The press outside does
    nothing else, as with a menu. The keyboard goes back to the window that had it, and to nobody if
    nobody had it (after a press on the desktop, T1059); the same after a system prompt. A mouse button held
    on the panel then stays the panel's to its release.
  - The key is the person's press: activation tokens made before it open nothing after it. It gives
    no client a serial, and its release is not forwarded. An open menu closes first. While another
    surface has the keyboard exclusively, it does nothing. With no such piece, or once it is left
    stopped, it is any client's key again, in one line of the log.
  - With no panel ready, the key waits, and the panel opens when it is ready. While a mouse button is
    held it waits too, for the release of the last one: a drag, a first click and a press end where they
    began, and the panel opens over what they did. Another key, a button, the way out or the key again
    take it back, and after 10 s it opens nothing. A modifier or a system key (the volume) does not. If
    no timer can be set, the key does not wait, and the log says so.
  - If there is still no panel 2 s after the key (or the release), and 2 s after the first picture of
    anything the process drew, the key is dropped and the process is ended. It starts again as after any
    end. That happens once, and not again until a frame with a panel went to the screen: a launcher that
    is broken for good must not take the bar away at every press. From then on the key writes one line in
    the log. A process that has drawn nothing yet is starting, and is never ended for this. The check
    shortens the 2 s, and the 10 s to five times that, with `ROUGE_COMPOSITOR_TEST_LAUNCHER_MS` (headless
    and test input only).
  - Its piece's state line on the feed carries `"launcher":"closed"` or `"launcher":"opened"`, from the
    first line on: this compositor keeps the panel off the screen until the key. Under one that says
    nothing, the piece makes no panel, which would be on the screen at once. A state is never dropped,
    and the latest replaces one not yet sent: `"launcherOpenings":3`, how often the panel was on the
    screen, tells of one that came and went between two lines. `{"launcher":"wanted"}`, a line of its
    own, is for a key that found none ready: an event, in order with the key lines, and under the same
    bound.
  - The piece can say one thing back, `{"launcher":"open","opening":3}`, when an app that it started at that
    opening (`launcherOpenings`) did not open, and once it has read that the panel is closed. The panel then
    comes back to say so, with its next picture or 50 ms later, only while nobody has the keyboard for that
    app, nothing was typed and no mouse button is held (T455, below). Any other line ends its side for
    writing, as for the keep-awake piece.
- **Nobody has the keyboard while an app opens** (T455, `src/opening.rs`): from a good token that a piece
  of the shell gets for a press on one of its own surfaces (the launcher, the strip), until the window
  that the token brings forward, for 5 s at most, counted from the press.
  - The window behind is drawn as not active. The feed names it until another has the keyboard, so that the
    bar does not change twice. What is typed goes to no window and is dropped. It is no press, so the
    token stays good. The compositor's own keys act as always.
    That is so from the token on, also while the launcher's panel is still there.
  - Escape, a button, the launcher's key, a VT switch, the session's pause and the end of the 5 s give the
    keyboard back to the window that had it, where it stands, or to the next one if that one is not on the
    screen. A button acts first on what is under the pointer, which may take it. A system prompt takes it at
    once, and it goes back after; a token asked for under one starts none of this.
  - Another window that opens meanwhile stays behind, as asking for attention, also if the one that had the
    keyboard is gone. If nobody had the keyboard before, it takes it, as in 6 below.
  - A modal dialog that opens meanwhile over the window behind does not take the keyboard. It has it in that
    window's place once the keyboard is given back (T664).
  - The second press of a double click on an app in the launcher reaches nothing, nor does its release: the
    panel has gone, and it would fall on the window behind. It is one by the rule of a bar's double press.
  - A press starts this once. A menu that closes meanwhile gives the keyboard to nobody, whatever it was of.
  - An app's own token starts none of this. The check shortens the 5 s with
    `ROUGE_COMPOSITOR_TEST_OPENING_MS` (headless and test input only).
- A client cannot take the keyboard, and with it the clipboard, by opening a window
  (`src/activation.rs`; `docs/activation.md`). Seven new windows still get it:
  1. one with a good token (below);
  2. the first of a program that the person's last press started;
  3. one of the app that press went to, once; not for a press that was typing;
  4. one of the app that has the keyboard;
  5. one of an app whose window went with the keyboard, once, within 10 s of the last that went and
     with nothing pressed since (a splash screen, then the app's window);
  6. any, when nothing has the keyboard;
  7. a dialog of the window that has it, whichever app the dialog is of, unless the person is typing
     there. A dialog of another app's window gets it by none of 3, 4 and 5.

  Any other opens directly under the window that has the keyboard, or a dialog directly over its
  parent, and is marked as asking for attention. **Not before the person's first press or key** in the
  compositor's session (T1523): what a session's start brings back by itself, behind another window,
  is not marked, though a client that asks outright with a token that opens nothing is. The pointer's
  movement is no press. A window is not focused when it maps while a menu
  or a move holds the input, and a maximize does not raise or activate a window in the background.
  - What stays open: when nothing has the keyboard (after a press on the desktop, or once the last
    window is closed), any client's new window takes it.
- An open window comes forward by itself only with an activation token (xdg-activation,
  `src/activation.rs`; the rule and its reasons are in `docs/activation.md`). A token stands for
  the person's last press, a click or a key: it is good once, for at most 10 s, and only while
  that press is still the last one. A request that names no such press gets a token that looks the
  same and opens nothing; a window that uses one keeps its place and is marked as asking for
  attention (`attention` in the control socket's `windows`) until it has the keyboard. At most 16
  tokens are kept for a process, whatever its connections, or for an app in a sandbox with all its
  processes, and never more than 1,024 in all (a good one then takes the place of one that opens
  nothing), a minute at most; one that was made for no press goes with its client. No line of the
  log holds a token.
  - A program that the app with the last press started after that press asks as that app would: a
    command typed in a terminal (`src/launched.rs`; "Started by another app" in the same note). Who
    started whom is read from `/proc` by a thread of its own, once, when the program connects.
- **A dialog may belong to another app's window** (T664, `src/foreign.rs`, `src/dialogs.rs`;
  [docs/proposals/foreign-dialogs.md](docs/proposals/foreign-dialogs.md)). An app gives out a handle of
  its window (`xdg-foreign` v2, every app); a program outside any sandbox uses it to put a window of its
  own above that one. The file portal does so with Files.
  - **A handle** is 32 letters and digits from the kernel's generator, and is in no line of the log. It
    ends with its window, when its app withdraws it, or with its app. A process, or an app in a sandbox,
    has at most 64 given out and 64 in use; past that one opens nothing. It gives no picture, size, place
    or name.
  - **A modal dialog holds its window** (`xdg-dialog`): no press, scroll, hover or drop reaches it, and it
    is not given the keyboard. A press on it brings the dialog forward, and so does its close button. Its
    bar, its edges and zoom still work.
  - **The hold is worked out each time and never stored.** It ends when the dialog closes, drops its mark
    or its parent, or when its app does not answer for 3 s; a press on the held window asks the dialog's
    app too.
  - A window's dialogs stay above it and come forward with it. A modal one opens over its middle and moves
    along with it.
- **A window that is opened again is where it was** (T423, `src/sessions.rs`, `src/places.rs`, `src/record.rs`;
  [the design](../../kit/docs/proposals/restoring-apps.md), step 1). An app names its windows with
  `xdg-session-management` v1, every app, and restores one by its name before its first commit.
  - **What comes back:** the size, which the window is offered with its first configure in the bounds that it
    sets itself; the place; and whether it was maximized or full screen, with where it goes back to. What the
    app then draws is taken as it is. A named window that its app hides and shows again comes back the same way.
  - **In another room** (a smaller screen, another scale) it is fitted, at the same proportion of the room. The
    place that is kept stays the old one until the person moves the window or its app gives it another size. So
    it is where it was once the first screen is back, also if its app drew a little less than it was offered.
  - **Until the person moves it,** a change of the room places it again. At a sign-in a window may come before
    the shell's bar.
  - **Whose a session is:** the app that its sandbox or its unit names. A session of another app looks like one
    that nobody knows. Programs in no app's unit are one, and of an app that its sandbox gave no id nothing is
    kept. A program that an app starts in its own unit counts as that app.
  - **A dialog** has no place kept and takes none. It goes over its window.
  - **Limits:** a name of 128 bytes, 16 sessions and 64 places for an app, 500 places for all. Where there is no
    room, the place of the closed window used longest ago goes: of the app that filled its share, or of all. The
    place of an open window never goes; with no closed one to make room, the new one is not kept. No app is told.
  - **The file** is `windows.json` in the compositor's state folder ("Run"): app ids, sessions' ids,
    names and numbers, never a title or a path. It is written aside, synced and renamed by a thread of its own,
    at most every 2 s while something changes, and once more as the compositor ends, for 1 s at most. A write that
    failed is made again at the next change, or at the end. One that was read and not understood is put aside as
    `windows.json.unread` (then `-2`, to `-8`). One that could not be read at all is left alone, and nothing is
    written that time. With no folder, places are known until the compositor ends.
  - **Before the file is read** an app that asks for its session waits for the answer, and so does each window
    that it restores by name with its first configure: for 5 s at the most, and then they open as new ones. The app
    keeps its session's id, so its other windows have their places once they are read.
- **The windows of the last session come back** (T426, D242; `src/restore.rs`, `src/entries.rs`, `src/guard.rs`;
  [the design](../../kit/docs/proposals/restoring-apps.md), step 3). After every end of a session, and other
  makers' apps too. The compositor decides, and the shell's piece with `restores = yes` starts the apps.
  - **What is written** beside the places, in the same file: each open window of an app, from the front to the
    back, with its place and whether it had the keyboard; and the person's setting. No dialog, and no program
    that is no app. Of an app that names its windows, those that have a name or had one. Of another, the one in front.
  - **Only a window that a person has seen** (T2165): 50 by 50 points of it or more, once in the session, in a picture
    that the display was given, and not covered by another window, as far as that one says that it is opaque, nor under
    the lock or at the sign-in screen. Once is enough.
    One that came back by itself and was not seen since counts too, while it is that large. A window that its app
    closes and opens again under the same name is a new one, and counts once it is seen. Whether a picture has anything
    in it is not asked (that would mean reading its pixels), so a fully see-through window counts.
  - **Who tells an end:** the login service (a shutdown or a restart) and the account service (a sign-out). The
    record is frozen at their word, so the apps may end while the compositor is still there. A bare stop of the
    session's unit is told by neither and may lose windows: only those that went in its last 5 s still count.
  - **The order:** first the app that had the keyboard, alone, then the others from the front to the back, two at a
    time. The next one is started as a window of the one before shows, as that one is over, or 3 s after its
    start. A window that has not shown 60 s after its app's start is given up. An app that nobody has started
    after 2 minutes is offered.
  - **A window that comes back** goes under those that were in front of it and all that the person has opened or
    used since, and asks for no attention. Only the one that had the keyboard may take it: if nobody has it, the
    person has not pressed elsewhere, and no key is down. Behind the lock it has it as that opens. One that the
    person's own press asked for comes forward as any window does, by a token or by its app's name (T1396).
  - **An app that names none** has its first window where the one was, at a size of its own. So has a window whose
    place had to go for another's while it waited.
  - **An app asks which of its windows are to come back** (`protocols/rouge-restore-v1.xml`, `src/waiting.rs`), and
    says when it has made those that it brings. It has its turn by asking, or by a window that shows. The answer
    waits until it is decided what comes back, for 5 s at the most. An app in a sandbox is not offered this for now,
    and starts as ever: whether an app of another maker is told is open.
  - **And which it may still be asked for at all** (T1771, `get_held`, since version 2), so that it can let go what
    it keeps of the others: all that is held here or may stand in the file, a write that is not done or that failed
    included. Asking takes no turn. When that is not known, `unknown` says so, never an empty list.
  - **Nothing is started before the session is in front** for the first time with its input devices open: after a
    sign-in it starts behind the sign-in screen.
  - **What is offered instead** is told to the same piece, for 7 days: after a fault while they came back, or the
    third fault within 10 minutes; with Shift held as the person signs in; and when the record was read only after
    the person had begun (a window is open, something was pressed, or 5 s went by). The first picture waits for it
    100 ms at the most. The 7 days are by the date at the start, and by our own time from then on; a day that lies
    ahead counts as today. An offer that was taken is written as one until each window is here or the session ends.
  - **On the feed** its state line carries `"restore":{"on":true,"start":["org.example.Mail"],"offer":[]}`: the
    setting, the apps to start now, and those that are offered. A `failed` gives up only what still waits:
    for an app whose windows are all here it changes nothing. An app is in `start` until the piece says
    `{"restore":"started","id":"…"}` or `"failed"`. The person's words are `"open"` and `"dismiss"` for the offer,
    `{"restore":"setting","on":false}`, and `{"restore":"end","on":false}` for an end after which nothing is to come
    back (`src/feed.rs`).
  - **The guard** is `guard.json` beside the record, written and synced before anything comes back. One mark in it
    says that windows come back: from before the first app may start until a minute after the last window, and after
    a fault until the record on the disk says that they were set aside. The other says that the compositor runs. An
    end on purpose takes both out, once the record is written; one that nobody told in the middle of a restore only
    the second. A mark that is to be set is written before the record. If the guard cannot be written or read,
    nothing comes back by itself.
  - **What the two files should say** at any moment, and which is written next, is decided in one place
    (`src/disk.rs`), from what is known then. What became of a write is a part of that. Its tests are a table of the
    states and a walk over every sequence of nine events, with the power gone after each.
  - **Shift** (`src/devices.rs`): the kernel is asked which keys are down as the keyboards are opened, which is as the
    session comes to the front. It counts only where the permission of the start ("The lock", `lock::Permit`) says
    that a person has just signed in.
- **The session's end is told to the compositor first** (`src/ending.rs`, `src/login.rs`;
  [spec 34](../../specs/34-session.md), section 5). What is open then is written, and that the end was on purpose,
  and whoever told it is answered once both are on the disk: the account service after 0.8 s at the most, the login
  service after 2 s. Nothing that goes afterwards changes it. The person's word on it (`"end"`, above) counts, after
  it and up to 45 s before, and so does a second word of an end, which adds what opened since the first.
  - **At a sign-out** the account service calls `com.rougeos.Session.Ending()` on
    `$XDG_RUNTIME_DIR/rouge-compositor/session` (varlink; the folder is the person's alone).
  - **At a restart or a shutdown** the login service tells whoever holds a line there ("delay"). It may take that
    back, and then all goes on. If it goes itself, or the bus, the end stands. It is followed by its
    connection on the bus: one that starts again is asked whether the machine stops already, and for a new line.
    With no answer within 10 s all of it begins again on a new connection.
  - **If the compositor is still there 45 s after the last word,** it goes on, and offers what went meanwhile. (A
    person's programs have 30 s to end, and the login service waits for 5 s before that.)
  - **When only the compositor is asked to stop,** an app that went in the 5 s before counts as open, however it
    ended, with those of its windows that were still to come, but for a window whose close button was pressed. It
    waits for the disk for 1 s then: on one that takes longer, that end counts as a fault at the next start.
  - In a session only (`NOTIFY_SOCKET`): nested and headless there is neither the socket nor the line.
- A surface's parents are walked by the compositor, at most 32 of them (`new_subsurface`, state.rs;
  `surface_parents`).
- A popup's parents are walked by the compositor, at most 32 of them, and none may repeat
  (`popup_refused`, state.rs; `popup_parents`).
- A popup's grab (the keyboard and pointer for a menu) needs recent input: the serial of a key or
  button event that this client was sent, among the last 16 and since the keyboard last came to
  it (a client's serials are forgotten when the keyboard focus moves to another client), and the
  client must have the keyboard or the pointer at that moment. The popup's root must be shown,
  and neither the keyboard nor the pointer grabbed by anything else (a nested menu of the client
  holding the grab is allowed). A refused grab dismisses the popup. When a grabbing popup goes
  (its app closed it, Escape in a menu, or the app went), the keyboard goes in the same turn to
  what is under it, the menu below it or its window, and once no grabbing popup is left the
  pointer's grab ends too. A key and a click right after a menu closes then reach the window.
  Smithay's popup grabs, at the pin in `Cargo.toml`, look only at their next key or pointer event,
  so `popup_gone` (state.rs) moves them at the popup's destruction (T583; `popup_keyboard`). A
  submenu keeps the keyboard's grab whatever serial it grabs with, and the window is told no
  leave or enter as it opens (the order of the grabs in the `grab` handler; docs/upstream.md).
  A button that was down as the grab began is followed as before it until it is let go, or its
  press is ended for the client (a dialog that holds the window, a drag, a move or resize, the
  take-out, the lock), however the menu ends: while nothing of the client is under the pointer, the events go to the surface it
  was pressed on, the release with them, so that a menu pressed open and dragged away hears it let go (`held_menu`).
  A press outside a menu chain, on another app's window, on a shell piece (the bar) or on
  nothing, dismisses the whole chain and is consumed, as in the classic interface (D63): no client
  gets it or its release, nothing is activated or raised, and the keyboard is on the menus' own
  window, which stays the active one. The next press there is a first press like any other. A
  press on the menus' own app goes through the grab to it, and the app decides. A wheel turn
  outside the menus' app while a menu is open reaches no client (the grab gives the pointer's
  focus to no surface outside its client) and leaves the menu open; that is kept as it is. Touch
  has no path in the compositor yet, so none of this applies to it (T583; `popup_keyboard`).
- **A bar's menu** (T879; `bar_menus`): a popup out of a layer surface that never takes the keyboard.
  While it is open the active window stays active, and the shell's feed says nothing new. However
  the menu ends (its app closes it, a press outside, a change of scale, the surface or its process
  gone), the keyboard goes back in that turn to the window that had it, also under a dialog of its own,
  never to the bar (`keyboard_after_menu`). If no window was active as it opened, none becomes so. The press that
  opened one title's menu opens the next title's too, though the keyboard was the window's between
  the two: a bar's presses are kept over that, which only the shell's clients can use.
- The keyboard goes to the focused window only, and the pointer to the surface under it. A click
  focuses the window the hit surface belongs to. A client learns of another's content only through
  what the data device carries: what is copied, when the person pastes (below), and what is dragged
  over it.
- **An app gets what is copied when the person pastes, and not before** (the owner, 2026-12-26, T781;
  `src/pasted.rs`; `pasted`). An app with the keyboard is told that something is copied and in which
  types, as everywhere. It gets the content right after a press in it, and an empty answer at any
  other time. No app says which press was a paste, so this goes by any press.
  - A press is a key that is no modifier, or a button, that was sent to the app; also the click that
    brings its window to the front. It counts while it is held and for 5 s after its release: an app
    that has to wait for the processor asks seconds after a real paste.
  - It ends when another app gets the keyboard, also if the pressed app never had it, and when the
    screen is locked. It does not end while nobody has the keyboard, as for a moment when a dialog
    closes in which Paste was chosen.
  - An empty answer is no error: the descriptor is closed with nothing written. Toolkits keep it for as
    long as the offer is the same one, so the app is offered the copy again just before its next press.
  - The compositor holds the copy (the library gives an app's copy on by itself). The app that made it is
    told once that it is replaced. One that it takes back, or that goes with it, is offered to nobody.
  - What is dragged is not under the rule: Qt, Firefox and Chromium read it while it is still over them.
  - Apps that read by themselves get nothing then: a page or an Electron app on a timer, a download
    app that looks for copied links until something is pressed in it, `wl-paste`. All X11 apps are one
    app here, and a press in one window of an app counts for all of them.
  - An app that has copied something and does not read what it is asked has 64 requests waiting at
    most; the next ones get the empty answer. So do those after the 256th for one press, or in one
    second of a press that is held. The apps tried ask once for a paste.
  - An app that makes its data device while it has the keyboard is offered what is copied then.
  - Each offer holds the names of the copy's types until the app destroys it. An app is ended when the
    offers it keeps would hold more than 64 MB; the longest list found is 2 KB.
  - Not built, with their place in `may_read`: an app the person allows, and the desktop's own history
    (T743). Paste chosen for an app in the bar is to count as a press of it. So is a touch or a pen's tap,
    which reach no app here yet: whoever adds them calls `Presses::went_down` and `went_up`, and
    `copy_again` before the press is sent, as the keys and the buttons do.
  - The log says once a minute that an app got an empty answer, and why, never what is copied. The
    check shortens the 5 s with `ROUGE_COMPOSITOR_TEST_PASTE_MS` (headless and test input only).
- A client's cursor surface is drawn only up to 256 logical pixels a side and 32 surfaces; a
  cursor's or a drag icon's tree is never walked past 32 surfaces (to tell them a scale).
- A cursor that is a picture from our theme (T106, D218; docs/cursors.md, "Pictures from our
  theme") is drawn as our cursor of that kind: exactly what the client gets by naming the shape
  through cursor-shape, which every client may do. It is consulted only where the client's own
  cursor surface is, while the pointer's focus is that client's. It grants nothing and changes no
  focus, grab, keyboard or pointer position; a client that sends matching pixels on purpose gets
  our cursor and nothing else. The pixels are read only from a wl_shm ARGB8888 buffer of one of the
  theme's frame sizes (at most 84x120, checked before anything is read), once a commit, row by row
  into a buffer made once at start, inside Smithay's guarded access to the pool with the
  painter's discipline (`painter::pool_read`: bounds from the buffer's own offset, stride and
  height, checked against the pool; copies only); a pool made smaller under it is read as zeroes
  and the client is disconnected by Smithay. They are hashed with a key random for each start, so
  no client can make another picture collide with a frame of ours. dmabuf, other formats, turned
  buffers and cursors of several surfaces are drawn as sent. Its frame callbacks and buffer
  releases are the same whether it is recognized or not; what a client can learn is that a
  picture is one of ours, which the theme on the image says anyway. The theme's files are read
  once at start, from the image: plain files only, each at most 4 MB, opened once without
  waiting, with offsets checked and images that do not share bytes; a picture of two kinds or
  hot spots is no one's. `ROUGE_CURSOR_RECOGNITION=off` turns it off. The cursor debug mark
  (`ROUGE_CURSOR_DEBUG=on`, or the control socket's `cursor_debug`) is our own drawing, never a
  client's.
- A client that stops reading for a while (`src/behind.rs`, T1486; step `behind`): an app busy
  with a large file, under a moving pointer. The kernel's socket buffer takes about 280 sends,
  and wayland-backend (0.3.17) ends a client whose own store is full.
  - Its store is 32 KiB once it has had the pointer or the keyboard (4 KiB until then). Once its
    socket is full, movements take half of it and it is sent no more (pointer motion,
    scrolling, gesture updates, a drag's motion): about 580 motions or 300 scrolls, divided by
    the wl_pointer objects on its connection, each of which gets them all. So a short stall
    loses nothing, such as a drawing app's stroke. A client that reads gets every movement.
  - The other half is for what the person does meanwhile, some 600 presses and releases.
    Buttons, keys, drops, a scroll's stop, enters and leaves are never held. The place it has not
    been told goes first, as a press or a drop carries none. A window the pointer has left is owed
    nothing.
  - While its socket is full it is watched for room, once at a time, so that what was done
    reaches it, with the present place, as soon as it reads again. Nothing wakes the loop
    meanwhile.
  - What it asked for and has not read that is a descriptor of ours (a keymap, a format table)
    counts with what its process or app holds (`src/clients.rs`, `relieve`).
- Floods. A client that never reads is disconnected when its store is full. What is kept for it:
  the store, 32 KiB at most, and the kernel's buffer (about 210 KiB as the kernel counts it); for
  an app's 512 connections, 16 MiB of store. Commits to surfaces that are not shown draw
  nothing, and a frame with nothing to draw is paced at the output's rate. What is not bounded:
  the number of objects a client creates (surfaces, subsurfaces, buffers, popups) and the memory
  they hold; per-client quotas are a later stage. A window's subsurfaces cost linear work a frame
  (T377, T563: 6,000 opaque ones stacked over a rounded corner draw within twice the time of the
  same in the middle of the window; one wholly behind an opaque one of its window is left out of
  the scene). Each commit walks the windows' list and the popups' list, so a client with
  thousands of windows makes every commit slower (not measured).
  - The lists a surface sends are bounded, and the lists an app's surfaces send are bounded
    together (`src/damage.rs`).
  - The list of types a copy or a drag announces is bounded: the first 256, and of those as many as
    come to 16 KiB with their names (`src/copied.rs`, T1008; step `copied_types`). It still pastes.
    The longest lists found in real apps are 30 types and 1,076 bytes.
- No panic a client can cause is known: arithmetic on client numbers saturates. The check runs
  the `checked` build, with overflow checks on, so that an overflow we missed fails the check;
  the product binary is the release build, where such an overflow wraps, so a client that caused
  one would misplace a window, not end the session.
- The control socket (above) reads the screen and is off unless asked for.
- The painter's global, `rouge_painter_manager_v1`, is offered on the shell's connections only,
  as layer-shell is, and the compositor treats the painter as hostile all the same. There is one
  painter: a client binds the global once in its life (a second bind, even after a destroy or
  after being replaced, is an error), and a bind by another client replaces the painter,
  whose questions are dropped and whose requests are ignored from then on. Anything a painter
  sends that it was not asked, or not as asked, is a protocol error (codes in the XML), one log
  line, and the client is gone; the shell's restart rule (a longer wait each time) bounds
  a painter that keeps doing it. That covers a serial never asked, a piece of the wrong size, over
  its kind's bound (a shadow 512x512 pixels, a title 2048x128, a bar's middle 1024x128, others
  smaller), in another format, not shared memory, with numbers out of range for its kind, or whose
  pool was made smaller; a bad set name (1 to 64 letters, digits, `.`, `_`, `-`); more than 4
  hellos in 10 s; a second bind. Sizes are checked before a byte is read; the copy goes into
  memory allocated before the pool is touched, by raw copies, and the buffer is released at once.
  The painter has at most 32 questions open, closed after 5 s by one timer; at most 16 of them are
  titles, so that an app that changes its title without end leaves the rest to everyone else, and
  the piece that has waited longest is asked first. A question counts until it is answered or its
  time is over, also when nobody wants the piece any more: the painter still paints it. The store holds at
  most 104 MiB (its worst case: two sets of 48 pieces of 1 MiB and a spinner's sheet each; a
  desktop uses a few MiB), pieces
  not shown dropped first; a piece it cannot hold is refused, as one the painter fails or is late
  with: its fallback is drawn, the set comes in without it, and the same painter is not asked for
  it again (T867). Strings from the painter are
  logged escaped, then cut to 256 bytes; a title is at most 512 bytes and only ever drawn as text.
- Reading a client's shared memory. Our code reads a client's pool in two places, both through
  Smithay's `with_buffer_contents`: the painter's pieces (`painter.rs`, `copy`) and the pointer's
  pictures it may recognize (`recognize.rs`, `read`). A window's corners are cut from what the
  renderer itself draws, on both renderers (T563), not from the client's memory. A pool the
  client makes smaller under us raises SIGBUS; Smithay's handler maps zeroes over it and marks the thread-local
  `SIGBUS_GUARD`, which `Pool::with_data` (src/wayland/shm/pool.rs at our pin, ffdc374943c7) reads
  after our closure returns, and then reports the pool as bad (and posts `wl_shm.invalid_fd` to
  the client). The guard is a plain cell, and the compiler knows nothing of the handler: it may
  move the guard's setting or reading across our copy, or reuse the value it stored (seen once,
  in the painter's check B6). So both copies go through one helper, `painter::pool_read`: a fence
  before the copy and one after, and an opaque barrier between (`black_box`) that makes the cell be
  read again; the copy is raw into our own memory, and nothing else is computed from the pool
  (whether a piece is opaque comes from the buffer's format, kept apart by Smithay). Only the
  library can make this airtight (a volatile or atomic mark); if a detection were still missed,
  the copy read the handler's zero pages, never other memory. When the pin moves,
  `Pool::with_data` is read again. Everything else that reads a client's buffer (the renderer's
  import of shared memory, cursor surfaces) is Smithay's own code, not ours; the shape protocol's
  regions are not shared memory.
- **The shrink way's limits, accepted** (T292, the second outside reading):
  - A surface hidden only by the cursor counts as shown, and its commits draw the composed
    picture again: the cursor is drawn in the outer pass, over the picture, and is at most 256
    points a side.
  - The renderer's limit read is its largest texture only (`GL_MAX_TEXTURE_SIZE`). A smaller
    framebuffer or viewport limit is caught at the first frame, when the picture cannot be drawn,
    and the way becomes exact for real.
  - The area of a surface shown that the inner pass reports is in the picture's pixels, not the
    screen's; it matters only when there are several outputs to choose a surface's primary one
    among.
  - The picture's size is computed once, in whole 120ths (`scale::shrink_plan`), both to admit
    the way and to draw it, and the picture is drawn onto exactly the screen's pixels (the part
    of it the screen shows, which is not a whole number of its pixels in general), not onto the
    output's size in points rounded up.
- **The material** (T530, `rouge_material_v1`; for the two outside readers, the design's
  section 8). A client can make the compositor read and blur what is behind its own surfaces, and
  learns one bit: whether the blur is offered.
  - Nothing of the pixels behind comes back to it (S7): no pixel and no color reaches it.
  - What it can learn is timing. From how long its own frames take to come, a client can tell
    when something behind it changes, roughly where (which of its materials are blurred again),
    and how much of it is covered by windows in front. It is larger on the cpu painter, where a
    blur takes milliseconds.
  - Admission, each frame anew (schedule.rs, `admit`): materials in order, the shell's first,
    then the focused window's and its popups', then the others front to back. Admitted while
    there are at most 32 (`ADMIT_MAX`) and their pictures together hold at most two outputs'
    worth of pixels (`PICTURES_OUTPUTS`, each charged at least 16 KiB). From the first that does
    not fit on, every one is drawn without: no picture, no frame asked. A material not on the
    output, or wholly covered by one opaque rectangle of one element in front, takes no part and
    no room, and is not counted as drawn without for a cap. One so covered still takes part when
    a material between the two that is seen reads it for its own blur (blur.rs, `wanted`).
  - At most 128 materials are looked at a frame for admission (`LOOKED_MAX`): every look counts,
    also of a material off the output or wholly covered. The cover test looks at the first 128
    front to back; one past them counts as not covered. So 128 such materials ahead in the order
    leave every later one without its blur, with both caps empty. The focused window's client can
    do that to every other window; a client in front, to the windows behind it. Preparing
    admission (the parts cut where they enter, the places, the sort) is linear in the materials in
    the scene, like drawing them.
  - Who goes without when the caps are full: everything after the first that does not fit, in
    that order, a smaller one included (none jumps ahead of another frame by frame): the windows
    furthest back. An app that puts 32 material surfaces, or two outputs' worth of them, in front
    of another window denies that window its blur while they are in front; the shell's and the
    focused window's are first and keep theirs. There is no fairness by app.
  - A client that changes its own size around the memory cap flips, frame by frame, the blur of
    the unfocused windows behind it in the order, and only those: what comes before it in the
    order does not depend on it.
  - What the caps bound: at most 32 blur jobs a frame and two outputs' worth of pictures. They
    do not bound the pixels read: each job reads its box grown by the blur's reach (90 points),
    cut to the output, so many small or thin materials read several outputs' worth a frame
    while what is behind them changes. Measured once by the check (32 thin full-width materials,
    each blurred every frame): its NOTE line "(reads)" gives the blurs a frame and the
    milliseconds. An accepted limit; there is no cap on the work read.
  - A picture lives only while its material is admitted in the current frame: all others are
    dropped before anything is made. An admitted one's old picture of another size or scale is
    dropped before any blur, and any stale picture before its new one is made, so the pictures
    held never pass what admission summed.
  - Memory held at its peak, as outputs' worth of pixels: the pictures (at most 2, as charged:
    each at least 16 KiB) and the passes' scratch.
    - OpenGL ES: the chain of halvings, 4/3 of the region read (at most one output) plus the
      rounding up at each halving; about 3.4 in all.
    - pixman: the backdrop's picture (1); while a blur runs, its read-back pixels (1) and its
      blurred pixels before upload (1); its shrunk working pictures, 28 bytes a shrunk pixel,
      about 11% of an output for a whole-output region at scale 1 (3% at scale 2). About 5.1 in
      all at scale 1.
    - Between frames, the pictures and the scratch: about 3.4 and 3. The scratch is freed when
      no material is admitted.
  - A picture is kept with the place where it was made; moved (a frozen picture), it is drawn
    where the material is now, and is made again when it is no longer frozen.
  - A wide picture (OpenGL ES, T1512) takes only what admission left under the two outputs' worth
    of pictures, and is dropped first, so the peak above holds with it. With no room for it each
    frame of a drag blurs the box, as before: a large window over another large translucent one
    has room for one; with a third in the scene there may be none.
  - A wide picture's blur costs at most two of its box's, in the one frame that makes it. Whatever
    changes behind a material that goes on moving, and whenever, it adds at most a quarter to a
    blur of the box in each frame (a unit case, over every pattern of twelve frames). A client that
    moves its own material each time to where the last wide picture does not reach can have it
    made again in each frame, so twice the cost of its boxes, within the caps.
  - Under the lock's whole cover no material is drawn, so a wide picture that is there as it closes
    stays, within the same caps, until the desktop is drawn again.
  - A large window dragged under a large translucent one stays slow: what is behind the one in
    front changes in each frame, and is blurred again in each.
  - A material's place is its parts within its outline, cut to the output; nothing in front is
    taken away, on either painter. So moving anything over a material blurs nothing again, short
    of covering it whole: a material wholly covered takes no part and its picture is dropped,
    and uncovering it costs one blur. A client in front can change what is seen of a material
    each frame by moving an opaque surface over it; that costs no blur (what is in front is
    drawn over the picture).
  - A blur fails only by a step the renderer refuses: drawing what is behind (other clients'
    content: on pixman their shm buffers are read at that moment, and a buffer that cannot be
    read fails that draw), a picture that cannot be allocated (at most the output's size plus
    the blur's reach), a pass, a read-back or an upload, or (OpenGL ES) its programs missing.
    Any of them draws that material without in that frame, and the frame counts once toward the
    blur's health. Three failing frames in a row turn the blur off for every window; a failing
    frame asks for another only while the blur is on. So failures ask for at most three frames,
    then only the retry's timer draws one; the frame that turns it off asks for one more, in
    which the blurs drawn earlier in it go, with their pictures and the scratch. Its end of
    frame runs on every prepass that draws its materials, one with no material included; a
    prepass while the blur is off is not one of its frames.
  - Once off, one blur of a small picture of the compositor's own (over nothing: no client's
    material is needed, so a client that stops declaring one when told cannot keep the blur off)
    is tried again after 10 s. A try that fails doubles the wait, up to 5 minutes. One that is
    drawn turns the blur on, and the clients are told only by a later prepass that drew its
    materials with none failing, never by the try's own. Nothing is placed or admitted while
    the blur is off. The screen is drawn as usual meanwhile: the wait has a timer of its own.
  - The programs that could not be made (OpenGL ES) are not made again: the blur stays off for
    the renderer's life, and the clients are told. The wait goes back to 10 s only once the
    blur has stayed on for as long as the wait it served; off again before that, it doubles. So
    each of on and off is told at most once a wait.
  - Rectangles: a client's geometry and another element's go through 64-bit helpers in one
    place (blur.rs, "Rectangles"); a material's own parts and outline are cut, where they enter
    each frame, to the output grown by an output's size on each side, so that every rectangle
    made from them lies far from i32's ends. A material's own pieces (its 16 parts made
    disjoint, its inside, its edges) stop past 64; what is behind a material is recorded as its
    first 256 elements and a fingerprint of the rest, where a change past the cap is a change.
  - 16 rectangles a surface and a radius from 0 to 32 points are checked where they enter, as
    protocol errors.
  - The managers bound are kept by id, one table entry each. Binding any global many times
    costs more than its count, wl_compositor as much as this one: measured, 20,000 binds of
    either take 9 to 14 times as long as 5,000. It is the whole compositor's question, or the
    Wayland library's (task T582), not this protocol's; the check judges what this global adds
    over binding wl_compositor as many times (S5).
  - Frozen is only for a move by the compositor's own grab: a client that moves its own
    rectangles is blurred again, within the same caps. A frozen drag held still asks for no
    frame, and its end asks for one.
- **The material's fill** (T816, `set_fill`; for the two outside readers). Any client can ask for
  one, and nothing comes back to it: no event says that a fill is tinted, by what, or that the
  tint changed.
  - What it can learn is timing. A new tint draws a frame, and a client that waits for a frame
    callback is told of a frame, as for anything else that is drawn. It may guess that something
    changed on the screen, not what.
  - The color is one 32-bit number, every value of which is a color: there is nothing to refuse.
    The only error is the material's own, a request after the surface is gone.
  - A fill is drawn only inside its own surface, in the parts the client marked, and within its
    window's outline.
  - What a frame does for a fill depends on the color its client set, not on the one the tint
    makes of it: a new color is the same work whatever it comes to (`Look`).
  - What it costs: one plain rectangle or a few, on both painters; in steps, a hundred or so for a
    window. OpenGL ES makes nothing for a fill (one white pixel for all of them). On pixman the
    corners' pictures are made on the CPU again when the client changes its color or shape. One
    fill's work is bounded (`WORK_EACH`), and so are a frame's (`WORK_FRAME`: the others wait in
    steps, the longest waiting first) and the bytes of all of them (`KEPT_MAX`: past it, the ones
    behind stay in steps). A fill under an opaque window has no pictures. No bound leaves a fill
    out.
  - Its rectangles are kept from being drawn twice where two meet (`once`): one sweep, whatever
    they are. The longest list of the unit tests is 10,000: 1.5 ms when none meet, 1.3 ms with one
    more over them all (an arm64 runner, the checked build).
  - One output: the cache, the blur's health and what the clients are told belong to the one
    output this compositor draws (its first stage). A second output needs a rule for who owns
    all three.
- **A popup's picture after it is gone** (T769, D244, `src/leaving.rs`). Any client can ask for one,
  for its own popup, an app in a sandbox too.
  - It is of a popup that was on the screen, where it was, in its window's place in the order, for
    a quarter of a second. It takes no input, and it goes with the window.
  - In any quarter of a second at most 16 are made, together of at most one output's pixels, and
    none is held longer than that, whatever becomes of the window. A popup past either goes at
    once, and so does one that the last frame did not show. What was made counts for that time,
    and a material larger than its popup's last content counts whole.
  - Three quarters of both are the window's with the keyboard. All the others share the last, so
    an app behind cannot take the front one's fades, nor learn from its own whether one ran.
  - An app drawn smaller (`src/app_scale.rs`) gets none.
  - The client names no time, size or place. The middle it shrinks about is that of the popup's
    window geometry, kept inside the picture.
- **A window's picture after it is gone** (T1116, `src/leaving.rs`). Every client's windows have one.
  - In any quarter of a second at most 4 are made, together of about one output's pixels, and none is
    held longer than that. A window past either goes at once. Showing windows and closing them fast
    gains nothing.
  - On their way in there are at most 4, together of two outputs' pixels; past either a window is there
    at once. On pixman those that come and go have 4 million pixels between them, so that a frame has
    the time to draw them.
  - Nothing further out than the output is kept, but for what comes into view as it shrinks.
  - It is under every layer surface above the windows. An order to lock drops every picture, and none is
    made while the screen is locked.
- **The pixman picture's `unsafe`** (`render.rs`, `compose_pixman`). Smithay at our pin has no
  pixman picture that can be both the target of a pass and a texture, so the shrink way keeps its
  pixels as an allocation of its own, reached only through a raw pointer, and makes an image over
  them for the pass and then another for the texture, never both at once. `compose_pixman` is an
  `unsafe fn`: its contract is that what it returns is dropped before the cache is used again, and
  each caller says why it is. The allocation is fallible: a picture that cannot be had makes the way
  exact.

## Developer notes: the interim way out of fullscreen

Not a feature, and not to be told to users (D202): until the reserved key exists, the only way to
reach `mode::take_out` is a press with **Control and Command** held (Ctrl and Logo,
`window_modifiers` in `src/state.rs`). Such a press goes to no client: it runs the way out, then
moves the window under the pointer, or resizes it from an edge within 8 points (`EDGE_BAND`) if it
was `Normal`. It exists only because the rule that an app can never trap the person needs a way
out; when the reserved key comes, it calls `take_out` and this gesture is removed. The checks use
it (`mod_drag`), and docs/window-frames.md describes it as interim.

## Not in it yet

A wallpaper chosen by the person (T810's second part); panels; animations; the shape protocol (a window's own radius); several outputs; hot-plug;
Xwayland; the lock's program; screen capture protocols; input injection; the pointer path of T106;
the reserved action of T107; minimize; a server frame's hover look; the start-up picture as the first
frame; a configuration file for the shell's processes; the rule for a new window without an
activation token (designed in `docs/activation.md`, T511); per-client quotas; a BuildStream element.

An agent's own desktop (T1927, D437) is designed, and nothing of it is built:
[docs/proposals/an-agents-desktop.md](docs/proposals/an-agents-desktop.md) has every place that goes through all
windows, what must never happen, the line to the service for agents, and the pieces in order.

Known and accepted: after an app that was not answering answers again, a spinner timer already
armed asks for one more frame, drawn with nothing changed.

## Build

On Linux, with Rust 1.99.1 (`rust-toolchain.toml`) or newer and the development files of libseat, libinput, systemd
(libudev), libdrm, Mesa's GBM and EGL, libxkbcommon, pixman and wayland:

```sh
cd desktop/compositor
cargo build --release              # target/release/rouge-compositor
cargo build --release --examples   # and the check's clients, target/release/examples/
cargo build --profile checked --features test-hooks --bins --examples   # with overflow checks, for the checks
```

**Two builds (T1995).** Without a feature the program is the one for people. With `test-hooks`, which every
check and every test or development image builds with, it also has what only the checks use: the options
marked so below, the control socket and the test variables. The build for people has none of them, not even
their names (`test/plain-check.py`), and its lint for dead code is off, since what only the control socket
reaches is left unused there. `scanout-check` takes `test-hooks` with it.

The binary links `libgbm`, `libseat`, `libudev`, `libinput`, `libpixman-1`, `libxkbcommon` and
glibc. It loads EGL and OpenGL ES at run time.

For our image, before there is an element, build on a machine whose libraries are no newer than
the image's: for aarch64, a Fedora 44 build machine (glibc 2.43; the image has 2.44). The newest
glibc symbol the binary uses is 2.39, and its newest libinput symbol is 1.19. Strip it before
copying it in (about 55 MB with line tables, 6 MB stripped).

## Run

In the session, as the unit's program (spec 34): `--start open`, until the sign-in gives a permission (T1306). By hand on
a VT, with a logind session: `rouge-compositor --start open`. Options:

```
--scale F|auto                    the output's scale (0.25 to 8; default auto: from the screen's density)
--renderer auto|gles|pixman       default auto: EGL on a GPU, else pixman
--socket NAME                     the Wayland socket's name (default: the first free wayland-N)
--shell CMD                       start CMD as one of the shell's processes (repeatable; after the folders')
--shell-reserving CMD             the same, for one that keeps space from windows
--no-shell-folders                read no folder of shell pieces
--shell-folders DIR[:DIR...]      read these folders of shell pieces instead, lowest first
--drm-device /dev/dri/cardN       the card (default: the first with a connected connector)
--cursor-theme DIR                our cursor theme, whose pictures a client's cursor is recognized by
--material on|off                 whether surfaces' materials are blurred (default on)
--wallpaper gradient|none         what is behind everything (default gradient; none: a plain color)
--start locked|open               how it starts (default: locked on a screen, but for a permission to open; open
                                  headless). open: for the checks, and until T1306 (above, "The lock")
```

Only in a build with `test-hooks`:

```
--headless [--size WxH]           no screen (default 1280x800; 1 to 16384 a side)
--physical-size WxH [--internal]  the screen's size in mm, and whether it is a laptop's own panel, for
                                  the default (headless; on a screen, instead of the connector's)
--scale-way exact|shrink          how scales between whole numbers are drawn (default exact)
--control                         turn the control socket on
--control-path PATH               where, inside XDG_RUNTIME_DIR (default $WAYLAND_DISPLAY.control)
```

**Variables a person or the system sets, in both builds:**

| Variable | What it is for |
| --- | --- |
| `ROUGE_COMPOSITOR_LOG` | The log's filter (below) |
| `ROUGE_REDUCED_MOTION` | `1`: less motion |
| `ROUGE_COMPOSITOR_RENDERER` | `gles` or `pixman`, in place of the renderer's own choice |
| `ROUGE_COMPOSITOR_SCANOUT` | An app's picture on the screen's own plane (off by default) |
| `ROUGE_COMPOSITOR_SCREENS` | `all`: a screen for every connected connector (off by default) |
| `ROUGE_CURSOR_RECOGNITION` | `off`: a client's cursor is drawn as sent |

`ROUGE_SHELL_FEED` is not read: the compositor sets it for the shell's processes. The other variables it reads
are the system's own (`XDG_*`, `NOTIFY_SOCKET`, `CREDENTIALS_DIRECTORY`, `STATE_DIRECTORY`, the locale's, and
the like). Every other `ROUGE_` variable this page names is a test one (`src/test_hooks.rs` lists them all)
and is read only with `test-hooks`.

The control socket alone changes the touchpad's settings and the scale while the compositor runs: the build
for people has no way to do either yet.

Logs go to stderr (the journal under systemd). The filter is `ROUGE_COMPOSITOR_LOG`, by default
`warn,rouge_compositor=info`. Whatever it says, the libraries' modules that handle keys (Smithay's
keyboard input, xkbcommon) write nothing below a warning (`log_to` in `src/main.rs`). `STATE_DIRECTORY`, one folder by its whole path, is where the windows' places
are kept, if whoever starts the compositor sets it. Else, in a session (`NOTIFY_SOCKET`), they are in its own,
`$XDG_STATE_HOME/rouge-compositor` or `~/.local/state/rouge-compositor`, made with the rights 0700. One that is
there with other rights, of another owner, or as a link, is not used: a line in the log, and no places are kept.
Nested and headless, nothing is kept without `STATE_DIRECTORY`. `ROUGE_COMPOSITOR_RENDERER=gles|pixman`
overrides the renderer's choice (a drop-in's `Environment=`); the session never sets it.

On the dev image, until the element exists (as root; `dev` is signed in):

```sh
# copy the stripped binary (built with --features test-hooks, for --control) to
# /home/dev/user/rouge-compositor, then:
mkdir -p /run/systemd/system/rouge-session@dev.service.d
cat > /run/systemd/system/rouge-session@dev.service.d/60-mine.conf <<'EOF'
[Service]
ExecStart=
ExecStart=/home/dev/user/rouge-compositor --control --start open
EOF
systemctl daemon-reload
rouge-session start dev
```

## Troubleshooting

- **"Unable to become drm master, assuming unprivileged mode"** (a warning from Smithay, at start
  on the screen). It is expected when the session is run by logind: the card comes from logind
  through libseat, and logind has already made that open file the DRM master for the active
  session, so Smithay's own attempt (`DRM_IOCTL_SET_MASTER`, in `DrmDeviceFd::new` at our pin) is
  refused or not needed. Smithay then only skips dropping and taking master itself on pause and
  resume; logind does that on a VT switch. Mode setting works all the same. It would matter only
  if mode setting then failed with a permission error, which would mean the card was not opened
  through the session.

## Drawing without the library's fences

Work goes to the card in hand-overs, and a graphics library may clean up after a set number of them,
which makes one pass take several times as long ([docs/proposals/frame-cost.md](docs/proposals/frame-cost.md)).
Smithay's OpenGL ES painter made most of ours: a fence after each draw of a picture and after each
picture written, and a wait on the fence before it. Fences order one context's work against
another's, and we have one context, which orders its own. So the renderer is made without them
(`gles_renderer` in `src/backend.rs`, by the library's own public call), and it refuses to start on a
context that is shared. A second context, for a drawing thread or anything like it, needs the fences
back or an order of its own. With no OpenGL ES 3 there were never any.

The fence that the screen waits for (the pass's last sync point), the clients' own (`src/ready.rs`)
and reading pixels back do not come from these.

**The rule, with the fences:** a pass's hand-overs were its flushes (one, and one for each blur's
picture made again), and two for every draw of a picture by the library's painter, and one more for
each draw of a picture written in that pass. A draw is one call: each slice of a shadow, each piece
of a rounded window, the wallpaper, a bar, and each of them again for each blur that reads it.
**Without them** only the flushes are left.

Counted on a hosted arm64 runner with the software painter, hand-overs a pass, with a bar, a dock
and a side panel, every window changing, windows with rounded corners drawing into ordinary memory:

| Blurred materials | 1, 3, 6 windows, with the fences | without |
| --- | --- | --- |
| None | 23, 65, 111 | 1 |
| One | 36, 84, 160 | 2 |
| Three | 86, 199, 338 | 3 |

The unit test `the_renderer_makes_no_fences` holds the cause, not the number: a hand-over added by
code of our own passes it. `test/calls/` counts the number, in a build of its own with a copy of
Smithay's sources. Run it when Smithay's pin moves or a pass is drawn another way:

```sh
bash test/calls/job.sh                       # where the compositor builds
NODE=/dev/dri/cardN bash test/calls/job.sh   # with windows that draw into the card's memory (vgem)
```

## Software rendering

With only a software EGL device the compositor draws with pixman, not OpenGL ES on llvmpipe.
Measured on the dev image in a VM (aarch64, virtio-gpu, 1280x800 at 75 Hz, the kit canvas app as
the client, drawing on the CPU; 120 wheel clicks 30 ms apart over its long list):

| | llvmpipe | pixman |
| --- | --- | --- |
| start to `READY=1` | 583 ms (213 ms on a restart) | 199 ms |
| start to first frame | 698 ms (the frame takes 115 ms) | 202 ms (3 ms) |
| memory (RSS) with the canvas | 160 MB | 51 MB |
| idle, 10 s | 0 frames, 0.0 % CPU | 0 frames, 0.0 % CPU |
| scrolling, 4.5 s | 148 frames, 12.9 % CPU, median 1.75 ms a frame | 142 frames, 2.4 % CPU, median 0.28 ms a frame |

The choice is made from the EGL device before any EGL context exists: a context on llvmpipe
holds about 70 MB that stay after it is dropped (measured: 121 MB with the canvas when the
context was made and dropped, 51 MB without it).

The scene of this stage (windows and a cursor, no effects) is copies of shared-memory buffers,
which pixman does directly, while llvmpipe runs a GL pipeline on the CPU for the same copies.
This is to be measured again when the compositor draws effects (shadows, blur), where pixman
may no longer be enough.

## Check

Without a screen, on any Linux build machine with Mesa (for llvmpipe):

```sh
cargo build --profile checked --features test-hooks --bins --examples
python3 -I test/headless-check.py --target target/checked   # both renderers; --renderer pixman|gles for one
```

A new step is a file of its own in `test/steps/`, with its time in it; the head of
`test/headless-check.py` says what the file holds. The steps written in the check itself stay there.

`--only STEP,...` runs some steps; `--shard K/N` runs the K-th of N parts of the (renderer, step)
pairs, shared out by each step's measured time (`STEP_SECONDS` in the script, or `SECONDS` in a
step's file; every pair is in exactly one part). Each step prints its time, with its fixed sleeps, its polling pauses and the
pictures it decoded, and the check ends with the steps sorted by time and the steps a failure came
from. A traceback that Python prints without raising (from a finalizer or a thread) is printed
whole and fails the step it came in, so a real one cannot pass unseen beside every check passing
(T578); a test client's pipes are closed before it ends, so the clean-up prints none.

What the compositor works around in its libraries (Smithay's popup grabs, so far) is listed in
[docs/upstream.md](docs/upstream.md), each row with the checks that say whether the workaround
still holds: read it again at each move of a pin. Reporting any of it upstream is the owner's
call each time.

`checked` is the release profile with overflow checks on, so that arithmetic that would wrap in
the product panics in the check instead.

It starts the headless backend in a runtime folder of its own for each renderer. Then, through the
control socket only, it checks:

1. An idle compositor draws its first frame and then none for a second.
2. A small client's window is listed with its title, app id and size, and has the keyboard.
3. The picture holds the window's color where the window is listed, and the background around
   it.
4. With the window open and idle, no frame is drawn.
5. The window goes with its client.
6. A control client that asks for pictures and reads nothing does not stop the desktop: another
   control client gets `frames` answered within half a second, an animated window keeps getting
   its frame callbacks, and the stalled client is dropped.
7. SIGTERM exits 0 and removes both sockets.

Then, with a scripted client (`examples/probe-client.rs`, one command a line on its stdin), the
findings of the review before the compositor entered an image (task T239), each step named after
its finding: windows unmapped and mapped again, configures answered, popups and their grabs
(a client with no input of its own cannot take a grab, and the focused client keeps the
keyboard), presentation feedback on a window's first frame, the pointer's focus on a window
opened under it, frame callbacks through injected render failures
(`ROUGE_COMPOSITOR_TEST_FAIL_RENDERS=N`, honored by the headless backend only), a grab refused
for a serial from before the user moved to another client (clicks and keys sent through the
control socket's `test_click` and `test_key`, which answer only when the headless backend is
started with `ROUGE_COMPOSITOR_TEST_INPUT=1`), the control
socket's limits, and options out of range refused.

Then the shell's processes (task T241): the probe started by the compositor as a shell process
(`--shell '<probe> --connect <socket>'`, which takes its commands on a socket of the check's,
since its standard streams are the compositor's). An ordinary client is not offered layer-shell
and the shell process is; a background under a window and an overlay over it, in the picture;
a top bar's exclusive zone keeps a maximized and a new window below it, and the maximized window
grows back when the bar goes; an exclusive-keyboard overlay takes the keys, keeps them through a
click on a window, and gives them back when it goes; a shell process killed five times in a row
is started again each time, after a longer wait, while the compositor answers and a window keeps
its frames; a menu bar's space is held through the restarts (a window maximized in the gap goes
below it, and nothing moves when the bar is back) and released when the process is left stopped;
a shell process that exits 69 is not started again and its last line is in the log; and on the
compositor's clean exit its shell process ends.

Then the connections (task T609, step `connections`), with limits of 150 and 256 on the compositor's
descriptors: the compositor raises its own limit and its shell piece has the first one; of 188
connections of one process 128 are held and 60 closed, and another process's window opens beside
them; with 300 connections asked by three processes the compositor stops at 192 descriptors, a window
keeps its frames, a shell piece that ended is started again, and a client that connected meanwhile
has its window once there is room; and the same with no descriptor to be had at all. And what
clients' buffers hold (step `buffers_held`), with a limit of 4,096: a client that keeps 1,500 pools
is let be, and one with 2,500 buffers of one pool, which is one descriptor; one that goes on past the
ceiling, with pools, with buffers whose pool it destroyed, or with buffers that only its surfaces
still hold, is disconnected and told so, while the other windows stay and a new one opens; and one that is quiet just
under the ceiling is disconnected when a connection finds no room; an app in a sandbox counts as one
with all its processes. Buffers from the graphics card are
not offered headless, so their count is not checked.

Then the apps in a sandbox (task T609, step `sandboxed`), with a stand-in for the sandbox written on the
wire: an app is known by what its sandbox said while its window claims another id, also after the
program that told of the sandbox has gone; the shell's piece, a program of the person's and an app
are each offered what the table says, which the check writes down a second time; an app that binds
the manager by its number is refused; once the sandbox closes its end (a pipe's writing end, its
reading end, a socket) nobody new is taken and the app goes on, and waiting for it takes no time; a
sandbox's socket that is made to block again, and one that is shut down; an id that is none in seven
ways; two instances of an app, each known as itself; 512 connections and 256 sandboxes for one app,
while another app and one with no id open their windows; 256 together for those with no id; the ends
that are refused, each with its line in the log; and the protocol's errors. `zwp_linux_dmabuf_v1` is not
offered headless and not compared. A program of the person's and an app that bind one of the shell's
globals by its number are refused.

Then an unused machine (task T764, step `nobody_there`), with two pieces of the shell, one that asks
and one that shows a film:

- each kind of request is told once after its time, not before, and at the first input again: the
  pointer, a key, a click, a scroll, fingers on the touchpad (the check's stand-ins for devices);
- a window that opens, takes the keyboard and goes is no input;
- the timer's wake-ups are counted while keys come every 50 ms, and after everyone was told;
- a key that waits while the loop is held past the time asked for: the person who is back is not told
  gone;
- the film holds back the ordinary request and not the one for input alone; covered, hidden, asking
  no longer or ended with its program, it holds nothing; one that starts with nobody there tells
  nobody that someone is back; one that was never shown holds nothing.

The rule itself, on a clock moved by hand, is in the unit tests. Not checked: a real device's events
(`of_the_person`, src/udev.rs, lists them), a real lid, and a real sleep.

Then the session's `READY=1` (task T351, step `session_ready`), with `NOTIFY_SOCKET` a socket of
the check's and `systemctl` a stand-in on `PATH` that writes down what it is asked: a shell process
that gives its bottom zone at 0.4 s holds `READY=1` until then, and a tall window opened at
`READY=1` lies above the zone; one that never makes a surface holds it to the bound (2 s), not
less and not much more, with a warning naming it; with no shell process, with only a painter, and
with one left stopped (it exits 69), `READY=1` comes at once. A piece from a folder with
`shows = no` beside one that shows something does not hold it: `READY=1` waits for the other,
comes with it and not at the bound, and at the bound only the other is named; alone, `READY=1`
comes at once. And a strip whose zone comes after
`READY=1` was sent at the bound (T361, case h): of four windows opened at `READY=1`, the one too tall
for the room left is fitted with one configure, the one that only overhangs the zone is moved in at
its size with none, the one the person moved over the zone's place stays, and the one inside gets
nothing. And with that socket full as the compositor starts (T1739), it answers all the while, and
`READY=1` comes once it is read, one time.

Then a window handled without its app (task T120, stage 1), with a ping delay of 0.6 s
(`ROUGE_COMPOSITOR_TEST_PING_MS`, test input only): a press pings the client, which answers; ten
presses in half a second send one ping; a client that stops reading is marked not answering
within the delay, in the log too, and unmarked by its pong; the interim Control-Command drag moves a window
whose client reads nothing; that press and its release do not reach the app, while a plain press
and a Command press without Control do; a modifier drag at the right edge and at the bottom-left
corner resizes from them; `close ID` sends the polite close. The control socket's `test_drag`,
`test_key` with `state` and `close` are test input only. A modifier move of a maximized window
un-maximizes and moves it (`windows` reports `maximized`).

Then the painter (task T120, stage 2 (i)), with the test painter (`examples/test-painter.rs`, a
shell process that hands over plain colored pieces made in code and can be told to misbehave),
each check naming its point: an ordinary client is not offered the painter's global; a hello with
nothing shown switches at once; the pieces shown with `test_piece` (test input only) are placed
where asked; the painter killed and started again leaves every picture unchanged (three pictures
compared byte for byte); each violation (a piece of the wrong size, over its bound, for a serial
never asked, with bad numbers; a bad set name; a flood of hellos; a second bind) is a protocol
error with its code, one log line a time, and the painter is started again; a pool made empty
under its piece, 96 times by 24 painters, is a protocol error each time and the compositor's
memory does not grow; before any piece the fallback is drawn; a new painter replaces the old one,
whose late answers are ignored, and its set comes all at once (pictures every 100 ms show no mix);
a set of which every piece is refused, and one whose painter then names the set shown, leave the
one shown; one refused picture, one late picture and one the store has no room for (T867, over a
set shown and as the first set) each leave the set to come in whole but for that one, and a piece
shown afterwards is painted; a late picture is used when it comes, a refused one is asked for once,
also when it leaves the screen and comes back; with 120 titles asked and none answered a button is
painted at once; with 42 titled windows (55 pieces, over the 48 asked for) the front window and the
pointer are painted (`painter_front`); a painter that destroys its link
and binds again, and a replaced painter that binds again, are each `already_bound` (the new
painter's set comes in untouched); with 40 pieces shown and the first 32 answers failed, the last
8 are asked and placed on a still screen; a second answer to a question is dropped, and a piece
for a serial asked of an earlier painter is `unasked`; and once nothing is shown a new set asks
for nothing.

Then shadows and corners (task T120, stage 2 (ii)), by picture, with the test painter's pieces
(a band reaching 24 points when active, 12 when inactive; a 12-point corner): a window with no
radius has square corners and no shadow; with one, the pixels outside each of its four corners
are the background's and those inside its own; the active window's shadow reaches 24 points and
no further on all four sides; an inactive window's is the inactive piece, reaching 12; a maximized
window gets nothing (its corners are its own). Then the frame time with six framed windows,
drawn in full (`bench`, test input only), against a p95 bound per renderer
(`FRAME_P95_BOUND_MS`).

When a frame time is judged (T586; `judge_frames`, the same for every scene that has the bound):

- **Inside the bound it is a PASS, whatever the load.** Load can only add time to a frame.
- **Over the bound it is a FAIL, unless the load can be the reason.** Then it is UNJUDGED, which is
  not a pass. That takes both: a loaded machine (less than one free core, or the compositor's main
  thread waiting for a core more than a tenth of the time), and other programs that ran for at
  least as long as what must come off the slowest frames for the p95 to be inside.
- **The line shows what it was judged on:** the p95, the bound, the free cores, the wait, how long
  other programs ran, and, over the bound, what must come off.
- **The wait alone does not mean load.** With OpenGL ES in software the compositor draws on every
  core, and its main thread waits mostly behind its own drawing threads. The scene with one window
  fullscreen waits the most (2 to 20% of the time on hosted runners, the others 1 to 3%); why is
  not known.
- **What it can get wrong:** a machine more than five times slower than usual, for a reason that is
  not processor time, is a FAIL.
- **On a hosted runner** (run 51314101186), the scene that waits most, six windows with one fullscreen
  on OpenGL ES, is judged and passes: p95 3.09 ms, the main thread waiting 11% of the time (about
  29 ms) while other programs ran 0 ms of 260.

Then the corners against the curve itself (T377, T563, `corners_any`), on both renderers at 1, 1.25,
1.5, 1.75 and 2: every pixel of a corner's square is the window's color times the design's curve at
the output's own pixels, over what is behind, within 4 of 255. For a window shown through a viewport
(as our own apps' are), the same half off the output, one with a plain buffer, one that is all
material, an opaque one with its corner over that material, and one shown while the scale goes from
2 to 1.5. On OpenGL ES again without its rounding program (`ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM`).
Seen to fail before T563: on pixman every window through a viewport was square, and a plain one was
soft at the fractional scales. `corners_review` has the subsurfaces, the window that stopped
answering, the changes of geometry, their damage, and a window with no painter, on both.

Then a window whose next buffer, the same size and through shared memory, has transparency where the
last had none, or the reverse (task T796, step `buffer_format`), on both renderers, plain and rounded:
a point in its body and one inside its corner's square are as its new buffer says. What a see-through
window looks like is read from one that is see-through from its first buffer.

Then server frames (task T120, stage 3), by picture and by `windows`, with the test painter's
styled pieces (each kind and state its own color, `--styled`): a probe that asks server side gets
a frame with its bar above its content, and one that asks client side gets none; the bar's three
pieces, three buttons on the left and the title where expected; the shadow around the bar and the
content (24 points and no further) and the frame's four corners rounded; the inactive pieces when
the focus is elsewhere, the inactive shadow reaching 12 points, and the active ones again; a drag on the bar moves the window and the app sees no
press; a drag just outside the right edge, and on the bar's top edge, resize; a double press on
the bar zooms with the bar inside the output and the frame square with no shadow, and a second one gives back the place and the size;
the zoom button zooms and back; the minimize button is drawn disabled and a press on it shows
nothing and does nothing; a held button shows its
pressed piece and a release outside it does nothing; the close button sends close; a window whose
app does not answer is moved and zoomed by its frame, and its close is only logged; the painter
killed changes nothing on screen; at scale 2 the pieces are where expected; with no painter the
frame is the fallback (a plain bar, gray buttons, no title), visibly paler when another window
has the focus; a window asking through KDE's protocol gets the same frame, and none when it asks
for client side; a window that is hidden and shown again has the frame that its app asked for
last, by either protocol, also while it was hidden or maximized meanwhile; and the frame time with six
server-framed windows, with the same bounds and judged the same way.
Then a window's shape (task T120, stage 4, `shapes`), by picture and by `windows` (its `shape`
field): set without a commit changes nothing, and at the commit the radius, drag region and
controls are current; the buttons at the place asked; the corners cut and the shadow around; a
press in the drag region moves the window with no press to the client, and one outside it is the
client's; the resize band outside the geometry; a double press in the region zooms, the maximized
window square with its buttons still drawn, and a drag there leaves the zoom; zoom and close at the
place asked while the client does not read (close only logged), and close sent when it does;
a server-framed window ignoring its
shape; the shape destroyed, unshaped at the next commit; a region and a place outside the window
clipped and clamped; 10,000 sets before one commit costing one recompute; a radius of 33, a
region of 65 rectangles and a second shape object each a protocol error; and the frame time with
six shaped windows, with the same bounds and judged the same way.

Then the material (task T530, `materials`), on three compositors (scale 1, 2 and 1.5) over a
background of one colour, so that each picture is known in advance: light, dark and off, each the
client's tint over the colour with its saturation raised, or not, within 4. The set is pending
until a commit. A rectangle's own corners are cut; the window's corner band shows no blur past the
tint. A popup's material, and six
protocol errors (not whole rectangles, 17 of them, a radius of 33 and of -1, a second object, a
request after the surface is gone). One window whose blur fails every frame turns the blur off
after three failing frames, the clients told; a blur tried again that fails, and then,
made to fail no more, one drawn, and the clients told once: back by itself. A client gone leaves
no picture kept, and a second at rest
draws no frame and no blur. Of eight materials of about an output each, two are admitted and
blurred at most twice a frame, the others drawn without, within four outputs held, and then rest. Two parts side by side show no seam (scale 1 and
1.5), a material over another settles to the blur of the other's tint, a part one point from the
window's corner is cut by its outline, sixteen copies of a rectangle cost about one of them (the
least of a bench's frames; judged on pixman, printed on OpenGL ES), and what binding this global
20,000 times adds over binding wl_compositor as often is at most eight times what 5,000 add, and
50 ms. On pixman, a client
moving its own rectangle is never frozen; a move let go and taken again within a frame, the rule
then freezing, is frozen from its first frame; and a frozen drag held still draws no frame. A
buffer made unreadable under a material leaves the compositor alive and the blur drawn. pixman's
one blur at scale 2 is printed, not judged. On both painters, a window dragged across a
material's edge and inside it for a hundred frames blurs nothing again; a material wholly
covered takes no part and is not counted as turned away; while the blur is off, a minute before it
is tried again, each change on the screen is drawn at once; geometry at i32's ends (an opaque
region, a part, a window geometry) is drawn under the checked profile; and the pixels read by 32
thin full-width materials blurred every frame are printed (reads). Admission, the decision and
the blur's health are unit cases (`cargo test`, `schedule.rs`), with the rectangle helpers at
i32's ends, the try's prepass, the unfit pictures dropped first and a picture of another region
stale (`blur.rs`).

Then a material that moves (task T1512, `material_move`), on three compositors (scale 1, 1.5 and
2): a nearly clear window is dragged over another as large as the screen with a material and a
shadow of its own, over colors as far apart as colors are, so that a shift of one pixel shows. On
both painters: a place of the screen looks the same blurred for a window here and for one 7 by 5
points on, and three places reached by a drag look as with a window put there, each within 3
levels of 255; by each side of the output the blur has that side's own color; half a second after the drag the whole output is the same to the byte as with no
drag, with the same memory held and no frame more; a window behind that changes in mid-drag is
seen blurred in the one frame that shows it. On OpenGL ES: a drag of over 40 frames makes one or
two blurs; a small window's wide picture is made again as the drag nears its end; a window behind
that changes at every step of a drag never costs a wide picture; what changes past the reach of the
window's blur costs nothing until the window comes near; and under a lock that is there at once,
before the wide picture goes, nothing asks for a frame.

Then the material's fill (task T816, `fills`), on three compositors (scale 1, 2 and 1.5), over the
same kind of background. The client paints nothing and tells a color; light and dark, with no tint
and with two, the picture is the tone the design's own code gives, over the blur, within 3. A fill
is the same picture as a client painting that color itself, within 2 of 255, and within 24 in the
corners (printed, not judged, on pixman, and so are the outermost pixels at 1.5, where pixman fades
a client's stretched buffer). The fill's own outermost pixels are the whole color. With its corners
in steps it is whole where it was whole, and nowhere outside the curve. No hole: the blur off,
every blur failing, 34 windows where 32 blurs are admitted (the two left out seen), maximized,
fullscreen, a popup, a layer surface. Maximized and fullscreen with a buffer past the screen, the
fill, and the blur alone, reach the screen's corner and are round only at the part's own. A stopped
client's window takes a new tint. The fill is pending until the commit, and can be taken back; at
rest, no frame. Eight windows of the largest corners under a new tint, the blur off, are all smooth
in the end; under an opaque window none keeps a picture on pixman. A new color is one new look, with
a tint and without. Eleven round parts one over the other fill each of their pixels once, and none
beside them, nor outside a window's curve. Sixteen round parts with a new color at each frame, then
20,000 colors, leave the compositor answering (its times printed). A killed client leaves no fill.

And the fill with the wallpaper the compositor draws (`fill_wallpaper`): the tint is the gradient's
own mean, an opaque fill is the tone the design's code gives for it, light and dark, at scale 1 and
2, and with no wallpaper there is none. `--pictures DIR` keeps the display with one window that is
all chrome, tinted and not, to look at; the workflow keeps them beside its log.

And a popup's exit (task T769, `popup_exit`), each part on a compositor of its own. With the fade
held at its start the picture is the one with the popup open, within 2, for an opaque popup and for
one with a material and its fill, at scale 1 and 1.5. Held at 53 and 100 ms it has the curve's
share of the popup and its size, on each of the four edges; with reduced motion, its full size.
Left to run, it draws frames for about a quarter of a second and then none, and the screen is byte
for byte what it was before the popup. A submenu and its menu gone one after the other, and in one
batch, are both still seen in their places; meanwhile a press and a key there are the window's. The
picture moves with the window, and is gone with its client. A menu that a press on another app
dismisses is seen leaving before its client destroys it, and has one picture, not two. A popup that
is asked for again on the same surface and never shown has none. A popup that never asked, or took it
back, is gone in the next frame. Twenty in one batch leave twelve pictures, and four from a window
behind; three of 700x500 leave one. A popup made small as it goes counts for its material as it
was shown. A window unmapped under its fade leaves no picture held, with no frame to come. One over
the edge of two screens has one picture. An app drawn smaller has none. A client killed with its menu open leaves none, and one that cut the menu's pool before it
destroyed the menu is ended alone (T588's case, met as the picture is made). An exit the protocol
has not is a protocol error.

With the log at its loudest, what is typed is not in it, open or locked (`typed_log`, T1516).

And the lock's password (T1516), in two steps, with a stand-in for the account service (`Accounts`) that does what
`os/accounts/src/check.rs` does with a connection and a request, its silences and its closings too:

- `lock_password`, on both renderers: the key locks, the dots, Backspace, Escape, a wrong one and the right one. While
  it is typed the whole memory of the compositor is searched for it, as text, as the keys' symbols and as their codes:
  it is in the block alone, and once it is sent, nowhere. The menu, the window and the log have nothing of it; the
  menu is told of Caps Lock once the screen opens. Then dead keys, by the machine's own table
  (`/usr/share/X11/locale`, which it must have), beside a file and a folder of the person's that say something else,
  and in a language that has no table. A key that gives two characters at once gives both.
- `lock_check`: a "right" that comes after the event of a sleep, another session in front, Escape or the limit opens
  nothing, and one that takes two thirds of the limit opens. The menu's piece orders the lock all that time and after
  it, which does nothing without a press on it; one press gives one order, also a refused one. A "right" that comes
  with `ready` is no answer, and what was typed is not sent past the limit. Each other answer has its sign, and so has
  a service that closes, says something else or says nothing. That of a lost check stays when the service is back.
  With no service, one that refuses us, and one that has not said `ready`, neither the key nor the menu locks. A
  service that goes while the screen is locked is found again. A piece that orders the lock and closes its feed, with a
  system key in the compositor's hand, locks after that key. With no place for a password in memory the cover says that
  none can be checked. With its memory shut, another process of the same user is refused it, and its map.

Not checked there: the 45 s themselves (the limit is 1.5 s), a sleep in the middle of a check (the limit counts it by
the clock that goes on), and what the image's own file rights add.

And the lock (task T1360), in four steps, each started as on a screen, with a permission:

- `lock_table`: each cell of the page's table that has no password, sleep or lock program in it. What an
  event makes of a stage, at once, and whether the window has the keyboard then. The two moves end by the clock alone.
- `lock_input`: one of each thing a person can do reaches a window while it is open, and none of them from the
  order on, while the cover comes and under it. What was held, a menu, a drag and a window's move end. A key pressed
  before the lock or during it is in no keyboard enter after it. A window and a layer surface that come under the
  lock wait. A token from before it opens nothing, nor does a press on the bar. An order while an app opens.
- `lock_line`, on both renderers for the first part: the check itself is the program that draws the locked screen. What
  it is told and offered, the first locked frame, a password, the presses, a menu, the cover in its place; then it dies,
  stands still, falls behind, is put aside, says what it may not, leaves a client behind, has a second screen, and a
  sleep with it, without its answer, and with a key between the two.
- `lock_cover`, on both renderers: over a red window that draws all the time, then over one that has stopped
  answering, the cover is whole within its time, and from then on no pixel is anything but the cover's. No frame
  is drawn under it, and no material is blurred. The pointer goes with the order. The desktop is the same after
  it, to the pixel. Then at scales 2 and 1.5, and the shrink way.
- `lock_starts`: with no permission, `none`, a good one, one that has passed, one too far ahead, and something else.
  Killed while open and while locked. What it starts has no `CREDENTIALS_DIRECTORY`. `--start open`.

A permission that lapses before the session is in front is a unit test: without a screen a session is in front
from its start. The lock over a real change of terminals was tried by hand on a virtual card (T1360's log).

And a window's exit (task T1116, `window_exit`), the same way. With the fade held at its start the
picture is the one with the window open, within 2: a plain window, one with a server's frame, and one
with round corners, a shadow, a material, its fill and a popup, each both destroyed and with its
picture taken away, at scale 1, and the last way at 1.5. A popup destroyed after its window, in the
same batch or a frame later, has no picture of its own.
Held at 53 and 100 ms it has the curve's share and size, and its full size with reduced motion. Left
to run, it draws frames for about a quarter of a second and then none. Of three windows two go and are
seen where they were; meanwhile a press and a key there are the window's behind, and a new window is
in front. Shown again, a window has no picture over it. One that the screen's edge cuts is drawn up
to that edge as it shrinks. At once, each with its reason: a client
killed, a window wholly covered, a full-screen one. Ten in one batch leave four pictures, three of
500x400 on 800x600 leave two, and a hundred in a row never pass the bound. On a second screen it leaves
there and not on the first, and an order to lock ends it. With `--pictures`, a window leaving at five
moments.

And its entrance (`window_enter`), with `ROUGE_COMPOSITOR_TEST_ENTERING=1`. Held at 40 and 100 ms it has
the curve's share and size, and its full size with reduced motion. Held past its end it is the window at
rest, within 2, in the same three forms, at scales 1 and 1.5. Left to run, it draws frames for about a
third of a second and then none, with one blur of its material. Held at its start, where nothing of it is
seen, a press and a key are its own. What it draws anew on the way is seen. Closed on the way, it leaves
from there. A full-screen window comes at once, and so do two of six that open together. With
`--pictures`, a window entering at five moments, and at rest.

And the two with a screen's desktops that move (`row_windows`; T629). The same is done with and without
the animation, and once the row moves the pictures are the same, within 2, half way and at rest again: a
window opened and one closed, then the row, by the check's order and by the key; and the row, then a
window opened and one closed, on both desktops and under the fingers, whose swipe is then cancelled; and a
window grabbed on its way in that the row takes along. Each comes or goes at once and says why. So does one
closed before a frame has the row at rest. The windows of a screen beside enter and leave meanwhile, and
one of them that reaches over is seen there as at rest.

Then the outside reviews' round on the shape (`shape_review`, each check naming its point), each
part on a compositor of its own: `set_controls` and a window geometry at the limits of an int, the
compositor answering and the buttons inside the window; a region of negative, huge and empty
rectangles with subtracts, reported as effective; a 1x1 window with no buttons; a subsurface's
own commit shrinking the window and the buttons following; a geometry starting at (12, 8) and the
buttons and the drag region placed from its origin; the right button, a press with another button
held, a popup over the buttons and a popup's grab each left to the client; no radius while
maximized, the radius bounded by half the smaller side, an explicit 0 square; a commit that changes
nothing recomputing nothing; `gone` after the toplevel is destroyed and a new toplevel on the same
surface starting clean; subsurfaces at the limits of an int; a 1x1 surface with an empty input
region and a geometry of 4000x4000 getting no buttons, a press there reaching the window beneath,
and our bar as wide as the surface; a geometry starting at (70000, 0) still hit at its surface;
and a client asking to switch between our frame and its own without committing keeping what it
had.
Then a layer surface's first frame (`layer_first`): a background's first buffer gets its frame
callback and `presented` within three frames; a commit without damage still gets its frame
callback; a background under a fullscreen window gets its frame callback within a second, the
screen idle, at its own deadline (a second after its last), not a fresh second later.
Then what a frame's times tell (task T609, `callback_times`), with every frame made to take 40 ms:
a new surface's callback comes before the frame's end, a window's within 15 ms of its commit with a
presentation time of the pass's start, and a covered window's soon after it is uncovered.
Then the window's mode (task T263, `modes`), each check naming its row of the design's table: every
request in every mode, with what is sent; the zoom button; every order of maximize and fullscreen
and back to the saved place; two requests before one commit; the person's drag out of maximized and
of fullscreen on a client that does not read; the guarantee (output-sized buffers cropped, fullscreen
refused again, after unmap and map, for a new window of the client, lifted by a press); unmap in
each mode; a client acknowledging and committing in each mode, which changes nothing; the toplevel
destroyed and the client gone in each mode, nothing left behind, a new window of the connection
mapping normal within the quiet time; a subsurface at the limits; a fullscreen window over a top layer and under an overlay
one, the overlay keeping the pointer; the backdrop (no client's press, the default pointer, the drag
from it); a popup above a fullscreen window; and the frame time with six windows, one fullscreen.
Then the second outside reading's corrections, each check tagged with its class and the findings it
holds: a geometry or a subsurface after the take-out lifts nothing, and nothing beyond the saved
rectangle is drawn or hit; a 20-point shadow around a fitting geometry lifts the crop; maximize and
back, or fullscreen twice, before a commit save the effective rectangle; a server frame and a resize
follow the saved rectangle; a popup past the crop is drawn and hit; a second window granted
fullscreen and waiting to map, and a mapped fullscreen sibling, are demoted at the take-out; the
client leaving fullscreen after the press, and entering it during the person's move (the move ends
there, the next modifier press takes it out); a modifier key, a press on the bar, a press kept by the
drag, a key delivered and a press on its popup leave the window's flag, a press on its content lifts
it; three refused requests, one reply each and one log line; a fullscreen window at the output's origin, its smaller buffer centered
by an offset that hits agree with; a decoration change on it; a take-out from a far corner of the
backdrop staying on the output; the default pointer over a frame; the usable area shrinking under a
maximized window waiting to map, moving without changing size, and shrinking under a saved place;
and an empty usable area. Then configures outstanding: a client that reads and never acknowledges,
resized by 200 motions or sending 201 maximize and unmaximize requests, has 64 outstanding and,
after one acknowledgement, gets exactly one configure with the latest state; a take-out during
such a storm moves the window at once. Then the third round (the take-out rule): on a client that
answers and on one that has stopped reading, the modifier press takes a fullscreen window out at the
press, before any motion, and it stays out through an unmap and a map before the release; a popup
grab on the fullscreen window does not stop it, and the popup is dismissed; within the quiet time
another app's fullscreen window behind is brought out, a new connection's window that asked to
start fullscreen maps normal and is refused once mapped, a window pressed in since may go
fullscreen, and after ten seconds the other app is granted while the window taken out is still
refused; a layer surface mapped under a still pointer gets the press, and the window's flag stays.
Then the narrow reading of the take-out: a client that leaves fullscreen, plain or back to
maximized, when the modifier keys arrive is flagged all the same and a new window maps normal; a
screen-sized popup grabbed on a fullscreen window (with the Control key's serial) or on a normal
one, answering or stopped, is dismissed by the press, the pointer reaches another window, and a grab
asked again with a serial from before is refused; a normal window of the screen's size above a
fullscreen one does not shield it, and both are flagged.
Then rulings 3 to 5: a client's move or resize request on a maximized window is refused; the client
maximizing during the person's resize ends it, the maximized size standing; a left-edge resize's
last commit after the window went fullscreen moves nothing; an unmap during a resize sends nothing
more and the next map starts afresh; a resize's last configure held back by the bound keeps the
opposite edge through both commits; maximize after a take-out leaves no crop and a press anywhere
counts; a commit before the restore is acknowledged lifts no crop, one after does; an outward resize
lifts the crop; a desynchronized subsurface's own commit lifts it; 200 popup repositions never
acknowledged get 64 configures, then one; a take-out from the far corner keeps the point pressed on
the window; a drag to each edge keeps 40 points of the window on the output.
`--only STEP,...` runs some steps by name, for a quick local run.

Then a window whose app is not answering (D202 point 2, `stuck`), with the styled test painter: a
probe that stops reading, acted on, is darkened, and a spinner at its center turns (two pictures
200 ms apart differ round it); a drag from anywhere in it moves it, the app sees no button but the
press that pinged it, and the three keys typed meanwhile reach it; the layer and the spinner go
within a second of its reading again. A server-framed one: its content darkened, its bar not, and
the bar still moves it. A rounded one: its corners darkened as the rest. Maximized: a drag in it
takes it out; fullscreen: nothing moves. With no painter, a still ring drawn in code; with
`ROUGE_REDUCED_MOTION=1`, one phase held. Then the outside reading's points on it (S1 to S8, in
[docs/window-frames.md](docs/window-frames.md)), and two hundred stuck windows of one client: one
copy of the spinner's cell a frame, and the frame time. Then the second pass's: the first press
after the timeout is the frame's (a popup grab, a drag and drop), the keyboard back on the popup's
toplevel, a popup made while stuck dismissed, a move asked while stuck refused, a ping whose bind
is destroyed, a client gone before its timeout, a stuck shaped window's close under its popup. Then a
window that shows by itself that its app does not answer (T662): one that says it always and answers
is as any other; once it does not answer, no layer and no spinner of ours, its close sent, and the
rest as before; with the word taken back, from that commit on, our layer and a close that is not sent;
one that stops altogether after it said so; and the same in our frame. Then a new window's first place (T299,
`first_place`), under a bottom strip with an exclusive zone: windows that fit are not resized, and
each one's whole frame, bar included, is inside the usable area as the cascade goes on; one too
tall or too wide is shown at once at the area's top left, 8 points in, asked for the fitted size
(a side that fits kept, the bar counted), and inside the area when it obeys; one that does not stays
as placed; a configure sent, or held back, before the client acknowledges the fitted size carries
it, and one after does not; a client that keeps within its
bounds opens fitted at its first frame; a geometry near `i32::MAX` with a server bar is placed
without overflow; and with a usable area shorter than the bar, a window is placed on the output.

Then our cursors (T312, `cursors`), at 1x, 1.5x and 2x against the test painter's stand-ins (a box in
the name's own color, its hot spot a quarter of the way in, marked by one white pixel): the arrow
over nothing with its hot spot at the pointer; a shape a client names, a near name, and a name with
none (the arrow); the arrow again off the client's window; a resize grab's edge and a move's arrow;
the resize shapes over our frame's left edge and bottom-left corner; the wait cursor centred on the pointer
and turning, progress with its spinner over its disc, and nothing turning once it is another;
and with no painter, still a pointer.

Then the pictures of our cursor theme (T106, D218, `cursor_pictures`), at 1x, 1.5x and 2x, with
the theme in `desktop/cursor-theme` and the probe sending its frames as they are: text, pointer
and progress from a GTK 3 style commit (24 pixels at buffer scale 1), a Qt or SDL style one (48 at
buffer scale 2) and an SDL style one through a viewport, each drawn as our stand-in; an older
name's link the same; a frame of the wait cursor's turn drawn as our spinner, turning at the
display's rate; and drawn as sent: the text frame with one byte changed, the same with its hot
spot two points off (one point off is ours, at our hot spot), a custom cursor; a hidden pointer
stays hidden; a turned buffer is drawn as sent. Recognized or drawn as sent, its frame callbacks
come at the display's rate and the buffer it replaces is released (the outside reading's finding
6). A miss is said once when it changes, not each frame. With the cursor debug mark on, a green
square on a recognized picture, a magenta one on a changed one, and the miss said at info once;
off, no mark. A cursor whose pool is cut before it is read: the read faults, and the compositor
lives on. With `ROUGE_CURSOR_RECOGNITION=off` (and the mark switched on at start: magenta), and
with a theme folder that does not exist, the picture is drawn as sent and the log says so in one
line. A cursor's hot spot moved by a buffer offset (T382): a custom cursor drawn where it asked, a
theme picture recognized at its new hot spot, and offsets at the integer's ends overflow nothing.

Then the window shadow's reach (T329, `shadow_reach`), at scale 1 and 2, with the test painter's
band: the design's reach (59 points) accepted and drawn all the way; a reach over the limit
refused by the painter, and the window has the shadow made in code all the same; and with no
painter, that shadow, reaching no further than its own 16 points. The control socket's
`test_shadow` (test input only) shows a window's shadow piece asked exactly as a frame asks it
(`frames::shadow_key`), and says whether it is painted and how far in from its sides the window's
edge is, in pixels (`reach`): kit's painter check
(`kit/packages/components/test/painter.py`) asks the real painter for every window shadow of the
design's tokens that way.

Then scrolling (T369, `scrolling`), with the probe summing the `wl_pointer.axis` it receives and
the control socket's `test_scroll` (test input only; each event may carry its own time,
`time_us`, so a stroke's speed is exact): the feel read back, T404's curve by default, where a
finger's 60 units at 750 a second arrive as 52.82 points and then its stop, 20 at 250 a second
as 13.21 and 400 at 5000 a second as 682.26, and a wheel's click untouched; set linear, the 60
units arrive as 60 points; at gain 0.5 and `v_half` 750, a stroke at 750
units a second gets a quarter and one at 250 an eighth; a wheel's click (15 points, one step) and
a continuous source arrive as they came; with `top` 2 and `v_grow` 750 (T404), a stroke at 750
units a second gets one and a half times its units and one at 250 1.1 times; values out of bounds
refused, changing nothing; `v_half` set alone keeps the gain; and `"default"` puts the defaults
back. Then a touchpad's hold (T449) with `test_hold` (`{"phase":"begin","fingers":2}`, then
`{"phase":"end","cancelled":false}`; `"device"` names one of the check's touchpads, 0 by
default), the probe holding a pointer-gestures hold object: the global is offered at version 3;
a two-finger hold's begin and end, and a one-finger one's begin and cancel, reach the surface
under the pointer as they came; none reaches it with the pointer elsewhere; a malformed hold is
refused. The touchpad step checks that `test_hold` is refused without the test input.

Then a pinch (T1025, `pinches`) with `test_pinch` (`{"phase":"begin","fingers":2}`, then
`{"phase":"change","scale":1.25,"turn":2.5,"dx":1,"dy":0}` and `{"phase":"end"}`), the probe holding
a pinch object: its scale, turns, travel and end reach the surface under the pointer as they came;
one of three or four fingers reaches none; one whose pointer goes to another window, that a window
mapped on top or a grab takes, or whose surface or client goes away ends there, and no other window
gets anything of it; of two touchpads the latest wins. `glides` has a pinch ending a glide.

Then one scroll distance in every app (T755, `toolkits`), with probes that map a file named as a
toolkit's (`PROBE_MAPS`), each in a folder no system has: each is known as that toolkit, 60 points
of a finger move its content by 60 once multiplied by its factor, as do 20 made of steps of a tenth
of a point, down and across; a wheel's click and a continuous source are untouched; widgets beside
Quick's library are Qt Widgets, but not with its controls or the web engine; the mixed and the
unmarked ones are unknown, and sent what they were before. Then with each read held for a second
(`ROUGE_COMPOSITOR_TEST_TOOLKIT_MS`, test input only): the window waits its 100 ms and no longer,
the control socket answers meanwhile, the client stays unknown once the answer is in, and 40 such
clients at once all get their window.

Then the glide in other toolkits' apps (T755, `glides`), with the same stand-ins and what each gets
read from the probe's log, by the events' own times: after a flick at 3,000 points a second, the
content of a GTK 4, a GTK 3, a Firefox and a Chromium window goes 681.5 points, as in our apps, never
more than 5 off our curve; one stop, at once or 300 ms after the last movement as the README's table
says; each thing that ends a glide, a window that opens over it too, with what is sent and in which
order, and for GTK 3 the pointer that leaves, after which it is sent nothing; a mouse, one finger that
rests and then moves the pointer over the window, and three fingers end nothing; a second flick in
the first's glide is one scroll with one stop; a lift at 50 points a second does not glide; the
screen is not drawn any more once a glide is over; and a window closed in its glide leaves none of it
to the one behind.

Then holds in progress (T449, `holds`), with probes that count what they get and say when a begin
is still open or an event came out of order: two begins in a row (the first cancelled at the
second) and an end with none in progress; the pointer leaving mid-hold and coming back before the
end; a hold begun over no surface with a window mapped under the pointer before its end; a window
mapped on top mid-hold; the surface destroyed mid-hold and a move grab and a menu's grab starting
mid-hold, each read before the touchpad's end (the cancel has come, and the end adds nothing); a
menu opened from the keyboard while the pointer rests on another client's window (neither gets
the hold; that window gets them again once the menu is gone and the pointer has moved); two
touchpads' holds overlapping (the latest begin wins); three and four fingers; a time of 2^64 - 1
microseconds. In each, no client is left with a begin open and none gets an end with no begin or
another surface's hold. Seen to fail: without the menu's `cancel_hold` its check had a begin left
open, and without the menu rule the other window got the hold. A pause of the session cannot be
made headless: the unit tests of `Holds` cover what it does.

Then the touchpads' settings (T370, `touchpad`): read back, all on by default and no device
headless; one or two set keep the others; wrong values refused, changing nothing; `default` puts
them back. What each setting does on a device is in the unit tests (`src/touchpad.rs`, against a
stand-in for libinput's calls).

Then the desktop's rounded corners (T431, `desktop_corners`), under a bar that reserves the top
edge, over a background and a strip at the bottom, on both renderers at 1, 1.75 and 2 and at 1.75
the shrink way:
- off by default, and set back to 0 or `"default"`, the picture is the one before, byte for byte;
- on, every pixel of each corner's square is the picture with them off times the curve's coverage
  (a copy of `corners.rs`'s in the check), within 3 of 255 (64 in the shrink way, which smooths;
  there, on pixman, only the top-left corner is judged and the others measured, see the known
  limits). Every other pixel is the picture with them off. The bar is whole; the strip is cut;
- `"top"` rounds the top two only; bad values are refused and change nothing;
- at 1: a maximized window is cut, and a press in the black reaches it; with them on, the pointer
  moved is not a whole frame (`damaged_px`); the scene drawn in full (`bench`) costs at most
  1.2 ms more with them on (MEASURE); a full-screen window is whole, and `drawn` says false.

Then the wallpaper (T810, `wallpaper`), on both renderers at 1, at 1.75 and at 1.75 the shrink
way. The other steps run with `--wallpaper none`, so that one known color is behind their windows.
- With nothing asked, the display shows the gradient, within a level of the formula (1.6 in the
  shrink way, which smooths), and its three colors are the ones in kit's background program. The
  reported color is the picture's mean in light. One picture was made; at rest nothing is drawn.
- A window that comes, moves, goes full screen and back, and closes leaves the gradient whole each
  time, with no other picture made. So does a layer over the whole display, as an older image's
  background program has.
- Another scale the exact way keeps the picture; the shrink way makes one of its own size, and
  going back makes one of the display's.
- `--wallpaper none` is the plain color, with no picture and no color. Another word is refused.

Then the focused window's feed (T431, `focus_feed`): a piece whose file says `feed = yes` has a
feed that starts with `{"feed":1}` and `{"focus":null}`; a piece without the key, a `--shell`
piece and an ordinary client have none, and the piece cannot write to its own. A window that takes
the focus as it opens, its title changed (escaped as JSON), another window, its close are each a
line, and the same state is never two lines in a row; a popup or a layer surface taking the
keyboard is none. A window unmapped while a layer surface has the keyboard is no longer the focus,
and mapped again it is; the keyboard on a window that is not mapped (the check's `test_focus`) is no
focus. Control characters, separators and bidirectional controls are taken out,
and a title of 600 characters is cut to 512. 10,000 titles set by a window without the focus build
no line (the control socket's `feed` counts them), and by the focused one a line a turn of the loop
at most; 5,000 each followed by a roundtrip build a line every 16 ms at most (MEASURE). With 2.5 s
of titles of 2 KB set while the piece reads nothing, the control socket answers at once, and the
piece then reads fewer lines than were built, the last the latest; a feed that cannot wait for its
piece (the check's fault) is closed, in one line of the log. A piece
started again gets a new feed from its version line.

Then the system keys (T555, `system_keys`): a piece whose file says `keys = system` has the version
and a state with `capsLock`, and a piece with the feed only has none. Each of the eleven system
keys pressed with a window focused is one line to the first piece, in order and not repeated, and
none reaches the window or the second piece. Volume up held for a second is its press and 6 to 12
repeats, and nothing after its release; mute held is one line. Caps Lock on, then off, is a state
line each (the focus kept) for the first piece only, and reaches the window as two keys. A third
piece that asks, later in the order, is refused the keys in one line of the log and has its feed
without them. Started
again with no piece that asks, the system keys reach the window and no piece is told them. Then the outside readings' cases, each a check that fails without its fix: Shift+Play is
the bar's, and only Shift reaches the window; no serial from the window's last key to a kept key's
release lets the window grab; a held volume key is in no keyboard enter, of a new window or of a
window pressed; a bar started again under a held key is told no repeat, and the key stays kept;
a key held 2.5 s repeats until the bound (1.5 s in the check, `ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS`
with test input only), in one line; a bar that closes its feed and lives on gives the keys back to
the window, in one line, and so does a bar left stopped (it exits 69). A volume key pressed and
kept, never released, then tapped once the bar's feed is closed: the seat still holds it and
absorbs the press, its release stays kept (the window never had the press), and the next tap
reaches the window, press and release (the second reading: a release goes where its press went). The releases sent when the
session pauses and a keyboard unplugged are the screen backend's and not in the headless check;
the record they share with the ordinary release is unit-tested (`state.rs`, `release_decision`).

Then the launcher's panel (T972, `launcher`), with a test client as the piece that has it. The key
before there is a panel is remembered, and a process that has drawn nothing is not ended. The panel
is on the screen in the first picture after the key, with the letters typed at once, and the key held
counts once. The key again, a press outside (which reaches no window; the next one does) and the
shell close it, and the window has the keyboard. Kept off the screen, it gets one callback for one
commit, at most 62 in a second when it commits at each, and no frame is drawn for it; a new size and
scale reach it, and the next opening shows what it drew meanwhile. The key does nothing while another
surface has the keyboard, closes an open menu, and ends an earlier token. A process that draws and
has no panel is ended once, not at the next presses, and again once a panel was shown; the key that
ended it opens nothing after, nor one pressed twice. The times from
the key to the screen are printed (MEASURE).

Its edges (`launcher_edges`): with a button held on a window the key waits, for longer than a panel is
waited for, and the panel opens at the release, over the window that the release brought forward, whose
press and release are its own; a button held on the panel as it closes stays the panel's. On a layer
under the windows it is not ready, and open it closes as it goes there. A key given up is none. The
feed's state line says whether it is open and how often it was. Kept, its feedback is `discarded`, a
popup is dismissed, and it is told of no output as its size changes; closing takes a popup with no grab
along. A picture taken away is
answered with nothing, and it can come back. With no size of its own it has the display's. A process
that ends while a child of it holds its connection: the panel is let go, and what that draws is no
picture of the process that runs next, nor a panel that it makes the launcher's.

Then the desktop's end edge (T1731, `edge`), with a test client as the desktop's program. The movement is
read from the frames drawn, 20 a second so that none is missed: in each, the edge is where the standard
Move has it as that frame began, in, back and turned round on the way, and every row is the desktop up to
there and what lies beside it from there. At 60 a second the pixels drawn again are counted: the strip once
and the corners. Presses beside it, on the bar, a window, the desktop and the dock; who has the keyboard;
menus of the column's, the bar's and an app's; reduced motion; a second piece that asks; other scales. Its ends
(`edge_ends`): the launcher's key, a prompt, a window over the whole screen, the lock, the surface, a
program that hangs, says nonsense or ends, a press on another screen and the main screen that goes, each
with the reason the program is told; and that it can tell an ask refused from one that came and went.

Then the time an app takes to open (T455, `opening`), 1.5 s at most there, from the bar, from its menu
and from the launcher: nobody has the keyboard and no window is active; what is typed reaches no window
and leaves the token good; the token's window has the keyboard, and is told nothing of a key still down.
Escape, the end of the time, a press, the launcher and a prompt each give the keyboard where the rule
says. Another window that opens stays behind. The panel comes back for an app that did not open, with a
mouse button held at its release, and not once something was typed or the time is over.

And its rules where something goes meanwhile (`opening_edges`): the window that had the keyboard closes, before
the app is started or after, or is unmapped, and another opens; a letter with the panel still there; a menu of
the panel's, of a surface that has the keyboard at a press, and a second one; a prompt before the token; a
second token for one press, and a late one; a dialog of the window's, which stays over it; a modal one, its
app's or another's (T664), which gets the keyboard in its window's place and not before; a press on another
window, on the dialog and on the bar, and the launcher's key, with nobody else told of the keyboard in between;
the panel asked for by the number of its opening, at a button's release, twice within its time, and by a
process that ended. After a press on the desktop, the launcher and a prompt give the keyboard to nobody (T1059).

Then the lesser findings of the outside readings (T303, `lesser` and `control_file`): a frame
asked before a maximized window's first commit leaves the bar's room; a maximized window is placed
by the frame it has committed; one configure for a decoration request; a configure held back is not
sent after an unmap or a destroyed toplevel; a press that reached no client keeps its release from
clients; a window back from fullscreen keeps its bar on the output; a fullscreen window has no
frame; a covered window's callback asks no further wake-up; the pointer's focus after a popup under
it goes and at the end of a move; a client's move on a maximized window takes it out; and the
control socket's file taken over when stale, removed at a clean stop and at a death by SIGSEGV,
SIGABRT and SIGBUS, and a connection to it let go of as soon as it has ended. In `speed` (T1513) the
thread that draws has its request for a fast core where the kernel takes one, and no other thread of the
compositor and no program it starts has it; a kernel that refuses is named once in the log. The same for
its short turns (T1577), on a kernel that has them. In `stuck`, a
translucent rounded window's corners and a rounded window smaller than the spinner.

Then the first click (T275's C1, D213, `first_click`): a press on an inactive window reaches its
app before the window's keyboard enter and activation, and nothing is raised while it is held; at
the release the window is raised and activated; a press on the active window brings nothing else;
a popup grab and a move with the first press's serial raise and activate at once; a drag with it
leaves the window behind and inactive through the drop.

Then activation tokens (task T511, `activation`), with a token's life cut to 3 s
(`ROUGE_COMPOSITOR_TEST_PRESS_MS`, test input only): a good one from a press, its release, a key
and the launcher's press brings an open window forward, waits for a menu's end, for the launcher
to give the keyboard back and for a held button; each that must open nothing (no serial, a made-up
one, another client's, an enter's, a second use, a later press or key anywhere, too old, from a
client that is not answering) leaves the keyboard and the order as they were and marks the window;
a token whose window goes, or is shown, before it is used; the mark's end; the limits, and what a
client that goes leaves behind; and a log at its most detailed that holds none of the tokens given.
A new window with no token opens under the one with the keyboard, marked, and the feed names its
app, but for the exceptions, each a case. In every other step the check's windows open as ones the
person asked for: with `PROBE_CONTROL`, the client gets a press's token from the control socket
(`test_token`, headless only).

Then dialogs of another app's window (task T664, `dialogs`): the handles and their limits, the hold
and each way it ends, what was begun before it, the keyboard, the place (with both painters; the rest
with one), and orders that nobody means. [The page](docs/proposals/foreign-dialogs.md) lists them.
`--only dialogs_cost` measures them with 1,000 windows; it is not in the usual run. What real toolkits'
dialogs do is `test/toolkits/dialogs.py` ([docs/toolkits.md](docs/toolkits.md)).

Then windows that are opened again (task T423, `windows_return`): where each is after it was closed, hidden or
killed, after the compositor's end and after its kill; on a smaller screen and then on the first one; before the
bar has come; its modes, its own sizes and its bounds; dialogs; whose a session is, and one that another
connection takes over; each error of the protocol; the shares; and the file: what is in it, that an idle window
writes nothing, one that cannot be read, and one that is read late, with the apps that ask before that. The time
between two writes is cut to 0.1 s (`ROUGE_COMPOSITOR_TEST_PLACES_MS`), and `ROUGE_COMPOSITOR_TEST_GUARD_MS` is a
disk that takes that long for the first write of the guard (both with test input only).

Then the windows of the last session (task T426, `windows_come_back`): what is written of them; in which order
their apps are to be started, and what a program that starts anew is told; where each window goes and who has
the keyboard; a fault while they come back, one right after it, three in a row, and the offer after them;
Shift; a disk that is slow, and one that takes neither the record nor the guard; an app that hangs, one that
shows nothing, and nobody who starts any; what an app says that it brings, and one that asks before that is
decided; which windows an app may still be asked for, while a write is not done and after a kill, and each case
in which that is not known (T1771); the setting; and each end: told by the account service, by the login
service (a bus of the check's own, `LoginBus`), a second time, taken back, with no new line to be had and with
the bus gone, by a login service that started again, by one that did so as the machine stops, told by nobody,
and one that does not come; and an app that calls its window by another name again and again. Time runs up to
60 times as fast where it is waited for (`ROUGE_COMPOSITOR_TEST_RESTORE_SPEED`).
`ROUGE_COMPOSITOR_TEST_RECORD_MS` is a disk that takes that long to be read,
`ROUGE_COMPOSITOR_TEST_RECORD_WRITE_MS` one that takes it for each write, `ROUGE_COMPOSITOR_TEST_SHIFT=1` is
Shift held, and `ROUGE_COMPOSITOR_TEST_BEHIND=1` a start behind another session, until `test_front` (all with
test input only). Not shown here: that the kernel says so of a real keyboard, which was tried on the test PC,
and a real session that comes to the front with Shift held.

Then the machine that sleeps by itself (task T1552, `machine_sleeps`): when the login service (`LoginBus`) is told
that nobody is there and that somebody is, by the time in the file, by a new one, by `never`, by another word and by
no file; the wake that nobody follows, a sleep that was called off, an input before the word that the machine woke,
and a word that is not the login service's; a login service that is there after the compositor, and one that gives
no answer; a film; and what the unit is told meanwhile. The signs of life come more
often (`ROUGE_COMPOSITOR_TEST_ALIVE_MS`), and `test_idle` with `slept_ms` is a sleep of that length (both with test
input only). Not shown here: a real sleep, and a compositor that hangs. The words to the service manager were tried
with a program of a few lines under a real one.

Then the keyboard's layout (task T1774, `keyboard_layout`), with a locale service of the check's own (`LocaleBus`):
at the start; a change while a window has the keyboard, while Shift and a key are held, with Caps Lock on, and while
the lock's password field is there; a window opened after it; what cannot be used; a service that goes and comes; a
flood of signals; a bus that goes; a service that never answers, and none; and the person's own file, over the
computer's while it is there, in a folder made after the start. What a client types is what the probe makes
of the keys by the keymap it was given (`typed`).

Then what is under the pointer (task T1039, `pointer_lookup`; [the page](docs/proposals/pointer-lookup.md)): a motion
passes over the windows that are not near it, and each window's place is kept on it (`src/placed.rs`). Over
the whole output, the answer is compared with that of every window asked, and each kept place with the
library's list, after each way a window's place, size or parts change. It draws nothing, so one renderer does.

Then the shell's pieces from folders (task T253), in two folders of the check's own
(`--shell-folders`): the pieces start in their order; the later folder's file replaces the
earlier's of the same name; an empty file removes a piece; a file with no command, an unknown
key or a missing program is logged in one line and skipped while the others start; a file not
ending in `.shell` is not read; and with the default folders, a piece in the user's config
folder is not started. Every other step runs with `--no-shell-folders`. Then the outside
reviews' points, each a check named after its point: a bad file in the later folder leaves the
earlier good one (A1); a symbolic link, a pipe, a file over 4 KiB and a folder given as a link
are bad (A2); a program this user cannot execute is bad (A3, judged when not run as root); a
non-breaking space does not split, `order = +10` and a file of comments only are bad (A4); a name
not UTF-8 is logged, and "removed" only when there was a piece (A5); a piece from a folder does
not see `NODE_OPTIONS` or `LD_PRELOAD` planted in the compositor's environment and sees
`XDG_RUNTIME_DIR`, `PATH=/usr/bin` and the four base folders but not `XDG_DATA_DIRS`, while a
`--shell` line keeps them, and that it is given `KIT_LANG` and `PANGO_LANGUAGE` (B6); standard input is
`/dev/null` (B7); with test-only faults (`ROUGE_COMPOSITOR_TEST_FAULT`, headless and
`ROUGE_COMPOSITOR_TEST_INPUT=1` only), a child whose watch fails is killed, reaped and counted, a
restart that cannot be scheduled leaves the piece stopped, and a child whose error output is not
read is not blocked on it (B8); an over-long error line is logged cut, and a failed start does
not report the previous run's line (B10). The unit tests hold the owner rule, the program's
verdict (A3), the parsing (A4) and the move of a descriptor above 2 (B9, in a forked child).

Then the display scale (task T292, `scales`), each check naming its point. The default from the
panel's density: none given, 1; a 13-inch 2560x1600 laptop panel, 2; an aspect ratio given as a
size, 1; a 27-inch 2560x1440 screen, 1; `--scale 3` over the default; `--scale auto`. At 2 from the
start: the output 800x600 pixels and 400x300 points; a client is told its preferred buffer scale,
2, and its buffer, a pattern whose every pixel differs from its neighbours, is shown one for one;
a fractional-scale client is told 240 and its buffer through a viewport is shown one for one; a
client that draws at 1 is enlarged to twice its size, each of its pixels an exact 2x2 block; a
frame's pieces are asked at 2 (the test painter's `--line` draws a 1 pt line as the nearest whole
number of pixels: 2); the pointer lands in the window where its arrow is drawn; what a client
may send about scale (a buffer its scale does not divide, a buffer scale of 0 or below, a viewport
of 2,000,000,000 points, empty or negative) leaves the compositor up, drawing and listing, through
changes to 0.25, 8 and back; a background layer is configured in points. A change at run time from 1 to 2 and back: the answer, each client
told, and the picture equal pixel for pixel to a fresh start's at each scale (a framed window, a
plain one and a background); the output drawn again; a maximized window configured to the output
in points at each scale; the background laid out again; scales out of bounds, values that are not
numbers and another output refused, changing nothing; `"default"`. The unit tests hold the
default's rule and the nudging.
Then the scales between 1 and 2 (`scale_ways`), on a 1200x900 output: at 1.25, 1.5 and 1.75
nudged (to 5/3) the exact way, a fractional-scale client is told the exact scale and its buffer is
shown one for one, a whole-scale client is told 2, and a frame's 1 pt line is the nearest whole
number of pixels, unbroken across the bar, the content on the next row; at 1.5, two windows side by
side at odd points meet with no gap and no blended column; in the shrink way at each scale every
client is told 2, the picture is the screen's size and a window is where it is; fresh starts at 1.5
each way give different pictures, and switching the way at run time gives each fresh start's
picture pixel for pixel; an unknown way is refused. Then what the outside reading of the scale
found (`scale_review`, each check naming the finding): in both ways at 1.5, a client paced by frame
callbacks gets them at the output's rate with its presentation feedback, and commits that change
nothing draw no frame; a cursor surface not shown at a change, and a drag's icon during one, are
told the new scale; a window is told its scale before its configure, and a maximized one is
configured once; a move held through a change ends; six windows cascaded on a small output at 8
(fresh and changed) stay on it; a moved window stays where it was moved through 2, 1, 2; a window
decorated after its placement is placed again with its bar, as a fresh start places it; a window
on the edge changed from 2 to 1 is not flung away; the shrink way refused over the renderer's
limit, and exact for real when its picture cannot be made when drawing, the client told; a start
in the shrink way over the bound is drawn exact and says why; popups dismissed at a change; the
pointer at the far corner keeps its pixel; a framed popup at 1.375 starts at the pixel of its
place; at 361/120 a fullscreen window reaches the right and bottom edges in the shrink way (a
background layer's strip is printed as NOTE). Then what that reading left (`scale_follow`, T352):
in the shrink way at 1.5 a window opened after the switch is told 2; a framed window moved a point
at a time at 1.25, 1.5 and 1.75 (and at 1 and 2, the control) is the same picture shifted by whole
pixels, its bar's line exactly over its content's columns and the content's first row and column
shown; a buffer at 2 on a screen at 3 is enlarged smoothed, and one at 1 alone at 3 sharp, each
pixel a 3x3 block. Then the two outside readings of that work (`scale_follow_review`, T352):
a still window keeps the right filter when the filter changes on frames running, and behind an
opaque fullscreen window; a viewport's sampled part decides its enlargement (60x60 shown at
100x100, and 100 at 101, smoothed); a popup at 2 on a screen at 3 makes the frame smoothed; a
client's cursor decides only where it is drawn; in the shrink way a cursor surface is told the
screen's scale; a fullscreen window's backdrop reaches the last row and column (1366x768 at
1.25, 1440x900 at 1.75); a popup on its window's edge meets the content at 1.25 and 1.5. Then
windows after a change (`scale_after`, T361), on 1280x800: a window nobody moved, larger than the
room at 1.5, of a client that keeps within its bounds and of one that does not, fitted at 1.5 and
back at its place and size at 1; a moved window the same; one moved, resized by the person or
resized by its client while fitted keeps that size and is not put back; 900x700 at 1.25 keeps its
width and fits its height, fits at 1.5, is as it was at 1.25 again, and is home at 1; a maximized
or fullscreen window taken out at 1.5 is fitted and is home at 1, and one taken out at 1 is home;
a reserving piece added at 1.5 and gone leaves the home, and one that stays gives the window its
size back in the room left. Then where a window lies at 2 under a bar of the shell (T956), after the
change, once its client has chosen its size again (a configure that asks for none) and back at 1:
one whose smallest height is more than the room, not moved and moved, and one whose smallest width
is; one as wide as the room, and one a little narrower; one the person hung over a corner; one taken out of maximized, with a size of
its own and without; one opened at 2. Then
`scale_cost` prints, without judging it,
the time of a whole frame at 2560x1600 and 3840x2160, 1.5 nudged, each way (MEASURE lines).

`.github/workflows/desktop.yml` runs the `checked` build with `test-hooks`, the unit tests (`cargo test --profile
checked --bins`: today the rule on owners and modes of the pieces' folders), `cargo clippy -D
warnings` and this check on
arm64. The job with the virtual card also builds the program without a feature, runs `test/plain-check.py` and
clippy on it, and `test/shown-check.py` with it; all of it on
arm64 on pushes to `main` and `kit/` branches that touch this folder, and on x86_64 too on `main`
and in a run that `kit/tests/tools/ci desktop` starts (T990); on a branch, a first job of
a few seconds ends the run when the branch changes nothing of the workflow's paths against `main`
(a merge of `main` brings other parts' files into a push; T375). The toolchain is
`rust-toolchain.toml`'s, the same as `kit/`'s. For each processor type one job builds the programs and
hands them on as an artifact, and eight jobs side by side take them and each run one part of the check
(`--shard K/N`, the job's place in the matrix; T2128). The unit tests, clippy and the cursor theme's check
are a job of their own, which no part waits for. A green run gives its verdict in 13 minutes when runners
are free (12 min 56 s and 13 min 25 s, runs 52142566336 and 52139609414 on 2026-12-27; 14 min 50 s in
52145199835, whose jobs waited for runners): the build about 3 minutes, a part 8 to 10. Four parts that
each built for themselves took 23 (run 52132740676). Both architectures pass the same 8,272 lines.

**A wait for the clients** (`caught_up`): where a step has nothing of its own to wait for, it asks each
probe to `sync` (it has then taken all the compositor told it, and the compositor has its answers) and
waits until the compositor has no frame `due`, because a headless `picture` is the last frame drawn and
not one drawn for the asking. A pause stays where something happens by the compositor's clock, or where
nothing may happen for a stretch.

A new step's time is
printed by the check: add it to `STEP_SECONDS` so that the parts stay even. Before a part's first step on a renderer, the check starts the compositor once on it, draws
a window and then a background over the whole output, and takes a picture of each (it checks
nothing): llvmpipe's first start takes seconds, and the first frame of a buffer that covers the
whole output compiles a variant of its own (about 68 ms on a runner, against the 50 ms that
`layer_first` allows; T380), so a step that came first would otherwise pay them in its own
timings. Each step then starts from a copy of Mesa's shader cache as that warm-up left it, and
from nothing an earlier step compiled: the order of the steps, which the parts change whenever a
step is added or weighed again, cannot change a step's timings.

### Two X11 apps on two X servers

`test/x11/apart.py` runs two X11 apps, each on an X server of its own (D196,
[docs/proposals/x11-apps.md](docs/proposals/x11-apps.md), section 8). Neither can list, picture or
read the other's windows or send them keys, and copy and paste between them works both ways.

- **Where**: a step of the workflow's `touchpad` job, on arm64 (T1784). It adds 55 s: 10 s for the
  packages, 25 s for the bridge, 20 s for the two runs side by side (run 52008898703, 2026-12-26).
- **The bridge** (xwayland-satellite) is the one the image ships: `test/x11/run.sh` reads its pin,
  its patches and its options from `os/` and builds it. A change of those under `os/` alone does not
  start this workflow.
- **The X server** is the runner's, not the image's.
- **A second run has both apps on one server**, where each of the 18 lines that say "cannot" must
  fail. They print `RED`, not `FAIL`.
- **`UNJUDGED`**: a package, the bridge's source or its crates could not be fetched, or the X server
  lacks what the check uses. The step is then green and nothing was checked: read its line in the
  job's summary.
- **By hand**, on a machine with Xwayland: `bash test/x11/run.sh target/checked/rouge-compositor`.

### Other toolkits: a check run by hand

`test/toolkits/` runs real GTK 4, GTK 3, Qt 6 (Widgets and Quick), Firefox and Chromium windows, and
Electron's where its release is unpacked (`--electron`), under the headless backend and reads each
one's own scroll position. It tells how far each toolkit's content moves for a finger's movement,
and whether it adds a glide of its own to the compositor's. The findings and how to run it are in
`docs/toolkits.md` (T479).

- **What it takes**: Fedora's prebuilt packages, unpacked without root by `fetch.sh`: 456 MB
  downloaded in about 50 s, 1.4 GB unpacked. A window starts in 1.6 to 3 s. One toolkit with
  three cases takes 13 to 15 s, so all five take about 75 s plus the download.
- **Where**: by hand, on the remote build machine (`kit/tests/tools/remote`), in the kit
  container. Not in the desktop workflow: that is too much download for every run while nothing
  is built on it yet.
- **When**: at a release of one of these toolkits, and with any change to how the compositor
  scrolls other toolkits' windows.
- It drives the windows with `test_axis`, test input only.
