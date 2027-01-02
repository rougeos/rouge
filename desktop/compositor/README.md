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
  - Input comes from libinput: keyboard, pointer and scroll. The compositor follows udev for its
    seat itself and hands libinput one device at a time, through its path backend
    (`src/seat_input.rs`; T3195), so that a device can have another reader: every event node that
    libinput's udev backend would take is taken, at the start, at hot-plug and again after a
    pause. One that cannot be opened is named in the log and left out until udev tells of it
    again or the session pauses and returns. `test/input-devices-check.py` compares it with the
    udev backend itself. Each device is taken from the session once (`src/devices.rs`).
  - A touchpad can be read by our own reader instead (`src/pad_reader.rs`; T3195,
    docs/proposals/touchpad.md, 6.1), which makes the kernel's events into the frames of a
    recorded trace. **Off**, with no setting for people: `set_pad_reader` on the control socket
    switches it for every pad or one. A pad can be ours if udev marks it a touchpad and it has
    type B contacts with tracking ids (not semi-mt), a resolution on both axes and a button or a
    button pad, built in or not, however it is connected. Each has its own switch, state and
    fault. A pad of ours that reports one tracking id on two contacts, a position outside its
    axis, or loses events more than three times in ten seconds goes back to libinput, with one
    line in the log. Until the touchpad library is joined (T3198) the frames are only counted,
    so a pad of ours moves nothing. `test/pad-reader-check.py` is its check. Key repeat is the client's job; the
    seat tells clients the delay and rate (600 ms, 25 a second). Ctrl+Alt+F1 to F12 switch virtual
    terminals through logind. While a piece of the shell says `keys = system`, the system keys
    (volume, the screen's and the keyboard's light, the media keys) go to that piece's feed, not to
    a client, and the compositor repeats a held level itself at the same delay and rate (T555).
    While a piece has the launcher, Command-Space shows its panel and reaches no client (T972).
  - **Apps of other makers get Command** (T1796, D257; `src/translate.rs`;
    `test/steps/command_for_others.py`). With Command chosen, a Flatpak app whose installed metadata
    does not say `[X-Rouge] follows-shortcut-key=true` is told Control where Command is held, for
    letters, digits, a few signs, Return, clicks and scrolls; a terminal for C and V only, with Shift.
    Every other client, and one whose metadata is not read, gets the keys as typed. Only the modifiers
    told change. See `kit/docs/proposals/command-key.md`.
  - **The menu bar over an app in full screen** (T1639, D488; `src/full_screen_bar.rs`; `full_screen_bar`,
    `game_mode`). It comes 0.15 s after the pointer is at the screen's top, or at the menu's key, as far as
    it is down crops the app, and goes 0.3 s after the pointer has left it, at a press in the app, or, after
    the key, as its menu closes. The corners are over a full screen window too, but not while a game has game
    mode. The bar's button there leaves full screen by `take_out`, with no window moved under the pointer
    (`{"full_screen":"leave"}` on its feed). The control socket's `full_screen_bar` says how far down it is. The rules, on one page:
    [menu-bar-over-full-screen](../../kit/docs/proposals/menu-bar-over-full-screen.md).
  - **With Control chosen, Alt-F4 closes the window with the keyboard** (`src/shortcut_key.rs`), as
    its red button does; with Command chosen the key is the app's. An account with no
    `keyboard.json` is given one at its first session on a screen: Command where a keyboard of a
    Mac's maker is there, Control else.
  - **Command-Tab goes between apps** (T2208, D264; `src/switcher.rs`; `switcher`), the one used last
    first. A tap goes back to the app before. While Command is held each Tab steps on (held down it
    repeats, and stops at the ends), Shift-Tab and Left step back, Escape or period (with a Russian
    layout and its like also the key in the period's place) leave things as they were, and the release
    switches. The app comes with its windows, on their desktop.
    Command with the key above Tab goes at once to the next window of the app in front, with Shift
    the other way. A person who chose Control for shortcuts has Alt in place of Command, and
    Windows-Tab goes between apps too.
    - No client gets any of these keys, also not one that fills the screen or has stopped answering.
      While an app is being chosen nobody has the keyboard. A client that had it has seen Command go
      down and then been told that the keyboard left.
    - Not while the screen is locked, at the sign-in screen, or while a question of the system has
      the keyboard. A press of a button, a swipe, the lock, a dark screen or another session ends a
      choice with nothing switched.
    - Nothing of it is written to the log. While the key is held, the desktop's program draws the row
      of apps (`src/switcher_row.rs`; kit/docs/shell-surfaces.md, "The row of apps"). It is told the
      apps in order and the place in its feed, and the row is on the screen only with a picture of the
      newest state, 150 ms after the first key at the soonest. A tap shows nothing, and a program that
      is slow or gone leaves the key as it is.
  - **The keyboard's layout** (T1774, `src/layout.rs`) is the person's own, else the computer's. The
    person's is `/run/rouge/keyboard/<uid>.json`, `{"layout":"ch","variant":"fr"}` (D421; the base
    system writes it, 4 KiB at most), read at the start and at each change. The computer's is
    `X11Layout` and `X11Variant` of the system's `org.freedesktop.locale1`, the first of each, compiled from `/usr/share/X11/xkb`
    alone, and followed as it changes. Model and options stay. Until the service has answered, the
    keymap of `XKB_DEFAULT_*` holds; when what it says cannot be used, the last one does, with one
    line in the log for each kind of trouble. A computer's keyboard that is taken back (an empty
    layout) is none here too. A keymap that the seat does not take is tried again at the next
    reading of a source. A layout without Latin letters (Russian, Greek, Hebrew) comes second in its
    keymap, after the American one, and is the group that is typed with: other makers' programs find the
    letters of Control-C and its like in the first (T2376). A key that it leaves empty types what the
    American one has there. A program is told of no other layout of the person's. The person's folder is the only one watched once it is there, and one that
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
  - **While another session is in front** (T2314, `src/unseen.rs`) nobody sees anything of this one, and it
    costs next to nothing:
    - No frame is begun. The return draws a whole one.
    - Whoever asked for a frame hears once a second that it may draw, all in one wake-up: the apps' windows on
      every desktop, the shell's pieces, the program that draws the locked screen. So a program that does
      everything in one thread goes on. Where nobody asks, nothing wakes the compositor.
    - Every app is told that nobody sees its windows (`suspended` of xdg-shell), and that somebody does again
      before the first frame is back. A window that opens meanwhile is told once its first picture is there.
    - The login service is told that nobody is there ("The machine sleeps by itself", below).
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
    - GPUI maps no file that tells it. A client that nothing else classes has its program read for two
      of GPUI's paths (`src/gpui.rs`); it is divided by 3 and glided from its next stroke on.
  - One glide in every app (T755, D222; `src/glide.rs`): our own apps glide by themselves after a
    flick, from the scroll and its stop. For an app of a toolkit in the table above, the compositor
    glides: after the lift it goes on sending the finger's scroll along the same curve as our apps'
    ([kit/docs/scrolling.md](../../kit/docs/scrolling.md), "As a native Mac list"), one step a
    refresh, and holds the stop back until the glide is over. Our own apps and an app of an unknown toolkit get the
    stop at the lift, as before, and glide by their own rules or not at all.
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
  - Two fingers from a touchpad's right edge (T2550; `src/edge_swipe.rs`, where the rule is): going
    in, they open the column beside the desktop (Notification Center). With it in, two going to the
    right close it, wherever the pointer is and wherever on the touchpad they began (T2761). Such a
    scroll reaches no app. Every other two-finger movement is a scroll as ever. No setting yet.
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
- **A window can hold the pointer** (T1672, D487; `src/pointer_hold.rs`; `pointer_hold`): a lock or a
  confinement, and the mouse's own movement, for the window in front once the person has pressed in it. Every
  key that leads out gives the pointer back ([docs/pointer-lock.md](docs/pointer-lock.md)).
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
  - **One kind of panel starts at an exact size** (D285; `sizes.rs`, `default_size`): the MacBook
    Air M1's own panel, 13.3 inches and 2560x1600 (built in, 226 to 229 pixels an inch),
    is 1440x900, drawn the shrink way, in every account and at the sign-in window. It is told by
    those figures alone, so another laptop with a panel of the same pixels and size gets it too. A
    size kept for the account, `--scale` and `--scale-way exact` go before it; `set_scale` with
    `"scale":"default"` goes back to it, and nothing is then kept. Where the shrink picture cannot be
    made, the screen is at the scale above.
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
      the window's frame (its bar and what is on it, the line, its shadow, its corners, the cuts of its
      surfaces, its dark layer) and its popups are placed by one rule from that same pixel, each
      edge from its distance in points to the origin rounded half up (`frames::snap`), so the bar
      meets the content and its pieces meet each other, a popup meets the window where it does in
      points, and the window is the same picture wherever it sits (T352). A subsurface is placed by
      Smithay's own rule (its offset and its size rounded apart), which can leave its far edge a
      pixel off a part of the frame at a fractional scale. Two windows side by side meet with no
      pixel shared and none between them, and the point that a drag leaves between two (`gap`, "A
      dragged window resists where it lines up") is the same number of pixels everywhere: a
      window's place is in whole points, and beside it the compositor keeps the pixels it is drawn
      from there, none but where it meets another (`src/meet.rs`, T361; the proposal's 6.4, with a
      worked example and what this leaves).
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
    - **An exact size** (T2901). `set_scale` with `"logical":[1440,900]` makes the screen that many
      points, exactly: the shrink way only. 1440x900 on a 2560x1600 panel is 16/9, which no scale in
      120ths is (213/120 is 1443x902). The picture is the size at the next whole number
      (2880x1800), all of it shrunk once to the panel. Only a size of the screen's own shape (both
      ratios the same) and no larger than the screen is taken. In the exact way, after a failed
      shrink picture, or on a mode of another shape, the screen is at the nearest 120th and
      `way_note` says so; back in the shrink way it is the size again. A scale asked forgets it.
      The cursor's surface is told the nearest 120th. The locked screen's are told 2, as windows are
      (T3204; `Comp::lock_scale`): their pictures are drawn over the cover, by themselves, and shrunk
      once to the panel as the composed picture is. The lock's cover and what it hides are the same
      at every size. The size is kept in
      `~/config/desktop/screen-size.json` while the screen is at it, and applied at the next start
      unless `--scale` is given (`screen_size.rs`).
  - **The sizes a screen is offered** (D285, T3204; `src/sizes.rs`): resolutions that real screens
    have, of the screen's own shape, no larger than its pixels, with 100 to 180 points an inch on a
    laptop's own panel and 75 to 150 on another screen; six at the most, from larger text to more
    space, the default marked. A 13 inch 2560x1600 laptop panel has 1280x800, 1440x900, 1680x1050 and
    1920x1200. A screen of another shape (a panel with a notch) or of unknown physical size has none,
    and its scale's steps alone. The control socket's `scale` lists them as `sizes`.
  - **Nudging** (D208, the proposal's (e1)): a step is moved to the nearest scale, in 120ths and
    within 8% of it, at which the screen is a whole number of points each way (on 2560x1600: 1.5
    becomes 1.6, 1600x1000 points; 1.25 stays, 2048x1280). The control socket's `scale` lists the
    25% steps from 1 to 3 nudged for the screen (`steps`); `set_scale` nudges when asked
    (`"nudge": true`). The default is picked among whole steps for now (an interim choice, kit
    coordinator, 2026-12-21): the nudged quarter steps of D208 become its candidates once the owner
    has compared the exact way and the shrink way on a real panel. So a 14-inch 2560x1600 panel
    starts at 2 (a 13.3 inch one at the exact size above).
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
  (`DrmDevice::new(fd, false)`). The connector keeps the CRTC already driving it. No commit is black
  (T1631, `src/early.rs`):
  - **The first commit of a start in front** is made while the rest of the start still goes on, since
    the card tests its buffers with it. In a session that is nobody's (the sign-in screen, the setup of
    a new computer) it holds the start-up picture: the pixels of the file that the boot stub drew,
    `/usr/share/rouge/splash.bmp`, in the middle, never scaled, on black. In a person's session, which
    starts in front only after a crash, it has the cover's plain color.
  - **The picture goes** with the first finished frame. At the sign-in screen that is the next pass. Where a
    program draws that screen it is the program's first picture, or a second without one. In the setup
    it is the first picture of the setup's program. Until then no `STATUS=shown` is said.
  - **A setup whose program draws nothing for 60 s ends** with exit 1 and the line `no frame in 60 s`;
    its unit starts it again. At the sign-in screen `READY=1` waits for the first finished frame
    ("The session's side"), so that the unit's own limit ends one that hangs.
  - **The file** is read by a thread that nothing waits for: 4 MB at most, no compression, 8 bits with a
    palette, 24 or 32, no larger than the screen. Without one that can be shown, the first commit has the
    cover's color.
  - **The mode.** The kernel sets one only where the screen is dark or lit in another. The log says which
    it is, by a test commit that changes nothing.
  - A card that refuses that commit is asked once more with an empty one, which is black: a start is not lost for a picture.
  - Not done: a fade from the picture; the picture on a second screen.
  - `test/early-check.py` checks it on virtual cards, where every buffer that the card shows is read and the
    kernel counts the commits beside it; a step of the workflow's `starts` job.
- **Protocols**: compositor, subcompositor, shm, xdg-shell (toplevels, and popups with grabs),
  seat (keyboard, pointer), data device, viewporter, fractional scale,
  presentation time, cursor-shape and xdg-decoration, plus xdg-output; layer-shell for the
  shell's processes only (below, and "Security notes").
  - There is no primary selection (the owner, T609): text that is only selected is given to no
    app, so a middle click does not paste it. Nor is there a data-control protocol, which would
    give a client what is copied without its window having the keyboard. What is copied is given
    right after a press ("Security notes", T781).
  - **Dragging into a sandboxed app** (T3147; `src/held.rs`). Over a window of another app's drag,
    the drag is a copy, and what the window reads is answered at the drop, or closed with nothing
    when the drag leaves or is cancelled; `held::HOLDS` (64) reads are held at once. A drag
    that may only move is not offered to such a window. Of another app's copy it is not
    told the types that hand over files (`held::FILE_TYPES`), so it pastes no files from it; text is
    pasted as ever. Programs outside a sandbox, and an app's own drags and copies, are as before.
    No sandboxed app of ours pastes another app's files today: Files runs outside a sandbox, and the
    framework reads no files in one (`kit/crates/backend-rune/src/clipboard.rs`).
  - xdg-decoration answers server-side unless a client asks for client side: it gets our frame
    (below, "Server frames"), also when it names no mode (T1680). A client that asks client side,
    or never binds it, draws its own. Smithay at our pin sends the decoration's configure only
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
- **The wallpaper** (T810, T1528; `src/wallpaper.rs`): the compositor draws it itself, under
  everything, from the first frame. No program runs to show it (the one that did took about 183 MB).
  - **What it shows** is the picture that the person has chosen (below). Without one it is the
    desktop's gradient: `#3d4a5c` at the top left, `#5b4a6b` on the line through the two other
    corners and `#8a6a52` at the bottom right, mixed in sRGB. These are the colors and the rule of
    the program it replaces (`desktop/apps/shell-background`), which the check compares.
  - **How it is drawn**: one opaque picture at exactly the pixels the scene is composed in, so it
    is copied and never scaled. The gradient is made at the first frame, and again only when that
    size changes: another mode, or the shrink way turned on or off or at another whole scale. An
    exact change of scale keeps it, and a chosen picture too.
  - **Memory**: one copy for each size of screen, the renderer's (the card's on OpenGL ES, pixman's
    own there): 4 bytes a pixel, 16 MB at 2560x1600 and 33 MB at 3840x2160. The shrink way composes
    at the next whole scale, so its copy is larger: 29 MB at 2560x1600 and 1.5. Each screen has a
    gradient of its own. Screens of one size share a chosen picture: 33 MB for two 4K screens,
    and 50 MB for one of 4K and one of 2560x1600.
  - **In the scene** it is the lowest thing: a window's material blurs it like anything else
    behind it, the rounded corners are over it, and a full-screen window hides it. A piece on the
    background layer that covers the display hides it too, so an older image's background program
    still works over it, and shows the same picture.
  - **Another choice fades in** (T2930), over 0.2 s on the movement of a change in place
    (`motion-state`: over within 0.28 s), as the lock picture's blur does on Settings' Wallpaper page.
    - It starts once every screen's picture of the new choice is on the card. Until then the one
      before stays, untouched. All screens go together.
    - The new one is drawn over the old one, which stays whole under it, so no frame holds neither.
      The fills and blurs of materials, and the tint, follow each step.
    - A choice made while one fades in waits for it to end, the last one alone, and then fades in.
      So nothing jumps, and no mixed picture is ever made to start from.
    - The old picture is let go as the fade ends: at 4K, 33 MB for its 0.28 s, and 33 MB more
      while a choice waits. Then nothing wakes for it.
    - At once, with no fade: the session's first choice, with reduced motion, a change made while
      the screen is locked or every screen dark, and where a window is over every whole screen.
  - **Its color** is the mean of the whole picture, averaged in light (`#5f5064` for the
    gradient). The compositor keeps it for the tint of windows (T816); no client is told it. The
    control socket's `wallpaper` says it, where that socket is on.
  - `--wallpaper none` shows the plain color instead (`BG`): it is for checks that read a color
    behind windows.
- **A chosen picture** (T1528; `src/chosen.rs`):
  - **The choice** is `~/config/desktop/wallpaper.json`, `{"picture":"NAME"}`: NAME is the desktop's
    own copy of the picture, in `~/config/desktop/wallpapers/`. The system helper makes both
    ([its README](../system/README.md#wallpaper)). We follow the file as we follow the other
    choices, and write neither. A name is 16 of the characters `0-9a-f`, so no other file can be
    meant. A file that cannot be taken changes nothing; one with no picture is the gradient.
  - **It is never decoded here.** The base's [picture helper](../../os/docs/picture-helper.md) does
    it in its sandbox, for each size of screen once: at exactly the screen's pixels, filled without
    stretching, the middle kept. Its answer comes through a pipe into our own memory, where nobody
    can change it once it was looked at. It is shown only when it is the size asked for, whole, with
    not a byte more, from a helper that ended without failure within 15 s.
  - **Where a picture is clear**, the gradient is behind it.
  - **No frame waits for it.** A thread starts the helper, reads and mixes. The renderer is given
    the pixels between frames, 2 MB at a time, and shows the picture only once it has all.
  - **Until it comes**, what was there stays: at the session's start the gradient, after another
    choice the picture before it, on a screen of a new size the middle of the picture there is. The
    opening of a session never waits for it. The picture is asked for as the compositor starts,
    behind the lock's cover, so that it is there when the desktop is seen; where it is not, the log
    says by how much it was late.
  - **While it changes** there is, for a moment, one picture more in our memory and one more with
    the renderer: at 4K 33 MB each. Ours goes back to the system as soon as the renderer has it. The
    software renderer keeps the memory of one picture for the next change. The helper's own memory
    is its own, 1 GiB at most. A picture goes with the last screen of its size; while a screen has none
    of its own, the largest stays for it.
  - **What it takes** at 3840x2160 on a hosted machine (4 arm64 processors; the helper without its
    outer sandbox, about 5 ms more): 0.17 s for a JPEG of 12 megapixels, 0.30 s for one of 48, 0.41 s
    for a PNG and 0.46 s for an AVIF of 24, and 0.02 to 0.03 s of ours to mix it and find its color.
    The desktop's bar comes about 1.4 s after the compositor's start, and the opening after that.
  - **What cannot be shown** (the copy gone, a picture refused, a helper that hangs) changes
    nothing: what was there stays, with one line in the log. At the session's start that is the
    gradient. It is not tried again until something is chosen or the session starts. For one size of
    several it is the largest picture there is, its middle.
  - **Its mean** is the windows' tint, that of the main screen's picture, and a material's blur is
    of the picture.
  - **The locked screen** shows nothing of it, nor its tint: its cover is over all, and what the
    program of the locked screen draws has no fill of ours. **The sign-in screen** reads no choice and
    shows the gradient.
  - **Known limits**: a program of the same person can put a link or a mount in the place of the copies'
    folder. It reaches nothing by it that it could not reach itself, and a folder that is linked
    elsewhere on purpose works. On a mount that never answers the wallpaper's thread waits for good, and
    no other picture is shown in that session; the desktop does not wait. And a copy is tried at 4K
    before it is the choice (the system helper), so on a larger screen it can still fail.
- **The desktop's rounded corners** (task T431; `src/corners.rs`; the canvas's look in
  `kit/docs/screen-corners.md`). On by default, all four, at the windows' radius of 18 points
  (`FRAME_RADIUS`; the owner, 2026-12-28). With the radius at 0 nothing of it is in the scene, and
  the picture is the one without it, byte for byte. When on:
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
    radius in points (0 to 64; 0 is off; `"default"` is the windows' radius) and `"all"` four
    corners or the `"top"` two. There is no session configuration for it yet: its home is the desktop's settings when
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
    The same line says `"wakes":2`, how often the computer woke since the compositor started (T1866).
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
- **The dock's key** (T2613; `src/dock_keys.rs`, whose top has the rules; step `dock_key`): Control-F3 (or the
  key that F3 is without Fn) gives the dock the keyboard and then the key; no window is sent it. The dock keeps the
  keyboard through its own menus and cards and gives it back at the key again, at Escape, at a press elsewhere and
  at `{"dock":"leave"}` on its feed. Its feed's state line says `dockKeys`; the launcher asks for it with
  `{"toDock":true}`, on a press of its own. Not while the screen is locked, while another grab is open or a surface
  holds the keyboard for itself, while a button is held, or over a full screen window.
- **The screen reader's keys** (T2603, T2710; `src/reader.rs`, whose top has the rules): in a person's
  session, the first setup of a computer and on the installer's stick the compositor serves `org.freedesktop.a11y.KeyboardMonitor` under the name
  `org.freedesktop.a11y.Manager` (the one bus name it owns), for the unit `rouge-screen-reader.service` alone:
  its main process. On the stick, whose session no user manager serves, that is the system manager's unit of
  the name: asked at the system bus, its files under /usr, and in `/rouge.slice/rouge-reader.slice/`. Not there:
  `PointerLocator`, and key repeat for a grabbed key.
- **Turning the screen reader on and off** (T2603, D478; `src/reader_switch.rs`, whose top has the
  rules and what the unit has to hold; step `reader_switch`): **Command-F5** or **Command-Option-S**,
  in every session. The compositor keeps both keys from every app and from the reader, and in a
  person's session starts and stops the unit at the person's service manager. Off forgets the reader's keys at once.
  It is stopped while the screen is locked, and the keys there change the wish for after it. The
  choice is kept in `~/config/desktop/screen-reader.json` (`{"isOn": true}`). The piece with
  `keys = system` is told `"reader"` in its state line and can say `{"reader":"on"}` or `"off"`.
  A reader that does not stay up is started 5 times in 60 s at most, then it is off until asked
  again. **At the sign-in screen** the keys change the wish alone: off at the start unless the
  computer's kept word says on, in memory only, no reader; while it is on the lock's line says so (`"reader": 3`,
  the number of times it has come on). **In the first setup of a computer
  and on the installer's stick** (T2710) the reader itself runs, off at the start and kept in memory: in
  the setup the unit at that session's own user manager (one left from before is stopped first; before each
  start the same thread orders `rouge-voice.target` on the same connection, without waiting for its job, since
  a voice's socket asked for before the target is skipped; a refused target is ordered again and the reader
  restarted after it), on the stick
  by a connection to the socket that `ROUGE_READER_SOCKET` names, which starts it. The compositor closing
  the connection ends it; the connection closing by itself means it ended, and it is connected again under
  the same rule of five, a second apart: the base's socket holds one connection, and closes a new one at once
  while the one before is ending. A reader that is not there 30 s after it was asked for gets one spoken sentence.
- **What the compositor has said aloud** (T2603; `src/voice.rs`, whose top has the rules; step `voice`):
  at the locked screen, the sign-in screen and in setup, with the reader on, it speaks to the voice's
  socket itself (`$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`). "Screen reader on" and "off", and in the
  setups "Starting the screen reader" in the place of "on" (the reader says that itself, up to 20 s later) and
  that it did not start, in the session's language (`src/reader_words.rs`); the screens' sentences are below.
  In the setups it says nothing else: the reader speaks for itself, and the volume's figure has speech's lowest
  priority there once the reader is up, so that it is dropped rather than cut the reader off. A voice that is missing or wrong costs silence alone. Where nobody is signed
  in, `rouge-voice.target` runs while the reader is on and ten seconds after (in the setup of a computer it stays
  once started, as the reader's own thread orders it too), and is ordered again where the
  voice is gone. On the installer's stick
  nothing is ordered: connecting starts the voice, at the socket that `ROUGE_VOICE_SOCKET` names, read in
  the setup's session alone. Where nobody is signed in and the reader is on, the volume keys set the output with
  `wpctl` in steps of 5 percent, never below 30, the mute key only unmutes, and each press says the figure
  (`src/volume.rs`, whose top has the rules). A percent is a slider's position, on the curve the bar and
  Settings have (`desktop/system/README.md`, "What a position means"; T2922).
- **What the lock and the sign-in screen say** (T2709; `src/spoken.rs`, whose top has the rules; step
  `screen_speaks`): the drawing program sends the sentences that it draws (`say` on its line), and the compositor
  has those that wait said as one, only at those screens and with the reader on, and nothing on a screen that is
  dark. Typing is heard as marks: at sign-in one for
  each character and another for one taken back; at a person's lock one as the field fills and one as it empties.
  Under a program that does not draw, the name on the cover is said, after "Screen reader on" where nothing of
  the screen has been said since the reader came on.
- **Sign-in remembers the reader** (`src/reader_kept.rs`, whose top has the rules): the sign-in screen reads
  `/run/rouge-computer/screen-reader` (on only where it holds `on` and a line end), and each press of the two keys
  is said to the account service (T2712) with a rising number, never on the connection that checks passwords: in
  a person's session to `/run/rouge/accounts-reader`, on a connection that is kept. The base has to have it.
- **The lock** (T1360; `src/lock.rs`, `docs/proposals/lock-and-sign-in.md`). Whether the screen is locked is a
  state of the compositor and of nobody else: open, locking (1.2 s), locked, opening (1 s).
  - **It holds from the order on**, not from the end of the move. No client gets a key, the pointer or a
    gesture, but the program that draws the locked screen (below), which gets the pointer. Each one's keyboard and
    pointer are taken, its menu is closed, its drag is cancelled, the move or resize of a window ends, and no
    activation token from before opens anything.
  - **A key or a button that is down** as it locks, or is pressed under the lock, is nobody's from then on, also
    when it is let go after it. Of a modifier the window is told that it is up.
  - **The keyboard comes back** as the lock opens, to the window that had it, or to the layer surface that asks
    for it. What opened meanwhile is under the windows that were there, without it.
  - **What still works**: the keys of the system (volume, brightness) and Ctrl+Alt+F1 to F12.
  - **The cover** is a plain color, a padlock and the password's field, drawn by the compositor. It comes and goes on the
    compositor's own clock, whatever the clients do. While locked the desktop is not drawn at all, so nothing
    of it can be seen through anything, and no frame is drawn while nothing changes.
  - **The moves** (T2220; `src/lock_move.rs`; the look is kit/design/lock-screen.md, section 4). As the lock comes the
    desktop goes to 0.94 of its size about the middle of the screen, blurs up to 8 points and goes dark. As it opens the
    desktop comes back the same way, and does not go dark.
    - It is the desktop itself: each frame draws its windows as they are then into one picture, which is what is sized
      and blurred. That picture is let go as the move ends, also where no frame follows.
    - How far it is, is by the clock alone. An order while it opens, and the right password while it locks, turn it
      round where it is, at the speed that it has. A sleep, dark screens and another session in front end it: the
      cover is whole at once.
    - With reduced motion it is a fade of 0.18 s. Without a graphics card, or where there is no memory for the picture,
      it fades in the time of the move.
    - As much of the desktop is seen with the lock program's picture over it as with the cover alone, so a program that
      ends in the middle uncovers nothing. For that the cover is weaker under the picture than alone: both together
      would make the desktop darker than the look has it.
    - It is weaker only under a surface that says that nothing is seen through it: its opaque region is the whole
      screen, or its picture has no alpha channel (`lock_program::is_opaque`). Under any other it is as strong as alone.
    - So the program never opens the lock, and shows nothing of the desktop once a move is over. During one no more is
      seen than the look has. That holds for a picture that is as opaque as it says: with one that is not, more of the
      desktop is seen until the move ends, 1.2 s at the most, and it was in plain sight as the move began.
    - The program is told the stage and whether there is a move, and moves what is in its picture by itself.
    - Where the screen locks with no move, no picture that the program drew for one is seen: the cover is, until the
      program has drawn itself in its place (`lock_program_in_place`). A sleep and the dark wait 0.3 s for that at the
      most, once for both, and then for no other frame: the cover that is on the screen stays.
    - **As somebody signs in** (T2765) the desktop arrives the same way. Where a session is behind and will open as
      it comes to the front (the account service's `open`, or a permission to open that is still good), the lock's
      program is told `arriving` and draws the sign-in screen's last picture: the gold, the time, the person, an empty
      field and "Signing in…", with no dot of the password. `will_open` waits for that picture 0.3 s at most. At the
      front the opening starts from it. With no picture the session opens at once, as before. Until the move is over no
      key is an app's; the key that locks and a sleep turn it round or end it, as in any opening. It starts from nowhere
      else: a front with no `open` and no permission stays locked.
    - What takes a picture of the screen may have the whole cover, from the order on until the screen is open again
      (`Lock::cover_captured`). Nothing but the test tool can take one today.
    - What a frame of it costs: `test/blur-trial.py --headless --move`.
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
    be checked. Else nothing could open the screen again: it stays open, and the log says why. The key then leads to the
    desktop, out of any full screen, as the modifier press does (`Comp::take_out`): an app can draw a locked screen over
    the whole screen, and after the key none stands. Under the lock it does nothing: it ends no check. A sleep and another session in front ask nobody.
  - **Before a sleep** (T2204; `src/login.rs`, `Comp::sleep_coming`) it is locked at once, with no move. The
    compositor holds a "delay" line on sleep at the login service all the time, and lets it go once every lit screen
    has shown the cover alone (at once with no screen lit, or with another session in front), after 2 s at the most.
    The screens are put out before the line is let go ("A sleep and a wake", below), shown or not. Nothing is drawn
    then, until the login service says that the machine is awake or, once it has slept, a device is used; who asked
    for a frame hears once a second that it may draw. A right password after a sleep opens once the next line is held, after 1 s at the most;
    an order to lock that comes meanwhile takes it back.
    A refused line is asked for again every 5 s.
    A session that started open (`--start open`) is locked by a sleep where the password can be checked then, and
    else stays open, with a line in the log.
  - **The menu's order needs a press on that piece**: the person's last one has to have gone there, and it gives one
    order. So a piece that orders again and again does not lock the screen each time it has opened. A press that no
    device made (a screen reader's action) does not count yet: such a person has the key.
  - **Not yet**: waits after wrong passwords (step 4 of the page), a lock program in the image (step 5: `desktop/apps/lock`)
    and the sign-in's move (step 9). Nothing writes the permission yet either (T1306). So until then the
    test session starts with `--start open`: an order or a sleep locks it, and the control socket opens it too.
  - **The program that draws the locked screen** (T2218; `src/lock_program.rs`, whose top has its line and its rules;
    `docs/proposals/lock-line.md`) is the piece whose file says `lock = yes`, one alone. Its surfaces are over the
    cover, and the lock needs nothing of it: where it is missing, dead, late (1 s) or put aside (Escape three times), the
    cover is seen from the next frame on, and the password is typed on.
    - It is told the lock's state and how many characters are typed, 13 at most, and never which. It has no keyboard and
      no word that opens the screen. Return and a menu's keys it gets only after a press on it, once for each, and
      while it is what is seen. A Return ends its menu, so at worst one is lost to it: the next is the password's.
    - **Tab goes from the password's field to its bar** (T2219), and the first character typed is back at the field,
      with the Return after it (step file `lock_bar`).
    - **Sleep, Restart, Shut Down and a network that the computer has saved are all it can start** (T2219;
      `src/leave.rs` has the list), each with a press on it, and before a restart or a shutdown the person is asked.
      Yes needs a press that began when the question was on the screen. The desktop's program does it, and may close the
      windows behind the lock for that alone. Each order has a number, `{"leave":"restart","n":4}`, which is in all that
      is said back of it, `{"end":"begins","n":4}` and `{"leaves":"work","n":4}`: a word of an earlier one means nothing
      (step file `lock_leave`).
      - A network is named by its id, whose form alone is looked at (`{"join":"<id>","n":5}`, `{"joins":"done","n":5}`),
        and 5 s lie between two (step file `lock_join`).
      - The keyboard layout is changed from there too (`{"layout":1}`, by its place), and by Control-Space, for a person
        who has several (T2485; step file `lock_layouts`). It is no order to the desktop's program: `src/typing.rs`.
      - Each order says by when it has to have begun, `"by":81234567`, 5 s from the press, in milliseconds of the
        monotonic clock (Node's `process.hrtime`). The desktop's program begins none that it reads later.
      - **What the list does not hold:** the lock's program runs as the person, and the services answer it without the
        compositor, as they do every program of the person's outside a sandbox. So the list keeps our own program to
        what it is for. It is no wall against one that was taken over.
    - What it may not say ends it, as a window of its does, and 5 s without an answer. It is started again as any piece.
    - Before a sleep, and before the screens go dark, its picture without the time has to be on the screen, or the
      cover, which it is after 0.3 s. Then what it drew before is not shown again afterwards: it has an old time on it.
    - It is offered fewer globals than any other piece (`OF_LOCK` in `src/globals.rs`).
    - **The system keys go on** (T2219): the desktop's program acts on them, locked or not. While it is locked that
      program is asked how a level stands after its key (`"levels"` on its feed), and the one that draws the locked
      screen is told, for its pill: within 1 s of such a key, and only while it is seen (step file `lock_levels`).
  - **Several people signed in at once** (T1939, D252): designed, nothing of it built.
    [docs/proposals/several-people.md](docs/proposals/several-people.md) has the change from one to another, what a
    desktop behind may do and costs, and the pieces in order;
    [between-people-line.md](docs/proposals/between-people-line.md) what the compositor and the account service say.
- **Personal setup before the desktop** (T2946; `src/personal_setup.rs`; `docs/proposals/personal-setup.md`). A new
  person's theme, wallpaper and accent are asked by the piece whose file says `personal_setup = yes`, one alone.
  - **Due** is the field `personal_setup: "due"` of the person's own row in `/run/rouge/accounts-list/<uid>.json`, read once
    at the start of a person's session, before anything is shown. Where it is not there, or the file cannot be read, the
    piece is not started. While setup shows the file is followed, and only the field's removal ends it.
  - **While it shows** each screen has the piece's surfaces over black, and no window, piece or wallpaper (but the shell's dot
    for a microphone in use, below). The desktop's
    keys, dock, launcher and gestures do nothing: what is typed is the program's. Volume, brightness and media keys, the
    screen reader's keys, the typing methods' word list, the question for an administrator, the lock and sleep are as ever.
  - **It ends** as the field goes: the desktop is drawn under the piece's surfaces and has the input at once, and the piece
    is ended after 2 s. A key or a button that was held then is nobody else's as it goes up.
  - **The program fails**: it ends three times within 60 s, asks not to be started again, or has drawn nothing 5 s after
    a start. The person then gets the desktop, and it stays due. After two compositors that died while it showed, the
    next does not show it (`$XDG_RUNTIME_DIR/rouge-compositor-personal-setup`).
  - **Command-Escape** (`src/way_back.rs`; D575) puts it away until the next sign-in. The compositor takes it itself.
    T107 takes the key over.
  - **Its line** (`ROUGE_SHELL_SETUP`; T2964), which it only reads: the screens, the main one first, and how a
    level stands after a key for it, by the lock's gate (`src/own_line.rs`). While it covers the desktop, the
    desktop's program is asked for the levels, as while locked.
  - Step file `personal_setup`. The control socket's `personal_setup` says where it stands.

- **The password** (T1516; `src/password.rs`, `src/check.rs`, `src/accounts_line.rs`; the page's sections 5 and 6).
  What is typed under the lock opens it, once the account service has said that it is right.
  - **Typing**: a dot for each character, 13 at most. Backspace takes the last one, Escape all, Return asks. Dead keys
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
    to 5 s, and at once at a Return.
  - **The signs** in the field: a clock while it is checked, and where the service asks for a later try; a cross
    for a wrong one; an exclamation mark where it cannot be checked now, and after a check whose connection was lost,
    until the next key. While it is checked only Escape is taken.
  - **An answer counts for the check that runs, and for no other.** Escape, a sleep, another session in front, and
    45 s without an answer end a check: its connection is closed and the next one is opened, so what the service still
    says of it goes nowhere.
- **The sign-in screen** (T2326; `src/greet.rs`; the page's sections 3, 4 and 9). In a session of class `greeter`
  (`XDG_SESSION_CLASS`, read once at the start) the lock asks the account service for the list of people and for a
  sign-in, on `/run/rouge/greet`, and never for a check. Nothing there opens the screen: the service starts the
  person's session behind it, brings that forward, and ends this one.
  - **The setup of a new computer** (`os/services/setup`) runs in a session of this class too, which is nobody's. It
    is told from this screen by `--start open`, as the sign-in screen never opens: it has the program that `--shell`
    names and a socket, asks nobody who can sign in, and is not locked, as nothing could open it (T2432).
    On the stick that installs nobody answers `systemctl --user`: such a start says so in its log and goes on, where a
    person's desktop ends (T2512).
  - **Who is chosen** is known to the compositor alone: whoever signed in last, or else the first of the list. Left and
    Right choose the one before or after, while nothing is typed, and Escape the one it began with. Where the chosen
    person leaves the list, what was typed goes, and the next one is chosen, or else the one before (T2472).
  - **There is a field** only where somebody can sign in: somebody is chosen, and at least one person is not just being
    signed out. Else the padlock stands alone and what is typed is not kept. A service that goes later leaves the
    field, with its sign.
  - **A sign-in that is given up** (Escape, a sleep, the limit) ends its connection, and the service takes back what it
    did, if it has not begun to bring the session forward. Another session in front does not end it.
  - **Its limits**: 45 s to the service's first step, then one for each step, which comes once: 130 s for the check and
    the folder, 100 s for the desktop's start, 63 s for its first frame. They are a little over the service's own limits
    together, so only a service that stands still comes to the end of one.
  - **The name** of the chosen person is over the field, in small letters of our own (`src/letters.rs`): a sign-in name
    has 38 characters to choose from. `<` and `>` beside it say that Left and Right choose somebody. No name goes into
    the log or on the control socket.
  - **The lock's program** is told the people, who is chosen, the step of a sign-in and why the last one came to nothing,
    and may choose somebody after a press on it (`docs/proposals/lock-line.md`). Where a character is typed before it has drawn who
    is chosen now, the cover has the screen until it has.
  - **Its user** (`rouge-greeter`) runs our own programs alone. The compositor's memory is shut to that user's other
    programs too (`shut_memory`), and the account service answers that user's compositor and nobody else.
  - **Nobody else is served**: of the shell's pieces only the one that draws the locked screen is started, and there is no
    Wayland socket, no name for one in the service manager's environment, and no socket for the session's end.
  - Keys are the computer's own layout, for everyone.
  - **Restart and Shut Down** (T2455; `src/leave_service.rs`) are the lock's, with its question, and there is no Sleep.
    The compositor asks the leave service (`os/services/leave`) on `/run/rouge-leave/socket`, as there is no desktop:
    `Prepare`, and at `ready` the call, on the same connection. That service does not see somebody whose sign-in is
    under way. So nothing is started while a password is out, and what is only prepared ends as one goes out.
    - Once the call is out no key and no press counts, until the service says that it does not happen, or 35 s are
      over, a sleep among them. `notYet` and a lost connection say nothing either way then, and the call is not made
      again.
    - Before that, a service that is not there, or that says something more with `ready`, ends it.
    - Where anybody is signed in nothing happens, and the program is told who, by the names on the screen (step file
      `sign_in_power`).
- **From one person's screen to another's** (T2315; `src/between.rs`;
  [between-people-line.md](docs/proposals/between-people-line.md)). The account service alone changes who is in front.
  What it says to a compositor comes on the connection of the check, at any moment, each with a number; the sign-in
  screen has a connection for it beside its list's. It is said only where both know it: a service of before hears nothing
  new, and the lock is as it was.
  - **`get_ready`**: the program that draws the locked screen draws it anew, still behind the other session, and then
    `drawn` is said. After 1.5 s it is said all the same, and the cover comes to the front. 15 s after it, with nobody
    brought forward, the program rests again.
  - **`open`**, after a sign-in: the session opens as it comes to the front, once. `lock`, a sleep and the end of the
    connection take that back.
  - **`lock`**: it locks, and `locked` is said once nothing of the desktop is on a lit screen. A check that runs ends.
  - In front it says that it sets up the screens, and that its first frame is there. The service goes back to the other
    session where neither comes. What could not be said is said on the next connection, but only while it is true.
  - **A screen that comes back without being picked has no field and takes no key** before a press on it, or Escape: the
    rest of a password typed for somebody else never lands there. The sign-in screen waits up to 2 s to hear who was
    picked. If that is somebody who is not in its list yet, nobody is chosen until they are, for 2 s at most, and then
    somebody is as at the start (T2472). In front it takes keys only once the picture with who was picked is seen.
  - **The person asks for somebody else**, where the service says that it can bring them (`others`): by a press on the
    program that draws the locked screen, or, where the cover is seen instead, on a sign under its field (also Tab and
    Return). The pointer is drawn on the cover then. At the sign-in screen it is Return, for somebody who is signed in:
    they have no field there. A check that runs ends, what was typed goes, and until the other's screen is there no key
    counts but Escape. 1.5 s after the service has begun there is a sign to wait, and before that nothing in the field's
    place. Escape gives the change up, and so do a sleep, 1 s without a first word, and 15 s without an end. The
    connection ends with it, so nothing that comes late has a way in.
- **The question for an administrator** (T2380; `src/administrator.rs`): a restart with somebody else signed in,
  another person's network or device forgotten, one's own app data shown. The account service puts it to the
  compositor in front, on the connection of the check, and has the password for it from there. It puts one only to a
  compositor that has said version 2 of `people`.
  - Each has a number. An answer that has one is never taken for the lock's.
  - `test/administrator-lines.jsonl` has every line and whole conversations. It is the base system's own, for both halves.
  - **It is over all of the desktop**, on the screen with the pointer, and everything behind it is dimmed, on each
    screen. The program that draws the locked screen draws it, on a surface of its own (`src/lock_program.rs`).
  - **It has the person's input as the lock has it** (`Comp::input_is_taken`), though the screen stays open: no app, no
    typing method and no piece of the shell has a key, a press or a scroll meanwhile. The keys for the volume and the
    light work, and so do the one that locks and those for another terminal.
  - **What is typed is in the lock's one block** (`src/password.rs`), for that question and that administrator alone. The
    program that draws is told how many characters there are, and no other. It begins with the account's own layout,
    as at the lock, whatever the person was writing in. A person with several is told beside the field which one is on,
    and Control-Space goes to the next.
  - **Keys and presses count half a second after it is on the screen.** No picture of it within 1.5 s, and it is declined.
  - **Where the card has the keys by itself, the first key that counts comes a pause of 0.7 s after the key before
    it,** wherever that one went: the rest of a word that was being typed is nobody's. A press on the card ends the
    wait at once. The card is drawn without waiting.
  - **It goes at once** at a lock, a sleep, another session in front, or as its picture, its screen or its connection
    goes. Nothing is left of what was typed. A password that is being checked is given up with its connection.
  - **The apps have their input again** as it goes. After an end that is not the person's own yes or no, keys are
    nobody's until none was pressed for 0.7 s, or until a press of the pointer.
  - One that comes while the answer to a password for the one before it is still to come is declined, and so is each
    where there is no memory for a password.
  - What takes a picture of the screen may have the desktop as it is without one, and not dimmed. (As for the lock:
    nothing but the test tool can take one today.)
  - A name that is empty, longer than 64 characters or has control characters makes it one that is not shown.
- **The question whether it is really the person** (T2530, D475; the same code): an app asks, and the person types
  their own password. The line has `sure` (how sure the computer is of the app's name) and `app`, and `by` is the
  person alone. A `what` that is not known gets the general sentence. `test/reauthentication-lines.jsonl` has every
  line and whole conversations.
  - **The catalogue's name is in the sentence only where the line brings it** (`app_name`, a name as the others are
    bounded). A `catalogue` line without it is drawn and heard as `app_says`: an app's installed desktop entry can be
    written by others, so what is read from it is only the app's word.
  - **It has the keys at once only where a window of the asking app has them,** known by the Flatpak sandbox that the
    window's program came through and never by what the window says of itself; a program outside a sandbox is never
    in front, nor is any app while a list, a move, a drag or a menu's item is under way. Else the keys go on to the
    window, or the surface of the shell's, that had them, until the person presses the card. Where the desktop's own
    had them (the launcher, the dock, a list to choose from) they are nobody's. The pointer is the question's either
    way, and what would switch, close, minimize or hide reaches no window and does nothing. The keys that change
    the keyboard layout (Control-Space, 한/영) are typing, and go where the typing goes.
  - **A press on the card takes the keys at once, also before the question counts them:** they are nobody's until it
    does. Where a surface of the shell's had them, the window beneath it has them after the card, also where that
    surface closed or another took them alone meanwhile.
  - **A key counts for a question only where that question has the keys.** After one that had them ends by itself,
    keys are nobody's until a pause of 0.7 s in them or a press. A question that comes meanwhile without the keys
    leaves that as it is.
  - **After a card ends by itself,** a press where it was is nobody's for 1 s, and the keys after such a press for
    1.7 s more.
  - **After it the keyboard is on something that stands:** where its window is gone or unmapped, or nobody had it,
    the next window has it.
  - An administrator's question ends an app's: the service says `ended`, then asks. Where the password for the
    app's is still with the service, the administrator's waits for that answer, which counts for nothing, and is
    shown then; meanwhile what is typed is nobody's until a pause of 0.7 s, and then the window's.
  - All else is as for an administrator's.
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
    reaches nobody, the pointer stays. A key reaches no app either, and on a locked screen it is not
    typed (T2772): nothing of its press, its repeat or its release. Only the first: every key after it
    is typed, also before the picture is there. A modifier alone is a key: it uses up the first one, so
    a letter typed with Shift held is a capital and is not lost. What something else lit (the pointer,
    a button, the lid) takes the next key. A lid, a new screen, a wake and the session's return light it too (for a sleep, below, only the person does).
  - **A screen that leaves while dark** (T2261; `src/held_screens.rs`) is kept with its windows, for monitors that
    leave the bus when their signal stops. Lit, it has 10 s to come back, or until the lock opens; then it
    goes as an unplugged one. A monitor back under another connector number counts as new.
  - **Lit again** with a picture drawn then, in the commit that makes the CRTC active, so that none
    from before the dark is shown. All CRTCs go dark in one commit.
  - **A monitor that leaves the bus when dark** (DisplayPort) reads as a pulled cable: with more than
    one screen, today's code moves its windows to the main one. Not handled yet.
- **A sleep and a wake** (T2683; `src/unused.rs`, `src/lock.rs`, `src/login.rs`). A computer asleep on its battery
  wakes by itself about once a day to look at the battery, and nobody asked for the screen then.
  - **Before a sleep** every screen is made dark, as above, once the cover is what is on it and before the line that
    holds the sleep is let go (after 2 s all the same). The kernel wakes the screens as they were.
  - **What woke it** is in `/run/rouge/sleep/woke-by`, which the base system writes before the login service says
    that the sleep is over: the one line `{"woke_by":"clock"}`. No file, one that cannot be read, or anything else in
    it, is a person's wake.
  - **A person's wake**, and a sleep that was called off, light the screens at that word, or at an input read before
    it, once the computer has slept.
  - **The key that woke it is not typed** (T2772), whichever is read first. Read before the word, it finds the screen
    dark. Read after it, it is told by the time it was pressed: before the first picture was on a screen, or less than
    0.2 s after it, which is sooner than a person sees a picture and presses. After a sleep in which nothing of the
    person's was read the first key is so judged; pressed later, it is typed.
  - **A wake by the clock** lights nothing. Only the person does: a key, the pointer, a finger, the lid opened. The
    first of them only lights, as on any dark screen. An app, a notice or a sound does not, nor a screen that
    comes: a monitor plugged meanwhile is set up once the person is back. The locked screen's program stays at rest.
  - **An input on the way to sleep**, with the screens out and the computer not yet asleep, lights nothing for 10 s:
    lit then, the screen would wake lit.
  - **Not known without a laptop**: how long after its own resume the login service says that the sleep is over (the
    screen is dark until then, where the lid or a key did not say it first), and whether a firmware reports a lid
    that was opened while asleep. The login service's `LidClosed` comes from the same switch and is not asked.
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
    second, and is read a part a turn. The windows and the
    other shell processes are not touched at any step.
  - **One that writes its core is not killed** (T2615, `src/dumping.rs`; step `core_left`). That takes seconds for
    a large program, which is silent meanwhile, and a kill would cut the core short. Where one is to be ended and
    its status says `CoreDumping: 1`, its connections are closed, the next one starts at once beside it, and the
    helpers that it feeds are ended, so that their names on the bus are free. It is killed after 30 s. As the
    compositor leaves, such a one is left to the system.
  - While a shell process is away, the exclusive zones of its layer surfaces are held: windows
    keep out of where its bar was, a window maximized in the gap fills only what is left, and
    nothing moves when it comes back. A held zone is released when a surface of the same
    namespace (kit's `ShellSurface` name: "menu-bar", "dock", ...) is back with an exclusive
    zone, or when the process is left stopped (then windows are laid out again, once). A surface
    its process destroys on purpose takes its zone with it at once.
  - On the compositor's clean exit, each gets SIGTERM, then SIGKILL after 1.5 s. What the programs
    that are there ask is answered meanwhile, as a piece may be in a round trip when it is told
    (T3004). Nothing else is done: no device is read, a new program that connects is refused, no
    window has the keyboard, no timer runs and nothing is drawn. The screen keeps its last picture.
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
      increasing order, and by name when two are equal. Where several keep space at one edge, the
      smaller number lies nearer to the windows ("Layer surfaces" below).
    - `reserves` (optional, `yes` or `no`, default `no`): the piece keeps space from windows (an
      exclusive zone: a menu bar, a dock, the development strip). The session's start waits for
      that space to count (below, "The session's side"). kit writes it with `kit-react
      shell-piece --reserves`; `--shell-reserving CMD` is the same for a command line.
    - `zones` (optional, needs `reserves = yes`): the namespaces of the layer surfaces of the piece's
      that keep that space, each written as `launcher` is, blanks between them:
      `zones = com.example.Shell.menu-bar com.example.Shell.dock`. The session's start then waits for
      the space of every one (T780); without it, for the first of the piece's that comes. kit writes it
      from the app's declaration (`reservingSurfaces`).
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
    - `dock` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that shows
      the person's windows; written as `launcher`, and a name of its own. The piece is told of them on its
      feed, titles too, and brings one forward at a press on it (below, "The dock's windows"). While the
      surface keeps no room it hides (below, "A dock that hides"). One piece has it, as with the launcher
      (T2390).
    - `words` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that shows
      the words of a typing method; written as `launcher`, and a name of its own. The piece is told on its
      feed what the person is typing (below, "The list of words"). One piece has it, as with the launcher (T1922).
    - `questions` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that
      shows the system's questions, on its feed (`src/questions.rs`, T1734); written as `launcher`, and a
      name of its own. One piece has it, as with the launcher.
    - `banners` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that
      shows notifications as they come; written as `launcher`, and a name of its own. Control-Command-N
      gives the keyboard to the question while one stands, else to this surface, and the same key gives
      it back. The piece is told where the key went, and opens its column when nothing waits
      (`src/waiting_key.rs`, T2431). One piece has it, as with the launcher.
    - `memory` (optional, needs `feed = yes`): the namespace of the layer surface of the piece's that
      asks the person about the apps that are paused when memory runs out (`src/paused.rs`, T1485);
      written as `launcher`, and a name of its own. One piece has it, as with the launcher.
    - `ends` (optional, `yes` or `no`, default `no`; needs `feed = yes`): the piece may order on its
      feed, with a press on it, that the other windows be asked to close before a session ends
      (`{"end":"begins"}`, `{"end":"back"}`; `src/closing.rs`). `{"end":"later"}` takes the press
      for a `begins` that comes once work has finished. A refused order is answered
      `{"end":"refused"}`, and the state line says `"canEnd":true`. While the order stands the record of
      what is open does not change or expire, apps that have named no window are sent close (not a
      dialog, nor the window it holds), and the feed says what is left. The lock, or the piece's
      feed going, takes the order back. One piece has it, the first that asks. It is also the one that does what the
      person starts at the locked screen (`src/leave.rs`).
    - `menu` (optional): the namespace of the layer surface of the piece's that is the menu bar,
      written as `launcher` and not the same name. Control-Escape gives that surface the keyboard,
      then the key, so that the bar opens its menu with a popup of its own (`src/menu_key.rs`). If no
      menu takes the keyboard within 250 ms, the window that had it has it again and a menu asked for
      later is refused. Not while the screen is locked, while a surface holds the keyboard for itself
      or a grab is open, while a button is held, or over a full screen window. One piece has it, as
      with the launcher.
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
  - Where several pieces keep space at one edge, they lie there in the order of their files, whoever came
    first and also after one has started again (T2474, `src/kept_room.rs`): the smaller `order` nearer to the
    windows, and on one level drawn over the other. While the outer one's process is away, the inner one lies at
    the edge; the windows stay.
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
- **The first click on an app that draws with GTK 3** (T1683, `src/first_click.rs`; step
  `first_click_paste`). The one exception to the first click's order (D213): with something copied in
  another app, the window comes forward as the hand lets go, and its app is sent the release 30 ms
  later.
  - Why: an app that pastes at the release asks before it knows of the copy. GTK 3 answers a request
    for the types twice when the news of a copy comes while it waits for them, and what the app asks
    for next gets the surplus answer. LibreOffice Writer's Paste button, pressed in a window behind,
    pasted nothing, or what Writer had copied itself before: 0 of 27 clicks. With the keyboard and the
    copy 30 ms before the release it pastes the new text. The types alone sent earlier change nothing:
    GTK 3 looks at an offer once its window has the keyboard.
  - Which: `src/toolkit.rs` knows GTK 3 by the library that the app's process has mapped, wherever the
    file is, so in a sandbox too. wxWidgets on GTK 3 is one. Firefox, Chromium and Electron load GTK 3
    and draw with their own engine, and are not. An app taken for something else, or not known in time,
    has the release at once, as every app had before.
  - Only when what is copied is another app's, and the keyboard is not in another window of the same
    app. Our own apps and the desktop's pieces wait for nothing.
  - The release has the time at which the hand let go, so two quick clicks are a double click. The wait
    is the same after a long press, since the keyboard and the copy come at the release.
  - A key, a button, a scroll, a pinch, and the pointer leaving the window send the release first, and
    then what came. So do the lock, another person's session, and what the app asks for with the press
    (a menu, a drag, a move or a resize). It is sent once.
  - The pointer's movement in the window meanwhile is told after the release, at its latest place:
    before it, it would be a drag.
  - What an app may read is as ever ("Security notes", T781): the click is a press in it.
- **The pointer's cursors** (task T312, D83, [docs/cursors.md](docs/cursors.md)): our set, drawn by
  the painter at the output's scale and asked by name, placed by its hot spot; a shape a client
  names, or a near one of ours (the table there), or the arrow; over our frame's edges their resize
  shape, and over no client's surface the arrow; a resize grab's edge and a move's arrow; the
  spinner cursors turning at the display's rate from the painter's spinner sheet; at scale 1, 1.5
  and 2, each checked; a client's own surface
  cursor as it is, unless it is a picture from our cursor theme, which is drawn as our cursor of
  that kind (T106, D218, `--cursor-theme`); while the painter has none to give (no painter, a dead
  one, one still asked), ours from that theme, and the built-in arrow where it cannot be read (T2741).
- **A window handled without its app** (task T120, D202, [docs/window-frames.md](docs/window-frames.md)).
  A window is moved from its frame, and from the drag region its app declared, which the
  compositor handles itself, so both work on a window whose app reads nothing. There is no key
  chord for moving a window (D202). A window whose app is not answering (below) is darkened, with
  a turning spinner over it (the painter's, or a still ring drawn in code), and a press anywhere
  in it moves it (taken out at the first motion when maximized; nothing when fullscreen); our own
  bar stays live, keys still queue to the app, and its content gets no pointer events until it
  answers again. Reduced motion holds the spinner still, and it comes and goes by one fade of
  180 ms in its place (T1936).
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
  whenever a painter fails or goes, the compositor draws its own fallback, made in code (a gray
  disc for a button, no title, a plain shadow, the light line on a window's edge), and a painter
  that goes leaves its set on screen.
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
  through xdg-decoration. A title bar 32 points high (`BAR`, the short title bar of our own window frame) is drawn above the client's surface.
  What it is behind its buttons is our own windows' material (T828): the same color, the same
  tint of the wallpaper and the same blur, drawn by the code that draws a material of theirs
  (`src/fill.rs`, `src/blur.rs`), dark on a window that says it is dark, with the painter or without
  it. An app that says nothing is judged by the first rows of its picture (T1534, `src/top_edge.rs`;
  [docs/window-frames.md](docs/window-frames.md)). In a frame with no blur there it has the wallpaper's even color
  under it, as every material (below, "The material's fill"), and the opaque color while the blur is off. Its blur is
  given out after every app's own. In front of it are the painter's pieces: three buttons on the left in the classic order
  (close, minimize, zoom), and the title, each for the active or inactive state; a held button
  shows its pressed piece. Until a button comes a gray disc made in code is drawn (paler on an
  inactive window, so that the window with the keyboard shows even with no painter), so a frame is
  never missing; a title has no fallback, so with no painter there is no title text (the compositor
  draws no text).
  - *Geometry.* The client's surface is the window's content, and everything the protocol speaks
    of is the content: `x`, `y`, `width`, `height` in `windows` are the content's, and `frame` is
    the whole frame, the bar included (its `y` is 32 points higher, its height 32 more). A new
    window is placed with its whole frame centered, so the bar is on the output. A maximized
    window's content fills the usable area less the bar, and the bar sits at the area's top. The
    place and size saved when a window is maximized are its content's, and are given back when it
    leaves the maximized state (for a client drawing its own frame, the place only: it chooses its
    own size, as before).
  - *Input.* The compositor answers every press on a frame itself, and the client sees none: a
    drag on the bar moves the window; a press in the band along its rounded outline (the bar's
    top 3 points included) resizes from that edge or corner (below, "Where a window resizes"); a
    double press on the bar (within 0.5 s) zooms it, or back; a button acts on a release inside it, and a release elsewhere does
    nothing. Close asks the app to close; minimize sends the window to the dock (below, "Minimizing"), and
    while there is none it is drawn disabled (its inactive piece, on an active window too) and takes
    no press; zoom maximizes and back. The pointer over a frame is the
    compositor's, so no window under it gets enter or motion.
  - *Hidden and shown again.* A client may hide its window with a commit of no buffer and keep it. What it asked
    for last, through either protocol and also while it was hidden, stands as the window is shown again.
  - *When the app does not answer*, moving, resizing and zooming still work, since they are the
    compositor's alone (the client's surface keeps its old size until it answers). Close on a
    window marked not answering is only logged; a click in the window asks (T2857).
  - *Shadow and corners.* The frame's radius is ours, not the app's: `FRAME_RADIUS` (18 points,
    the design's window radius, as a shaped kit window's) in `src/decorations.rs`, the one place
    to change it (a painter's set may carry it later).
    The painter's shadow goes around the whole frame, bar and content, for the
    active or inactive state, and its light line is one ring just inside the whole frame's edge, in
    front of the content too. The bar's top corners are cut as a material's are, by the frame's
    outline, and the content's bottom corners as for a rounded window (`src/frames.rs`). A maximized
    window's frame is square and has neither shadow nor line. Until those two come they are made in
    code.
- **Minimizing** (T780, T2390, `src/minimize.rs`): a window goes to the dock with its dialogs, and is out of
  sight as on another desktop: its app is told so (`suspended`), and it keeps its place, size and desktop.
  - *Who does it:* the window's button, Command-M, and the app itself (`set_minimized`). Not a window that
    fills the screen, nor one whose app said that it may not be (its shape). As with any press on a frame, that
    on the button brings the window forward first; after it the next window has the keyboard.
  - *Only while the dock is there:* the piece with the `dock` has its feed and its surface is on the screen. Else
    the button is drawn disabled, nothing is minimized, and apps are told (`wm_capabilities`).
  - *Back:* by the dock, by Command-Tab for an app that has no other window (the one used last), and by an
    activation with a good token, from a press made since: what an app still had to answer as its window was
    minimized, as with a dialog, stays with that window and asks for attention. The window is on top of its desktop, which comes into sight, and has the
    keyboard. An activation without one marks it as asking for attention.
  - *No window is lost:* when the dock goes, they wait 5 s for its next start; then all come back to their
    desktops, behind what is there, and the keyboard stays. As a session ends, those that are asked to close come
    back for their question, and are minimized again if the end is called off.
  - *Hiding an app* (T2537): Command-H hides the app in front, Option-Command-H every other one, and the piece with
    `app_menus = yes` says the same on its feed at a press, `{"hide":"app","window":12}`, `"others"`, or
    `{"hide":"none"}` to show all. Its windows go the same way, one in full screen too, with no picture, and the dock
    is not told that they are minimized. The dock, the switcher, an activation and Show All bring back what hiding
    took and nothing that the person minimized. Who is one app is the compositor's word (apps.rs). Check:
    `app_hide` in `test/steps/`.
  - *Its small picture* (T2393, `src/pictures.rs`): made once as the window goes, of the picture its fade has: the
    window's body without its shadow, 48 points at its screen's scale on the longer side, 144 pixels at most. 64
    windows have one, 5.3 MB in all. It is in memory alone, for as long as the window is minimized, through the
    lock as well. No program gets it: the dock is told its size on the feed and says where it belongs
    ([protocols/rouge-window-pictures-v1.xml](protocols/rouge-window-pictures-v1.xml), offered to the desktop's
    pieces), and it is drawn over the dock's own pixels and under its menus. A dock that lies has a window's
    picture in the wrong place of its own surface, and no more. A window has none, and the dock shows its app's
    icon, where its fade has none: it was not in sight, or was full screen, or more went at once than a quarter of a
    second has room for.
  - *Its way to the dock* (T2464, `src/to_dock.rs`; the path in `src/way.rs`, the design T1941's): the picture that
    its fade has goes to the place that the dock names, in front of the other windows and of the dock. It gets narrow
    before it gets low, and its path bends outward, the more the further from the screen's middle it stands. Back, the
    picture of a window that enters comes the same way. Its dialogs lie on it all along. The dock names the place some
    frames later: until then it heads for the end of the dock's bar, and with no place after 250 ms it goes no further
    and fades. Called back on its way it turns round, from where it is and at the speed it has. At most four are on
    their way at once, and each has ended after two seconds, with the screen off too.
  - *For all else it is there already:* away, it is minimized from the first moment, and a press on its picture is for
    what lies under it; back, it is at its place with the keyboard. Its app is told nothing more, and draws no frame
    for it.
  - *A fade in place instead:* with reduced motion, for a window with no small picture, and from another screen than
    the dock's. The lock, a change of desktop, and a screen that goes or has another scale end it at once.
  - *Its cost:* of a picture that gets small, the smallest of its halves with enough pixels is drawn, so that a pass
    reads about as many pixels as it shows.
- **What stays out of captures** (T1139, T2694; `rouge_capture_v1` in
  [protocols/rouge-capture-v1.xml](protocols/rouge-capture-v1.xml), all of its handling in `src/capture.rs`; the design
  is [hidden-from-captures.md](../../kit/docs/proposals/hidden-from-captures.md)). An app says of a surface that a
  region of it, or the whole, stays out of captures, from that surface's next commit. A window's mark is that of its
  surfaces, subsurfaces and popups; a dialog follows its window; what has closed and is still seen leaving keeps it.
  **Every capture asks `Comp::capture_of` (or `capture::shown`) what to show of a window**: nothing captures yet, so
  the control socket's `windows` and `leaving` and the tests alone do. Offered to every client, since it only takes
  away; at most 256 objects a client and 64 rectangles a region. Ours and passing: a public protocol replaces it.
  Check: `test/steps/captures.py`.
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
  T662): both in [docs/window-frames.md](docs/window-frames.md). Since version 5 the compositor speaks
  too: `closes_for_quit`, just before an `xdg_toplevel.close` that is for a quit of the app or for the
  session's end (closing.rs), so that the app knows it is not the person's close of that window
  (T3032). All apply at the toplevel's commit, relative to
  the window geometry's origin, and are taken against the geometry as it is when used (the drag
  region intersected with it, the controls' block, 52 by 12 points, clamped inside it, and none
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
  drawn in every frame: past the caps below, a part has one even color behind it while they are full
  ("The material's fill").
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
- **A blur that follows what is painted** (task T2491; `set_tint`, version 3 of the same protocol;
  `src/blur.rs`, `Follow`). For what fades, scales and leaves within a surface of the shell, as the
  banners do: rectangles would show the blur whole behind a card that is hardly there. The surface
  tells once where such parts may be (the whole of it) and its tint's opacity at rest, t. At each pixel
  the blur's share over what is behind, sharp, is a·(1 − t) / (t·(1 − a)), 1 from t on, with a the
  opacity of the surface's own pixel. A part painted at a strength of k is then exactly k of the part
  at rest and 1 − k of what is behind, for a fade, a scale and a blurred edge alike.
  - The opacity is read from the picture of the surface that the same frame draws over it, so the two
    are never a frame apart. The blur is kept as any other and only cut again when the surface draws.
  - Only the shell's surfaces may ask (`not_shell`, a protocol error, for any other client).
  - On pixman the cut is made on the CPU, by the share at each pixel. Those are made from the surface drawn
    alone, once for each of its pictures, so a film behind it costs the cut only. What three banners
    over one cost there is in T2491.
  - Once the last five blurs of one, each with its cut, took more than a quarter of a frame there
    (`FREEZE_OVER_MS`, their median) while something played behind it, the surfaces that come after have the tint alone, for the
    session. A caret that blinks is not something that plays. No surface changes while it is seen, so a
    film loses frames under the first one only.
  - It holds a second picture beside the blur's, which the bound on the materials' pictures does not count
    (the stats' `bytes` do). It goes with the blur: a blur that fails leaves the tint alone.
    It is the shell's alone, so there is one for each of its surfaces at the most.
- **The material's fill** (task T816; `set_fill`, version 2 of the same protocol; `src/fill.rs`).
  A client may leave the color over its material to the compositor: it tells the color and its
  opacity, and paints nothing there. The compositor draws it over the blur and under the surface,
  cut as the material is.
  - It is tinted by the wallpaper's color: 30% of the way in hue and chroma, in Oklab. The fill's
    own opacity is kept, and its lightness but for what sRGB cannot show. So windows follow the
    wallpaper, and no client is told its color. A client's own picture of its surface does not
    have the fill in it.
  - It is drawn in every frame its surface is, whatever the blur does: off, failing, past its caps,
    or none (fullscreen). The client painted nothing there, so a
    fill left out would be a hole. It is kept with the surface's state: a client that is slow or
    stopped keeps its fill, in the new tint too.
  - **Where nothing is blurred behind it** (T1608), a fill that is not opaque is made so. Under it is
    one even color, as near as one is to the blur: the mean of the wallpaper there, mixed as a blur
    mixes it, its saturation raised the same. So a window past the caps is close to its neighbors and
    never shows the desktop sharp. A client that paints its own color has the same under it, but for
    the shell's surfaces whose blur follows their own pixels (`set_tint`): an even color would be seen
    where they paint nothing.
    - It is the mean over the material's place and 30 points around it, as far as a blur reaches, from a
      grid of 16 by 16 means made once with the wallpaper's picture. A window that moves a little
      changes a little: no fade is needed, and no frame but those it moves in.
    - It is the wallpaper's, not that of a window behind. No picture is read back for it.
    - While the blur is off for the whole desktop its clients know, and give the opaque form
      themselves. That is left as it is, and the frames' bars follow it.
  - A new tint is in the next frame, on every window. With a new wallpaper it follows the fade.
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
  - On pixman a window of more than 4 million pixels, as one of 1200 by 850 points at scale 2, has its picture
    at half its size, on its way in too (T2439). It is drawn as large as any while it moves, a little soft.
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
    but covers. Beside and over the dock, at whichever edge it is, the line is the dock's own drawn
    edge (what it takes the pointer on), `gap` short as with a window, not the end of the strip it
    keeps, which includes its shadow's room. An output's edge where another output joins it is not a line.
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
    | `pass_speed` | 300 points a second (0: speed never passes) | macOS 27.0.1 held at 250, held or not at 300, passed from 350 (posted events, T2751) |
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
    align '{"cmd":"set_alignment","pass_speed":300}'     # the default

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
  nowhere (covered) gets its frame callbacks once a second, also on an idle screen (all of them in one
  wake-up while another session is in front, `src/unseen.rs`). One that only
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
- **A drag from inside an open menu** (T1551; `drag_asked` in `src/menus.rs`). The library starts a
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
      for it; with `zones` in its file, when each surface named there does, so that the first windows
      are placed clear of the menu bar and of the dock, though one program draws both and one comes
      before the other (T780). A dock that hides keeps none, and is in with its first commit. For any other the first
      commit does not count: a kit shell surface sends no zone until it has
      laid itself out, after its first frame (measured: the first commit and the first two
      buffers carry none, the zone comes on the third commit). Binding the painter's global does
      not count for it either. In the play image's start on the Mac VM, where the strip's
      first frame came about 1.4 s after the compositor's start, this moves `READY=1` from about
      0.45 s to about 1.4 s;
    - any other: when its first layer surface's first state is committed (its exclusive zone
      then counts, before any buffer), when it binds the painter's global (the painter has no
      surface of its own), or when its first ordinary window is on the screen: the setup's program
      has nothing else, and with it `READY=1` came at the bound (T2522).
  - One that is left stopped (it asked not to be started again) is no longer waited for. One that
    keeps ending is waited for up to the bound. There, a warning names each process still waited
    for, and why (no layer
    surface, window or painter's global yet; or it reserves space and has no zone yet, with the surfaces of
    its `zones` that miss theirs). So a piece that
    declares `reserves = yes` and never sets a zone, or not that of each surface in its `zones`, holds
    every start to the bound. So does a
    piece that shows nothing and does not bind the painter's global, unless its file
    says `shows = no`: that one is not waited for, and named in no such warning.
  - A piece that reserves space without saying so is in at its first commit, before its zone:
    windows opened at `READY=1` may be placed against the whole screen, and stay where they are
    when its zone comes (a window is not moved when a zone appears later).
  - The log names the usable area in `READY=1`'s line, and in a line each time the layer
    surfaces' zones change it ("the usable area is now"), so a session's log says whether the
    first windows were placed before a zone counted. While `READY=1` waits, each commit of a
    shell process's layer surface is logged with its buffer, its zone and the usable area after
    it.
  - The sign-in screen's `READY=1` waits for its first finished frame on a screen, with no bound of its own
    (T1631): one that takes the card and never draws is no good start, and its unit's limit ends it. Where no
    frame can come it is sent at once: another session is in front, at the start or before that
    frame, or no screen is lit any more. A monitor that is off but connected is lit, for the card. With
    none connected the compositor ends with an error, as before.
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
  - After a wake by the computer's own clock ("A sleep and a wake") it says at once that nobody is there, and not
    first that somebody is: the base system reads this as its look at the battery ends, and sleeps again.
  - While another session is in front it says at once, and at a start there, that nobody is there, whatever keeps
    the screen on: the one in front speaks for the person (T2314). Back in front it says that somebody may be, before any
    input, and the time counts from then.
  - It says at its start that somebody is there. One that hangs cannot take its word back: it is ended (next).
- **A desktop that hangs** (T2425, D173, `src/alive.rs`) is ended by the service manager and started anew, as after a
  crash. From `READY=1` on its unit is watched (`WATCHDOG_USEC`, set at run time), and only a loop that turns gives a
  sign of life (`WATCHDOG=1`).
  - With somebody there it is ended after 30 s without a sign, of which there is one each 10 s at the least. With
    nobody there it is 5 minutes, and one a minute, so that the machine can rest.
  - A sign goes with a turn that the loop makes anyway, once half of that time is over. A timer wakes the loop for one
    only when nothing else did.
  - The longest that the loop went without a turn was 1.9 s, with the memory used up and swapping (measured 2026-12-28
    on hosted machines, drawn in software). With 40 busy programs a core and a session's weights
    ([spec 34](../../specs/34-session.md)) it was 0.8 s. As an equal of those programs it was up to 35 s: the weight that
    `session-up` gives is part of this.
  - A graphics driver that starts its chip anew holds up whoever waits for a picture. By its own limits it begins with
    that before the 30 s are over: 2 s for amdgpu (`amdgpu_device_get_job_timeout_settings`), 5 s for xe
    (`xe_hw_engine.c`), 10 s for nouveau (`NOUVEAU_SCHED_JOB_TIMEOUT_MS`), 20 s at the most for i915
    (`DRM_I915_REQUEST_TIMEOUT`), read in the source of Linux 7.4. How long a chip then takes is not measured, and the
    limits of Nvidia's and Apple's drivers were not looked up.
  - **Known limit:** a compositor that a graphics driver holds in the kernel and never lets go cannot be ended by a
    signal, and so not by this. Only starting the machine anew helps then.
  - Asleep, the service manager's clock and ours both stand still.
  - `info` on the control socket tells of it (`alive`): the signs, and how many of them the timer woke the loop for.
- **Keeping the screen on** (T868, D241, `src/awake.rs`):
  - Any app may ask for it, with a surface (`zwp_idle_inhibit_manager_v1`). It holds only while the last
    frame showed that surface and the desktop is in sight: not behind the lock or another session, nor
    with the screens dark or all gone. Hidden, minimized, covered whole, or gone, it holds nothing. One
    point of it left to see is seen.
  - It holds only while the person can be told of it and stop it: while a piece with `awake = yes` runs,
    is heard, and has read what it was sent. So nothing holds between two of its starts, nor before it
    has read its first state, nor once it has left its feed unread for 5 s, until it has read all of
    it. A request of the shell's own pieces needs no such piece.
  - Which app it is, is never the app's own word. In a sandbox it is the id the sandbox gave. A program
    outside one is the app its unit is named after, if the image has such an app (below): the
    unit it ran in when it connected (`app-ID.service`, `app-ID@….service`, `app-ID-….scope` or, for
    all that is in it, `app-ID.slice`, each with or without a launcher's name before the id). So what is
    started in a terminal is the terminal. Anyone else is not counted, and the log says so once for a
    connection.
  - **Which unit names give an app** (`app_by_unit`, T3083). The image has the app if it has a desktop
    entry of that id in `/usr/share/applications`, or declares it: `kit.id` in a
    `/usr/lib/rouge/apps/*/package.json` that says `kit.hasWindow: true`. The declarations are read once,
    the first time one is needed; a broken one is logged and skipped. A piece of the desktop says
    `hasWindow: false`, so it is no app by this. A person's own folders do not count.
    - What the id gives, besides being counted here: a row in the apps' list (the dock, Force Quit),
      Quit from the dock and the bar's menu, Hide by app, a longer wait for its first window
      (activation.rs), its windows' places and their coming back at the next sign-in, and an End of that
      one copy where it hangs (questions.rs). All of it is what an app with an entry has; none of it is
      asked of the person. Game mode and a web link's press go by the sandbox's word alone, and where a
      file dialog goes by the sandbox's word or the process: this id changes none of them.
    - A program with neither has no id: the menu under its name has no Quit, for an order names apps
      by their ids. It quits as the program itself has it, and Force Quit ends it.
    - An app that is only declared cannot be started by its id (that takes an entry), so one that the
      last session had open comes back only if something else starts it, as the dev image's session does.
  - The piece's state line carries `"awake":[{"id":"org.example.Video","stopped":false}]`: each app whose
    request holds now, or would if it were not stopped. It is the whole list at each change.
  - The piece says back, one line each, `{"awake":"stop","id":"…"}` or `{"awake":"allow","id":"…"}`. There is
    no answer but the next state line. A stop for an app that asks for nothing now, or has just gone, does
    nothing. An app that is stopped can be allowed at any time.
  - **The person's own hour** (the Control Center's "For 1 hour"): the piece says
    `{"awake":"hold","seconds":3600}`, and 0 to end it. An hour is the most that is taken. The compositor
    keeps the end, on the clock that counts sleep, so that it comes though the piece has gone; the state
    line says it while it runs, `"awakeUntil":1767040860000` (milliseconds since 1970). It names no app
    and needs no piece that shows it. While the desktop is out of sight, as above, it holds nothing, and
    afterwards what is left of it holds again. A closed lid and Sleep win. It ends with
    the session.
  - A stop is for the app, not for a window: it holds for all of its windows and connections, until the
    person allows the app again or the last connection of the app to the desktop has gone. Nothing else
    is looked at: an app that closes everything and comes back has quit, for the person, and if it asks
    again it is in the list again. A new connection that is taken before the end of the old one is seen
    keeps the stop, one taken after it does not. A stop outlives a restart of the piece.
  - One app has 64 surfaces that ask, at most; one more is not counted. The list has 128 apps at most, the
    first by name; one more is not counted either.
  - **An app that asks through the portal** (T1119) names no surface. The portal's service says which app
    it is, over `rouge_awake_v1` ([protocols/rouge-awake-v1.xml](protocols/rouge-awake-v1.xml)), and it
    counts while the last frame showed any window of that app. The rest is the same: one line in the
    list for both ways of asking, and one stop.
    - The service gets no answer, and what it said ends with its connection.
    - 1,024 such requests at once from one client; one more, and an id that is no app's, count for
      nothing. An app in a sandbox is not offered this.
  - It is about the screen only. A closed lid and the person's own Sleep win, whatever an app asked.
- **Game mode** (T1961, D441, `src/game.rs`): while a game is in front and full screen, the base's unit
  `rouge-game@<the app's unit>.service` runs, which gives the game more of the computer
  ([spec 34](../../specs/34-session.md), section 10). The compositor starts and stops it, by the person's
  service manager on the session's bus.
  - **Which app.** One in a Flatpak sandbox whose entry has the category `Game`, with its window in front, full
    screen and in sight: not behind the lock, nor with another session in front. The id is the sandbox's, and
    the unit is that of the window's copy (below, "Which copy of an app a window is of"), which for an app of
    X11 is its own and not its X server's. A launcher counts for what it starts. No app can ask for the mode.
  - **It is on when the service manager says that the unit is active**, not when it was asked for. A start that
    failed is not tried again until the window has left the front or full screen and come back.
  - **It ends** 2 s after the game is no longer in front and full screen, so that a glance at something else does
    not take it away. It ends at once when the person turns it off, when the game's connection goes, and when
    another game takes its place. The unit ends by itself with the game's own, and with the session.
  - On each new connection to the bus, a unit that nobody wants now is stopped. The connection is made at the first
    game, and is tried again after 1 s, up to a minute apart.
  - It is on only while the person can be told of it and turn it off, as an app that keeps the screen on (above):
    while the piece with `awake = yes` runs and has read what it was sent.
  - The piece's state line carries `"game":{"id":"org.example.Chess","on":true,"stopped":false}` from the first
    time it is on until the app has quit. It says back `{"game":"stop","id":"…"}` or `{"game":"allow","id":"…"}`.
    A stop holds until the person allows it again or the app's last connection has gone.
  - While it is on the game keeps the screen on, and is in the list of the apps that do. A stop there ends that
    alone.
- **The menus of the app in front** (T741, `src/app_menus.rs`; the design is
  `kit/docs/proposals/app-commands-on-the-desktop.md`). An app can say where on the session bus a window's menus are,
  by KDE's `org_kde_kwin_appmenu_manager`, as Qt 6 does. Nothing shows them yet: they stay in the window.
  - The piece whose file says `app_menus = yes` is told on its feed of the front window's address, and whose window
    it is. The window's last address counts, given before or after it was shown. It is told too whether the window is
    its program's only one but for those above it (`isOnly`), since a program can give one menu for itself and no window.
  - It says when the person has chosen an item. The shell's menu or the launcher's panel goes, the window has the
    keyboard, and once the app has answered a ping sent after that the press counts as one in that app: so Paste has
    something to paste, and what the item opens comes forward. The piece is told `now`. It is `refused` when the
    keyboard leaves the window meanwhile, the screen is locked, or a second has passed. One item waits at a time.
  - Checks: `app_menus` and `app_menu_chosen` in `test/steps/`.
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
  - **A package with several entries** (LibreOffice: Calc, Writer; `parts.rs`): a window of a Flatpak app that
    calls itself an entry that its own package exports, below the package's id, is shown under that entry:
    in the dock's windows, the switcher's row, the focus, attention and the orders to quit. The list has a
    row for each such entry, with `"of"`, the package's id; the package's row counts all windows as before,
    and has `"ownWindows"`, how many of them are under the package's own id. A dialog that names none goes
    with the nearest window over it, of the same package, that names one. A name that some program is
    connected as already is left to that program. What the app may do (presses, screen on, clipboard, permissions, kept places) stays
    by the package's id.
  - **An app with a window that never showed** has `"waiting":8123456`: when the last of them was made, on the
    same clock. It is not among its `windows`, which are all that were shown and are there, on any desktop. So
    one that has just closed its only window may have the next on its way (T2301).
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
  its line in the job's summary (`UNJUDGED`), not its color. Among
  them (T121), a second monitor comes and goes while the first shows moving content; what that holds,
  and what a virtual card cannot show, is in section 5 of that page. The lights of Caps Lock and Num Lock go to
  every keyboard (T1795), also one connected later; `test/lights-check.py` checks them on such a card with keyboards
  made in software (uinput) and the console's keyboard switched off, a step of the same job. So is `test/touchpad-swipe-check.py`
  (T2925): three fingers on a touchpad made the same way, read by the real input library, go to a new desktop. The
  check's `test_click`, `test_key`, `test_motion`,
  `test_scroll`, `test_axis` (one axis frame sent as given, past the feel: the toolkit check's,
  `test/toolkits/`, docs/toolkits.md), `test_hold`, `test_pinch`, `test_focus` (the keyboard on a window by its id, mapped or not) and
  `test_idle` (how often the timer for an unused machine woke, how many requests there are) and
  `test_units` (which unit programs are in and where apps are looked up, for `src/awake.rs` and `src/apps.rs`) and
  `test_lookup` (what is under the pointer, found the quick way and the long one, over the whole output) and
  `test_top_held` (the card never has a window's first rows, `src/top_edge.rs`) answer only on
  the headless backend started with `ROUGE_COMPOSITOR_TEST_INPUT=1`. `test_token` (an activation
  token for a press made there, so that a check's window opens in front) answers on every headless one.

  | Request | Answer |
  | --- | --- |
  | `{"cmd":"info"}` | pid, Wayland socket, backend and renderer, output (name, size, refresh, scale), whether dmabuf is offered, `grabs` (whether the pointer and the keyboard are grabbed) |
  | `{"cmd":"windows"}` | each window: id, title, app id, mapped, x, y, width, height, focused, `factor` and `own` (an app drawn smaller, above: its factor, 1 for any other, and its size in its own points), `untouched` (nobody has moved or resized it since it was placed: a change of scale places it again), `attention` (it asked to come forward with a token that opens nothing), `toolkit` (which one its client uses; `ours` for our framework's, or `unknown`), `dialog` (`parent`, the window it is a dialog of; `modal`; `held_by`, the dialog that holds it: ids or null) |
  | `{"cmd":"picture"}` | a header line `{"ok":true,"width":W,"height":H,"bytes":N,"launcher_frames":F}`, then the output as a PNG of N bytes; the client writes it where it wants. Headless it is the last frame drawn, which right after a request may still be the one before it. `launcher_frames` counts the frames drawn with the open launcher in them: at 0 it is not in this picture, at 1 this is its first (T2396) |
  | `{"cmd":"display_properties"}` | Read only (T537; `src/display_props.rs`): `connectors`, each with its `name` (as `Interface-N`), `id`, `state`, `size_mm`, `properties` (each `name`, `kind`: boolean, range, signed range, enum, bitmask, blob or an object's kind; its `value`; the `range` of a range, the `choices` of an enum; a blob by its `size` only; `mutable` and `atomic`), `edid` (decoded below; null without one) and `crtc` (the CRTC driving it, null when none: `id`, `ours` when the compositor drives it, its `properties`, and its `primary_plane` with `id`, `ours` and `properties`); and `active` (whether the session holds the screen now). No probe is forced and nothing is set. `edid`: `size`, `version`, `checksum_ok`, `input` (`digital`; from EDID 1.4 `bits_per_color` and `interface`), `srgb_default`, `chromaticity` (`red`, `green`, `blue`, `white` as CIE 1931 x and y, to 1/1024), and `extensions`: a CTA-861 one with its `blocks` (`colorimetry`: the wide colour spaces it takes, among BT2020RGB, BT2020YCC, DCI-P3, opRGB and the YCC ones; `hdr static metadata`: its `eotf` list, SDR, PQ or HLG, and `max_luminance_cd_m2`, `max_frame_average_cd_m2`, `min_luminance_cd_m2` when stated; `hdmi vendor`: `deep_color_bits_per_pixel`), any other by its `tag` only (DisplayID is not decoded); `error` for what a short or broken blob does not hold. Headless, and while the thread for several screens is at work (the card is not read then): `connectors` empty and `why` |
  | `{"cmd":"scale"}` | `outputs`: for each output its name, `scale`, `scale_120`, `way` (`exact` or `shrink`), `drawn_at` (the scale composed at and told to clients), `whole` (what whole-number clients are told), `way_note` (why the way in force is not the one asked, when it is not), `size` in pixels, `logical` size in points, `usable` (the area windows are placed in, the reserving pieces left out: x, y, width, height in points), `pointer` (where it is, in points), `steps` (each 25% step from 1 to 3 and the scale offered for it on this screen), the `default` and `why`, `physical_mm` and `internal` |
  | `{"cmd":"set_scale","scale":1.5,"way":"shrink","nudge":true}` | the output's scale changed now: a number from 0.25 to 8 (kept in 120ths), or `"default"`; `way` (optional) `exact` or `shrink`, and alone it switches the way at the same scale; `nudge` (optional) moves the scale to the nearest the screen divides by (an output with no size is refused); `output` may name the output (there is one). Answers `scale` and the output as `scale` does; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"set_scale","logical":[1440,900]}` | the output made that many points, exactly, drawn the shrink way ("An exact size", above); no `scale` or `nudge` with it. `scale` then answers the true ratio as `scale` (`scale_120` its nearest) and the size asked as `asked_logical` |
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
  | `{"cmd":"set_alignment","hold":32,"pass_speed":300,"gap":1}` | any of them set now, the others kept: `hold` from 0 to 200 (0: off), `pass_speed` from 0 to 5000 (0: speed never passes), `gap` a whole number from 0 to 4; or `"default":true` alone for the defaults. A drag in progress takes them at its next motion; held until the session ends, not saved. Answers as `alignment`; anything else is refused with `ok: false` and changes nothing |
  | `{"cmd":"desktop_corners"}` | the desktop's rounded corners: `radius` in points (0: off), `corners` (`all` or `top`), the `area` they round (x, y, width, height in points), whether they are `drawn` now (false when off or under a full-screen window), `square_px` (each round corner's square, a side in the output's pixels at its scale, to crop a picture of exactly them), `made` (how many times their pictures were made), `scale` and `radius_max` |
  | `{"cmd":"wallpaper"}` | what is behind everything (above, "The wallpaper"): `shows` (`picture`, `gradient` or `none`), its mean `color` (null with none), its `size` in pixels on the first screen, how many gradients the frames made since the start (`makes`) and what the last took (`made_ms`); of a chosen picture, the sizes held (`pictures`), how many came (`loads`, the last made in `load_ms`) or did not (`failures`), and in how many `parts` the renderer was given them, the longest in `part_ms`; of a fade, the new picture's share (`fading`, null with none), how many there were (`fades`), and how many pictures it comes from (`old`) and wait (`next`). `{"cmd":"hold_wallpaper","ms":53}` holds every fade there, `null` lets it run from its start (test input) |
  | `{"cmd":"feed"}` | the focused window's feed: `built`, the state lines built so far, and the `pieces` that have one (never a line's text) |
  | `{"cmd":"launcher"}` | the launcher's panel: whether there is a `surface`, it is `ready`, it is `open`, a key `waits` for it, and its process was `ended` for having none; and `shown_us`, the last 64 openings in microseconds, from the key's own time to the refresh that shows the panel (headless: the refresh a screen would show it at) |
  | `{"cmd":"set_desktop_corners","radius":16,"corners":"top"}` | either or both set now: `radius` a whole number of points from 0 (off) to 64, or `"default"` (18, the windows' radius); `corners` `"all"` or `"top"`. Answers as `desktop_corners`; anything else is refused with `ok: false` and changes nothing |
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

- **The compositor looks at an app's picture** to know whether it is dark (T1534, `src/top_edge.rs`), for a window that
  has the compositor's title bar and does not say it. Our renderer draws the first 4 points of its content into 64 by 4
  pixels, and those are read back. All that is kept is light, dark or not known, with two times; no pixel goes to the log,
  to the control socket or to any client. What an app gains by what it draws there is the bar in that tone, over
  its own window, which it could have asked for. The card is never waited for. An app that draws again and again
  costs one such read each 150 ms at most for each window, less than the frames that it asks for by drawing.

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
- **Game mode** (T1961, `src/game.rs`) takes from everyone else for one app, so no app can ask for it, and it is
  never on unseen (above). The app is named by its sandbox, the category is read from its installed entry, and the unit
  from the kernel. The most that the piece's word can do is turn it off, or on again for a game in front.
- **Where an app's menus are** (T741, `src/app_menus.rs`) is told to the one piece with `app_menus = yes`, of the window
  in front alone, and to no app.
  - An app in a sandbox cannot give one yet: it is not offered the interface, which is the owner's to rule on
    (D184).
  - The address is the app's claim, and any program can name another's. The piece is told with it whose window that is:
    the process of a program in no sandbox, or what its sandbox said. Whoever reads the menu asks the bus whether
    that connection is this client's, first.
  - The compositor calls nobody on the bus. It takes an address only in the form the bus has for one, 255 bytes a
    part at most, keeps one for each surface, and writes none to its log.
  - That piece can have an item run in the app, and with it what is copied given to the app: once for each press of
    the person's on that piece, and only in the window that is in front.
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
- **The dock's windows** (T2390, `src/dock.rs`) are told to one piece of the shell, by its file's `dock`, on
  its feed, and to no app: which windows are open, on every desktop, and what each is called, is private.
  - The state line has `"windows":[{"window":12,"id":"org.example.Mail","title":"Inbox","front":true}]`, the
    one used last first and 64 at most. `id` is the app as in "How each app is", and `program` stands in its
    place for what is none. `"minimized":true` is there for one that is minimized. With it,
    `"picture":[48,30]` is the size in pixels of its small picture, where it has one. A window's number is ours and
    is never used again. A dialog is not listed.
  - A title is a claim and private. It is cleaned as the feed's others and cut at 128 characters, and no line of
    the log and no answer of the control socket's `feed` has one.
  - The list is made at once as another window is in front. For anything else (a title, a dialog, a window that
    comes or goes) it is made four times a second at most, so that no app can have the dock drawn all the time;
    `windows_made` in the control socket's `feed` counts it. While the screen is locked it is not made,
    and no line has it.
  - The piece may write `{"bring":12}`: that window comes forward with the keyboard, and its desktop
    with it, and is minimized no more. It needs a press of the person's on the piece, and each is good for
    one. It does nothing where the key that switches windows would not (the screen is locked, a question of the
    system's has the keyboard, or Command-Tab is held), nor for a number that no window has.
    A window brought so brings the older window that its program has on another connection right beneath it, the
    one used last, so that a toolkit's dialog with no parent does not come alone; any window of a second
    connection does, as such a dialog cannot be told from an ordinary window (T2968).
  - By the same rules it may write `{"move":12}` (T2456, D202, `src/dock_move.rs`): that window comes forward and is
    moved, with no button held. It asks nothing of the app, so it works for one that has stopped answering. Not
    for a window that is minimized or full screen: that one has `"fullscreen":true` in the line.
    - *The pointer goes to the middle of the window's top edge* and has the window as a drag of its title bar has:
      it lines up, goes to other screens and desktops, and its dialogs go along. It is the one place where the
      desktop moves the person's pointer. It would else stand in the dock, at the screen's end, from where a
      window can only go up.
    - *A press or Return puts it down. Escape puts it back:* its place, its desktop, and maximized if it was. The
      arrow keys move it by 10 points, with Shift by 1, and nothing holds it at a line then.
    - *No app gets* the press, its release or any key meanwhile. The keys for the desktops, for sound and light,
      the lock and another terminal do as ever; every other key does nothing.
    - *What ends a drag ends it*, and the window stays where it is, in reach: the lock, a question for an
      administrator, the session that goes behind, a screen that goes or changes, a window that closes, is
      minimized or changes its mode. So does a
      surface of the shell that takes the keyboard. A question that comes by itself takes none: it stands beside
      the move, whose keys these still are, and the press that puts the window down is no answer to it.
    - The window has `"moving":true` in the line while it lasts. The dock's program has a screen reader say that it
      has begun, and the keys that end it.
  - It writes `{"starts":7}` at a press on it that starts or opens something, and `{"unopened":7}` if nothing
    comes of it (T2848, `src/opening.rs`): the keyboard, which nobody has while a window is waited for, goes
    back at once. It ends only the wait of that press.
  - Its `{"dock":"look"}`, for an app that could not open, has a dock that hides (below) shown for
    4 s. It needs no press, and is heard once in 10 s.
  - The feed goes to the process that the compositor started, as a descriptor. Another that runs the same command
    has none, and is an ordinary client. The limit is the one named at the focused window's feed, below.
- **A dock that hides** (T780, `src/hiding.rs`): the surface that a piece's file names as its `dock`, along the
  bottom, is off the screen while it keeps no room (no exclusive zone), until the pointer is at the edge.
  - *Who decides:* the piece says only whether it keeps room. The compositor moves the surface by itself, so the
    dock comes at the next frame whatever its program does, and the program draws nothing for it. It is told
    only whether its surface is on the screen (`wl_surface.leave` as it is away, `enter` as it is seen again),
    and of no other size, scale or state.
  - *It comes* as the pointer is in the last 3 points of the screen, within the width of its input region, with
    no button held; for a popup of its own; and with the keyboard. *It goes* 300 ms after the pointer has left it
    and what lies under it, but not while a popup or the keyboard holds it. The 300 ms do not begin while any
    button is held; one that goes down once they have begun changes nothing.
  - *Not over a full-screen window*, nor behind the lock.
  - *Away*, its surface is in the layout as before, with its size and its buffer: minimized windows stay in it,
    and popups are placed as if it were out. It takes no pointer, and no frame is drawn for it. Its program draws
    once a second at most, as for any surface that is not seen, and at the screen's pace for one second after
    its size or its scale changed (T2470): else it would lie as the old one had it, and could not be called,
    for that many seconds as it needs frames.
  - *From its first picture on:* a surface that is new and keeps no room is away. One that is on the screen as it
    gives its room back stays until the pointer has left it. The session's start waits for its first commit, as
    it does for the room of one that stays.
  - *A screen reader* is told by its program that the dock's items are there and not showing (T2450), finds them
    where they are when it is out, and can press them. Reading there does not bring it.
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
    `apps = yes`, `restores = yes`, `app_menus = yes`, `may_lock = yes`, a `launcher` or an `area`) and cannot hold the compositor:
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
  - The piece with `questions` (one alone; T1734) is told whether it may show a question, says which
    one is up, with its app and the start's activation token, and says the person's answer, which
    counts only after their press on that surface and then makes that token good again. So what it
    can do to the person is to bring one waiting app forward after such a press (`src/questions.rs`).
  - The piece with `banners` (one alone; T2431) has a line of its own each time the key that goes to what
    waits is pressed: `{"waiting":"question"}`, `"banner"` or `"nothing"`.
  - The piece with `memory` (one alone; T1485) is told which of the person's apps are paused as memory
    runs out, and may order that some end or all go on, once for each press on that surface
    (`docs/memory-line.md`). Nothing of it is told behind the lock.
  - Its limit: a piece runs as the person's user, so another process of the same user that can
    inspect it (ptrace, its descriptors under `/proc`) could read the feed through it, as it could
    the piece's display connection. What it tells, the app and title in front, is what a window's
    own bar shows anyway.
- **The system keys** (T555, `src/feed.rs` and `key_input` in `src/keys.rs`) go to a piece whose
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
    (`keys.rs`, `release_decision`); the screen backend's two paths that call it are not.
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
  - While another session is in front the state line of such a piece says `"behind":true` (T2489), so
    that the one that has the media keys pauses what plays (D265). It is not there otherwise: behind
    the person's own lock the music goes on.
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
    never given the keyboard, not counted as seen. It is still told its size and the scale, and it
    gets its frame callbacks, at most one a refresh and only for what it commits. So it can draw what
    changed before the key is pressed. Its program is told which output that is for, by an enter and a
    leave: a screen reader hears that what is in the panel is there and not showing (T2524), and the
    program closes no panel as the main screen goes and another takes its place. Presentation feedback
    is answered `discarded`, and a popup is dismissed at once.
  - It stands in the middle of the display, whatever edges it asks for and whatever the bar keeps, at
    the size it asks for, or the display's where it asks for 0.
  - It is ready when it has a buffer, asks for the keyboard exclusively and is on the top or the
    overlay layer. The shell asks for no keyboard to have it taken away, and for it again when it is
    ready for the next time.
  - It shows the apps, or the list of shortcuts (T741): Command-? opens it with that. While it is open
    each of the two keys goes to its own from the other, and puts its own away. The feed says what it is
    to show (`launcherView`), and the piece draws it and says so. Kept, it is drawn with the apps, so the list
    comes once it is drawn, or 50 ms later as it is; a key pressed meanwhile brings it at once and is
    the panel's. The question mark is found by what the key types, on any layout that has one.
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
  - The piece can say `{"launcher":"open"}` for a press on a button of its own (the dock's; T780): the panel
    opens as at the key. It counts only when the person's last press went to that piece, once for each press,
    by the rule of the order to lock. `"launcherOnPress":true` in its state line says that the word is known.
    While the panel is there, a press on that button is one outside the panel: it closes it, and the piece is
    not told of it.
  - It can also say `{"launcher":"open","opening":3}`, when an app that it started at that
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
  the person's last press, a click or a key: it is good once, for at most 10 s (60 s for an app
  that the press started from the desktop), and only while that press is still the last one. A request that names no such press gets a token that looks the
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
- **A window that its app makes larger or smaller** (T2309, T3070, `src/dialogs.rs`, `window_sized`): a
  dialog keeps its top edge and its horizontal middle, any other window its top left corner. One that was
  whole on its screen is moved only as far as it takes to stay whole; one larger than the screen's usable
  area has its top left corner in it. Nothing moves for a size that the compositor asked for, while the
  person moves or resizes the window, or for a window that the person pushed partly off.
- **Text that the desktop puts in an app's field** (T1922, `src/text_input.rs`;
  [docs/proposals/input-methods.md](docs/proposals/input-methods.md)), for typing Chinese and Korean and for
  the emoji picker: `zwp_text_input_v3` version 2, our own handling and not Smithay's (step `text_input`).
  - It is offered to an app only for a person who has added a typing method, and only if the app's toolkit was
    tried with it (`src/toolkit.rs`, `comes`; step `text_offer`). The desktop's own pieces are offered it always:
    they start before the person's list is read. On a system without sequences of dead keys nobody is offered it,
    for accents would be lost.
  - That is read from the app's process as it connects. The connection waits for it, a second at most.
- **The person's typing methods** (T1922, `src/typing.rs`; the same page, section 3): `"methods"` in
  `~/config/desktop/keyboard.json`, after the account's own layout, which is not said there. Korean and pinyin
  are `[{"typing": "korean"}, {"typing": "pinyin"}]`. An entry that is not known here is passed over.
  What is no list leaves the last one in force. Settings writes it with
  `keyboard.settings` (`desktop/system/README.md`), and has no row for it yet (step `switching`).
  - **Keyboard layouts stand in the same list** (T2485; step `layouts`): `{"layout": "ch", "variant": "fr"}`.
    - A switch gives every app another keymap, with the layout in force. So no app is told which others the person
      has. It is one for the whole desktop, and not one for each window.
    - With a method on the account's own holds. So it does as a screen locks, until the person goes to another
      there: the locked screen says which one the keys have, and has the layouts alone. After a sleep or another
      session, and with the cover on the main screen, which cannot say it, the account's own holds again. Control-Space
      counts there while a password can be typed, on a screen that is lit; the key 한/영 does nothing. After the way
      in, the one before is on again (step `lock_layouts`).
    - They are compiled as the file is read, on that thread. One that is no layout is passed over, with a line in
      the log, and the account's own is not there a second time.
    - With layouts alone in the list no method runs, and no app is offered text input for it.
  - Control-Space and the key 한/영 go to the one used before. With Control held each further press goes on
    through the list. With nothing in it both keys are the app's.
  - fcitx5 runs while there is one in the list, on or not, so a switch waits for nothing, and only while this
    session is in front: as another person's comes, it is ended, and started again as this one is back.
    The method itself stays on. A switch between two methods of fcitx5's does not start it anew.
  - `"isForgettingWords": true` in the same file has what fcitx5 learned removed: it ends (or is killed after
    1 s), its folder of words goes, it starts again, and the compositor takes the word out of the file. That
    and an account's first file are all that the compositor writes there. A file asks once, however often it is read.
  - After three ends within a minute it stays off until the person switches to it again.
  - Nothing is asked in the system's question (`src/questions.rs`), whatever its field says.
  - The menu bar is told of the list, which is on, and why the keys type plain letters all the same, and says
    `{"method":{"typing":"korean"}}` for what the person chooses there (`src/feed.rs`). No app can say it: it is
    heard only on the feed of the one piece whose file gives an `area`, a socket that has no name and that
    the piece is handed at its start. It chooses among the person's own list, and nothing behind the lock.
- **The keys while a typing method is on** (T1922, `src/typing.rs`; the same page, sections 4, 6 and 9). The
  checks have a small one of their own too (`src/small_method.rs`, `test_typing`; step `typing`).
  - It is asked about a key only in a field that is no password's. Keys and buttons that come while a question
    is open wait behind it.
  - A character that it does not take goes to the app as text, and any other key as a key.
  - A key that waited is asked about only in the field that it was typed in, and only for 250 ms. So nothing
    waits for more than twice that for the method, the key that locks included.
  - What comes after a key that went as a key, such as Return, waits until the app has read it, 1 s at the most:
    it is pinged for that. A click, Escape, or a key with Command, Control or Option ends the wait at once, and
    so do another window and the lock. After an app has let the 1 s pass, nothing waits for it until it answers.
    With no method on nothing waits so, but in an app of GTK 4 (below) while the person has a method.
  - The compositor finishes the word itself, as it is shown: before a shortcut, a press of a button, another
    window and the lock, and after 250 ms with no answer. The method is started again after 2 s without one,
    after three late ones in a row, and after one that can't be used.
  - Dead keys and Compose are put together here in such a field (`src/accents.rs`), from the sequences that the
    lock uses. A dead key that waits for its letter is not shown. What becomes of the method does not touch a
    sequence that has begun; a shortcut, a click, another window and the lock end it. So does Escape, which the
    app does not get then.
  - A letter that the system has no sequence for keeps the accents of the dead keys before it, as characters of
    their own (four at most). Any other character comes alone.
  - An app of GTK 4 leaves that to the desktop once it is offered text input. So its keys go this way at any
    time, with no method on too, and in a password's field, where no method is asked. It is told nothing when a
    method is turned on or off. A browser that has GTK 4 for its dialogs is no such app.
- **Pinyin's words** (T1922, `Words` in `src/typing.rs`; the same page, section 7; step `pinyin`).
  - fcitx5 sends them before its answer to the key that changed them. They are a part of that answer, and go
    with the word. They are in no log.
  - Two keys go nowhere: Up at the first word of all, and a letter more than the 50 that a word may have.
  - A sign with more than one form is written as the first of them.
- **The list of words** (T1922, `src/word_list.rs`; step `word_list`) is drawn by the piece of the shell whose
  file has `words = NAMESPACE`: the desktop's program (`desktop/apps/shell-words`). Without one the keys choose
  among the same words, unseen.
  - That piece alone is told, on its feed: `"words":{"n":7,"rows":["你好","你"],"marked":0,"before":false,"after":true}`,
    with `"text"`, what is unfinished, in an app that does not say where its caret is. **It is what the person
    types:** no log has it, here or there.
  - It says `{"words":"drawn","n":7}` once its picture of that is committed. The list is seen from then on. One
    that is not the newest for 150 ms is taken off, as its words are not those that the keys choose.
  - A press on a word is the piece's `{"words":"choose","n":7,"at":2}`, which is asked of the method as the
    key 3. It counts only for the newest list, and only if the person's last press was on it.
  - The compositor says where it stands: 4 below the caret, where the word began; above it where there is no
    room; whole, in the area that windows may use. Where an app does not say its caret, 24 above the bottom of
    its window, in the middle. What counts is the part of the surface that takes the pointer: its shadow is around it.
  - It never has the keyboard. It is never over the locked screen, nor for a password's field, also not one
    that becomes it in the middle of a word.
  - `src/kept.rs` is what it shares with the row of apps: a surface that a piece keeps, off the screen until its
    picture is the newest.
- **fcitx5, which makes Korean and Chinese of the keys** (T1922, `src/engine.rs`; the same page, sections 2, 9
  and 10). The compositor starts it, plays the bus that it looks for on a socket of their own, and ends it.
  - **The line** (`src/engine_line.rs`; step `engine`, with `test/engine-stand-in.py` in its place): only the
    process that was started is heard, which the kernel says of each connection. The socket's file goes once
    both its connections are there. What it says is bounded, and what can't be read ends it.
  - It hears of the keys that it is asked about, of a switch between its methods, and that it is to save what it
    learned, a minute after a word. So it hears of no password, nor of when one was typed. Its output is thrown away, and the log has only why it ended.
  - **Its limits** (`src/engine_limits.rs`): bubblewrap, a list of system calls that it is refused, and bounds
    on its memory and files. It sees the system's files and writes to one folder, `fcitx5` in the person's data
    folder. Where that can't be made it is not started.
  - **Its end:** one that nobody needs any more has its line closed, saves what it learned and ends by itself.
    It is killed after 1 s, and at once if it did something wrong.
  - `test/engine-limits-check.py` tries each limit from inside, and types Korean and pinyin with fcitx5 behind
    them. It needs a machine where a program may make a user namespace, so it is a step of the job with the
    virtual card.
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
    The place there is where the window stands, so that one that had stepped aside as it opened (T2589) comes
    back to the step; the place that is kept for opening it again stays the one without it (T2793).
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
  (`popup_refused`, menus.rs; `popup_parents`).
- A popup's grab (the keyboard and pointer for a menu) needs recent input: the serial of a key or
  button event that this client was sent, among the last 16 and since the keyboard last came to
  it (a client's serials are forgotten when the keyboard focus moves to another client), and the
  client must have the keyboard or the pointer at that moment (one exception, for a bar: "What follows
  it", below). The popup's root must be shown,
  and neither the keyboard nor the pointer grabbed by anything else (a nested menu of the client
  holding the grab is allowed). A refused grab dismisses the popup. When a grabbing popup goes
  (its app closed it, Escape in a menu, or the app went), the keyboard goes in the same turn to
  what is under it, the menu below it or its window (or the layer surface that holds the keyboard
  exclusively, while there is one: `give_keyboard`), and once no grabbing popup is left the
  pointer's grab ends too. A key and a click right after a menu closes then reach the window.
  Smithay's popup grabs, at the pin in `Cargo.toml`, look only at their next key or pointer event,
  so `popup_gone` (menus.rs) moves them at the popup's destruction (T583; `popup_keyboard`). A
  submenu keeps the keyboard's grab whatever serial it grabs with, and the window is told no
  leave or enter as it opens (the order of the grabs in the `grab` handler; docs/upstream.md).
  A button that was down as the grab began is followed as before it until it is let go, or its
  press is ended for the client (a dialog that holds the window, a drag, a move or resize, the
  take-out, the lock), however the menu ends: while nothing of the client is under the pointer, the events go to the surface it
  was pressed on, the release with them, so that a menu pressed open and dragged away hears it let go (`held_menu`).
  A press with the left button on a shell piece's own surface stays with that surface also over the piece's
  popups, as the Mac's does (T3019): the piece follows the press itself, and a menu of the bar, a surface of its
  own, chooses the row the press is let go on (`bar_menus`). An app keeps what xdg-shell has: over its popup,
  the popup hears the pointer and the release, as other toolkits expect.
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
  never to the bar (`keyboard_after_menu`). If no window was active as it opened, none becomes so. What may
  come after it is the next point.
  - **What follows it** (T879, T2389; `follows_menu`, the step `menu_followed`). With its menu closed a
    bar has neither the keyboard nor a serial that opens anything. Two things may come after a menu that
    its app closed all the same, each a popup of the same layer surface: the menu of the next title, and
    a question about what was chosen, as a Wi-Fi network asks for its password. The menu leaves what they
    need (`menu_left`), apart from all other input, for 1 s, and only while the press or the key that was
    the person's last one then still is, and has given nothing else.
    - One popup asks for it, and with that it is gone and the press is spent, given or refused.
    - Only while the pointer is on the bar itself does the press stay, so that the menus of one title
      after another open for it, however long each is open: that is one menu left open by another name.
      It ends with any press or key that goes elsewhere. With the pointer off the bar there is one popup
      more, and that is the last.
    - Refused: under the lock, while an app opens, past a surface that holds the keyboard, once anything
      else has got the keyboard, after a menu that a press outside closed. A window's menu leaves
      nothing, nor does that of a bar that takes the keyboard itself.
    - Why no app can take the keyboard this way: only the shell has layer surfaces, the surface itself
      is what is compared, and the last press is the compositor's own record, not what a client names.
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
  - **But for one copy made just before switching apps** (T2208). An app pressed less than a second
    before Command-Tab may copy once more, for a second at most, though the keyboard has left it,
    until the person presses a key or a button in another app. So Command-C with Command-Tab at its
    heels copies, also in an app that is slow about it. The app that has the keyboard copies
    meanwhile as ever, and the last copy stands.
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
- **Which copy of an app a window is of** (`src/awake.rs`, `copy_unit`): the unit that its program
  connected from, and that unit's start as it was then. An app of X11 has its windows from its X server,
  which runs in a unit of its own (`rouge-x11@K.service`,
  [os/docs/x11-apps.md](../../os/docs/x11-apps.md)): for a connection from that unit that also came through
  Flatpak's security context of the same start, the copy is the app's scope, `app-flatpak-K.scope`.
  A window's title, class or X11 properties count for nothing. Task Manager's order to quit
  (`rouge_quit_v1`, `src/quit_orders.rs`, T1151), game mode and the paused apps all go by it. Whether such
  a window answers is its X server's word, not its app's.
- Paused apps (`src/paused.rs`, T1485; step `paused`): when memory runs out the base's guard
  (`os/memory-guard`) freezes the person's apps, and they read nothing until they go on. The guard
  tells the compositor which units those are.
  - While its unit is on that list an app is sent nothing that it did not ask for, so it is not
    disconnected however long it stands. It has neither the pointer nor the keyboard; a window's
    size, a word to close and its scale wait, and each goes once, as it is by then, as the app goes
    on. In the check, after some 600 acts of the person's, that is 11 events. It is not called hung.
  - Its last picture stays, and its windows are moved, put away and laid out as any. An X11 app whose
    scope is paused stands the same, though its X server runs on.
  - It is told of a release where a button was down, and of what the library sends every client
    by itself: that a screen changed, came or went, or that a window is on another screen. Some
    430 screens that come and go would fill its store.
  - What it copied is an empty answer for the others until it goes on. The compositor keeps no
    copy of its own.
  - The guard's line is bounded: a message of 1 MiB, of it 512 units with names of 255 bytes. Its
    end means that nothing is paused. It is opened again after 1 s, then more slowly, or as the
    socket is made; a system with no such socket has no guard.
  - The question to the person is one piece's of the shell. While it is seen, all else is under a
    plain color and takes no press. A program that does not draw what it is told for 20 s is ended,
    and the question comes back with the next one.
- Floods. A client that never reads is disconnected when its store is full, and its windows go in
  the same turn of the loop. What is kept for it:
  the store, 32 KiB at most, and the kernel's buffer (about 210 KiB as the kernel counts it); for
  an app's 512 connections, 16 MiB of store. Commits to surfaces that are not shown draw
  nothing, and a frame with nothing to draw is paced at the output's rate. What an app may have at
  once is bounded too (below, "What an app may have"). A window's subsurfaces cost linear work a frame
  (T377, T563: 2,000 opaque ones stacked over a rounded corner draw within twice the time of the
  same in the middle of the window; one wholly behind an opaque one of its window is left out of
  the scene). Each commit walks the windows' list and the popups' list, which that bounds.
  - The lists a surface sends are bounded, and the lists an app's surfaces send are bounded
    together (`src/damage.rs`).
  - The list of types a copy or a drag announces is bounded: the first 256, and of those as many as
    come to 16 KiB with their names (`src/copied.rs`, T1008; step `copied_types`). It still pastes.
    The longest lists found in real apps are 30 types and 1,076 bytes.
- **What an app may have** at once (T109, `src/shares.rs`; step `shares`). The limits are of an app: of all its
  processes, connections and sandboxes together, as its connections are counted. All X11 programs come through
  one, and count as one. The desktop's own pieces have none.

  | What | At most | The most that was counted |
  | --- | --- | --- |
  | Windows, with menus and the like | 512 | 14 (LibreOffice, 12 documents) |
  | Surfaces | 2,048 | 133 (the same) |
  | Objects of any kind | 16,384 | 233 (the same) |
  | Commits that wait for another | 4,096 | 3 (Firefox) |
  | Rectangles of a region; of all its regions | 4,096; 262,144 | 9 (Firefox) |
  | Pictures in shared memory | 2 GiB, or a quarter of the computer's memory | 77 MB (Firefox, LibreOffice) |

  - Counted on 2026-12-28 on a screen of 1600 by 1000: Firefox and Chromium with 60 tabs in 8 windows,
    LibreOffice with 12 documents, Kate and GNOME's text editor with 12 files. `{"cmd":"shares"}` says it of
    any session.
  - Past a limit the app is ended with the protocol's error, which names it, and one line in the log says who
    and why. A region's rectangles are the exception: the ones past the limit are not taken, and nobody is ended.
  - **All together.** Where the compositor's own memory comes to more than half of the computer's, or 8 GiB,
    the app that made it grow is ended, and that is looked at again after 2 s. It is the one that grew most
    since that memory was last under half of the mark, at once or slowly, by an eighth of the mark or more. An
    app that has what it had then is never ended for it, however much that is. Where none grew so, the log says
    once that it is no app's doing.
- **Each app has its turn** (T109, `CLIENTS_TURN` in `src/main.rs`; step `turns`). One client's socket is read
  once, some 4 KB, then the next one's that waits, and after 4 ms what is left waits until input, drawing and
  the heartbeat had theirs. The reading itself is the library's, which is in the tree for this with one change
  (`crates/wayland-backend/NOTICE`; `test/crate-check.py` holds it to its release).
- **Nobody is waited for who should take the log** (`src/lines.rs`; step `turns`). A line that there is no room
  for is left out, and a later one says how many were.
- **The numbers of an app's places and rectangles** (a menu's place, a part's, a window's edges and its least and
  largest size, the size a picture is shown at and how far it moves, damage, regions) are cut to 16 million on
  each side of the origin as they come in (`src/numbers.rs`; step `shares`).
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
  its kind's bound (a shadow 512x512 pixels, a title 2048x128, others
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
    then the focused window's and its popups', then the others front to back, and the title bars
    the compositor draws last of all (T828). Admitted while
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
- **A blur that follows what is painted** (T2491, `set_tint`; for the two outside readers). The request is
  refused to every client but the shell's processes, which the compositor starts itself (`is_shell`). The
  opacity is one number from 0 (none) to 255, and any other is refused. What it reads is the client's own
  surface, in the compositor alone.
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
    at once. On pixman the pictures of those that come and go hold 4 million pixels between them (16 MB), so
    that a frame has the time to draw them. One of a larger window is at half its size and holds a quarter
    of its pixels; it is made a band of a million pixels at a time, so it is never whole in memory. A frame
    still draws it as large as it is, so there is one such at a time: a second one comes or goes at once.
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
`window_modifiers` in `src/pointer.rs`). Such a press goes to no client: it runs the way out, then
moves the window under the pointer, or resizes it from an edge within 8 points (`EDGE_BAND`) if it
was `Normal`. It exists only because the rule that an app can never trap the person needs a way
out; when the reserved key comes, it calls `take_out` and this gesture is removed. The checks use
it (`mod_drag`), and docs/window-frames.md describes it as interim.

## Not in it yet

A picture for each screen or for light and dark; panels; animations; the shape protocol (a window's own radius); several outputs; hot-plug;
Xwayland; the lock's program; screen capture protocols; input injection; the pointer path of T106;
the reserved action of T107; a server frame's hover look; a fade from the start-up
picture; a configuration file for the shell's processes; the rule for a new window without an
activation token (designed in `docs/activation.md`, T511); a BuildStream element.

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
--wallpaper gradient|none         what is behind everything (default gradient: the person's picture, and
                                  the gradient without one; none: a plain color)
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
| `ROUGE_VOICE_SOCKET` | The voice's socket on the installer's stick, which has no person's service manager. Read in the setup's session alone |
| `ROUGE_READER_SOCKET` | The screen reader's socket on the installer's stick: connected while the reader is wanted. Read with `ROUGE_SETUP=stick` in the setup's session alone |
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

Logs go to stderr (the journal under systemd), which nobody waits for (`src/lines.rs`). The filter is `ROUGE_COMPOSITOR_LOG`, by default
`warn,rouge_compositor=info`. Whatever it says, the libraries' modules that handle keys (Smithay's
keyboard input, xkbcommon) write nothing below a warning (`log_to` in `src/main.rs`). `STATE_DIRECTORY`, one folder by its whole path, is where the windows' places
are kept, if whoever starts the compositor sets it. Else, in a session (`NOTIFY_SOCKET`), they are in its own,
`$XDG_STATE_HOME/rouge-compositor` or `~/.local/state/rouge-compositor`, made with the rights 0700. One that is
there with other rights, of another owner, or as a link, is not used: a line in the log, and no places are kept.
Nested and headless, nothing is kept without `STATE_DIRECTORY`. `ROUGE_COMPOSITOR_RENDERER=gles|pixman`
overrides the renderer's choice (a drop-in's `Environment=`); the session never sets it.

### On a TEST machine

`os/tools/desktop-loop` puts builds of the desktop's programs on a running Mac VM of the TEST image and
restarts `dev`'s session with them, with no image built. It is a trial on your own machine, not a check.

```sh
os/tools/mac-vm make RUN_ID && os/tools/mac-vm start   # once (os/docs/mac-vm.md)
os/tools/desktop-loop --branch kit/NAME                # what CI kept of the branch, and shell and lock of that commit
os/tools/desktop-loop --checkout DIR                   # shell and lock built from DIR as it is, unpushed work too
os/tools/desktop-loop --checkout DIR --app task-manager  # and another app of the image; --app may be repeated
os/tools/desktop-loop --run RUN_ID                     # or a `desktop` or `kit` run's (give --run twice for both)
os/tools/desktop-loop PATH...                          # or local ones, together
os/tools/desktop-loop --undo                           # the image's again; a restart does it too
```

| Program | Local PATH, by its name | CI keeps it as |
| --- | --- | --- |
| the compositor | `rouge-compositor` | `desktop-bin-arm64`, 3 days |
| the system helper | `kit-system` | `kit-bin-ARM64`, 7 days |
| the framework's native module | `kit_node_host.node` | `kit-bin-ARM64`, 7 days |
| the menus reader | `rouge-menus` | `kit-bin-ARM64`, 7 days |
| the menu bar, Dock, launcher and the rest | `desktop/apps/shell`, built | not kept: built here |
| the lock's program | `desktop/apps/lock`, built | not kept: built here |

- It says `UP` and exits 0 when each program given runs from that very file, still running 5 s after it was seen, and
  the session did not restart. Otherwise it shows the journal, puts everything of the image back and exits 1.
  `rouge-menus` starts only for a focused window with menus: until then it says `IN PLACE, NOT JUDGED` of it.
  The helper is several processes: one that fails to start while the others run is not seen.
  A step that fails between stopping the session and starting it starts the image's own again.
- The shell and lock load the native module at start, so with it they must come up and stay, given or not; an app
  opened later loads it too. CI builds it with the behaviour checks' `test-hooks` feature, which the image's has
  not: a trial's module, not the one that ships. A Flatpak app has the framework extension's copy, not this one.
- `--checkout` with `--branch` or `--run` takes the compositor, helper and module from there and the apps from DIR.
- An app is built on the Mac with `node`, as its image element builds it, with no install step: a checkout with
  no `node_modules` borrows a clone of the main checkout's for the build. A build that fails (a new string with
  no translation fails it) leaves the machine as it was. A build runs that code on your Mac: `--branch` fetches
  only this repository's own branches; give `--checkout` only a folder you trust.
- `--app NAME` is an app in `apps/` or `desktop/apps/` that the image has. One that nothing has opened yet is
  `IN PLACE, NOT JUDGED`, and the tool says how to open it.
- A branch that changes apps alone has no `kit-bin-ARM64`: `--branch` builds the apps of its newest commit and
  the image's helper and module stay. For that branch's, the `plan` job's summary names the matching `main` runs
  (`kit/docs/ci.md`, "A change to our apps alone"); give one with `--run` beside `--checkout`.
- What is not given is the image's. Each use starts from the image again, so give all you want in one command.
- What passes between the programs changes together: give the ones of one commit. A helper of another commit
  or module than the apps is told of. `kit-artwork` and the picture helper are not replaced.
- A local program is aarch64 Linux, with libraries no newer than the image's (above); the compositor built with
  `--features test-hooks` for the control socket.
- The compositor runs from `/run/desktop-loop/`. The others are mounted read-only over the image's own paths,
  so their user and sandbox are the image's. An app already open keeps the helper it started with.
- With 2048 MB and the windows the session opens, the "Out of Memory" window may come up; the VM's default
  is 4096.
- Measured on 2026-12-29 (2048 MB VM): compositor, helper and menus reader of a branch, about 30 s from the
  command to `UP`, half of it the download; the helper and both apps from local files, 11 s; `--undo` 4 s. One
  that cannot work takes about 80 s to be refused: 60 of them are the wait for it to start. An app builds in
  about 1 s; `--checkout` to `UP` took 15 s, `--branch` with everything 42 s.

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

### The recording dot

The shell shows that a program records as an orange item in its bar, and where that bar is not seen,
as a small dot in a surface of the overlay layer named `recording-dot` (T110): its namespace is that
name, or ends in it after the app's id (`com.rougeos.Shell.recording-dot`). The
compositor draws that surface only on a screen whose front window is full screen, so that the dot
goes and the bar's sign is seen in one frame: the shell is told nothing about full screen, and a
program that draws the dot learns no app's name by it. Another surface of that name is drawn no
differently. It takes no press.

While Personal setup covers the desktop (and fades out over it) the bar is not seen, so the dot is drawn over it on its
screen.

## Check

`test/headless-check.py` checks it without a screen; what it checks, step by step, and the checks
run by hand are in [docs/check.md](docs/check.md). A new step is a file of its own in `test/steps/`
(the head of the check says what it holds).
