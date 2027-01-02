//! A Wayland client driven line by line from stdin, for the compositor's
//! protocol checks (test/headless-check.py). Each command answers one line on
//! stdout. It holds at most one toplevel and one popup, and named layer
//! surfaces. With `--connect PATH` it reads its commands from, and answers
//! on, a Unix socket instead: so it can run as one of the compositor's shell
//! processes (`--shell`), whose standard streams are the compositor's.
//!
//!   toplevel W H RRGGBB [maximized] [feedback] [nobuffer]
//!                                                map a window (nobuffer: configure only; feedback: ask
//!                                                presentation feedback for its first frame)
//!   toplevel ... app=ID                          its app id
//!   unmap [popup]                                commit a null buffer (popup: and destroy its popup, in one
//!                                                batch)
//!   remap                                        map it again (initial commit, configure, buffer)
//!   maximize                                     set_maximized; answers "configures N"
//!   decoration                                   set_mode(client_side); answers "configures N decorations M"
//!   decoration server                            the same, set_mode(server_side)
//!   decoration either                            the same, unset_mode
//!   shape radius R | drag X Y W H [X Y W H ...] | drag-many N | drag-none | controls X Y | appearance N |
//!     disable N | mark N                         (its raw bits: 1 close, 2 minimize; the window's own
//!                                                mark: 0 none, 1 not answering)
//!                                                rouge_window_shape_v1 (the object made on first use;
//!                                                nothing is committed); answers "ok", or "dead ..." when
//!                                                the compositor closed the connection
//!   shape commit | second | destroy | flood N    commit the surface; a second shape object; destroy it;
//!                                                N set_corner_radius(N % 33) without a commit
//!   fullscreen on|off                            set_fullscreen / unset_fullscreen; answers "configures N"
//!   minimize                                     set_minimized
//!   can-minimize                                 "can C": whether the last wm_capabilities had it
//!   states                                       the last configure: "states max M full F size W H"
//!   resizing                                     "resizing R": whether the last toplevel configure said so
//!   suspended                                    "suspended S": the same of that state
//!   layers-closed                                "closed N": the layer surfaces told `closed`
//!   buffer W H                                   commit a buffer of this size, whatever was configured
//!   repaint argb|xrgb AARRGGBB                   commit a buffer of the window's own size in that format, every
//!                                                pixel this word as it is (argb: premultiplied by the caller)
//!   bands H RRGGBB RRGGBB Y N                    commit a picture whose first H rows are the first color and
//!                                                the rest the second, saying that N rows from Y on are new
//!   bands-for MS H RRGGBB RRGGBB RRGGBB          for MS ms the same every 20 ms or so, all of it new, its
//!                                                first rows in the first two colors in turn: "done N"
//!   cursor RGB                                   a 16x16 cursor of that color, set at each pointer enter
//!   toplevel ... fullscreen                      set_fullscreen before the first commit
//!   toplevel ... server                          ask for a server frame before the first commit
//!   toplevel ... either                          make the decoration object then, and name no mode
//!   extra N W H RRGGBB [newbind] [child] [app=ID] [token=T] N more windows on this connection, mapped (token=:
//!                                                the first shows that activation token before its buffer)
//!                                                (newbind:
//!                                                on a second xdg_wm_base; child: the window is their
//!                                                parent); answers "extras N"
//!   toplevel ... bounds                          its first size within the configure's bounds, if no size
//!   toplevel ... within                          at each `frame` with no size configured, shrunk into the
//!                                                last bounds (as a toolkit that keeps within them)
//!   toplevel ... min=WxH                         set_min_size before the first commit; a size of its own
//!                                                choice (`bounds`, `within`) is never below it, one it is
//!                                                asked for is taken as it is (as our apps do)
//!   popup-at X Y W H RRGGBB [grab SERIAL]        `popup` moved by (X, Y) (xdg_positioner.set_offset)
//!   popup-up W H RRGGBB                          a popup above the window's point (10, 0), growing up,
//!                                                that may only slide to stay in view (a menu over a
//!                                                window's top edge); answers "ok X Y", where the
//!                                                compositor put it in the window's coordinates
//!   move-serial N                                xdg_toplevel.move with that serial
//!   kfocus                                       where the keyboard is: "kfocus main|popup|submenu|other|none"
//!   keys-on                                      where each key pressed since the last `keys-on` came:
//!                                                "keys-on main,popup,..." (`kfocus`'s names; "-": none)
//!   kevents                                      the keyboard's enters and leaves since the last `kevents`:
//!                                                "kevents leave:popup,enter:submenu" (`kfocus`'s names)
//!   decoration-toggle N                          N decoration set_mode requests, server and client in
//!                                                turn, no commit: "configures C"
//!   drag [SERIAL] [popup] [nosource]             wl_data_device.start_drag from the window (`popup`:
//!                                                from the open popup) with the last press's serial;
//!                                                `nosource`: a drag within the app; "ok"
//!                                                `files`: it offers text/uri-list first; `move`: a copy or a move;
//!                                                `move-only`: a move and no copy
//!   asks N TYPE [copy]                           asks N times for TYPE of what is dragged over it (`copy`:
//!                                                of what is copied), and keeps the pipes: "asked"
//!   answers                                      "waiting W empty E given G": those of `asks` that are
//!                                                not answered, closed with nothing, and answered; and
//!                                                forgets all but those that wait
//!   finish [left]                                wl_data_offer.finish on the drag over it (`left`: on the one
//!                                                before): "ok"
//!   decline                                      the offer of the drag over it destroyed, finished or not: "ok"
//!   finished                                     "finished N": how often it was told that a drag of its is over
//!   drag-destroy                                 the data source of the last `drag` destroyed: "ok"
//!   forget                                       closes its end of every pipe `asks` keeps: "ok"
//!   sent                                         "sent N": how often it was asked for what it drags or copied
//!   actions                                      "actions N": what the source of the last drag over it
//!                                                allows, as wl_data_offer.source_actions says it
//!   copy-files TEXT                              as `copy`, with text/uri-list before text/plain
//!   drag-cancelled                               "cancelled N": the drags and copies cancelled so far
//!   drag-left                                    "left N": the drags that left a window of ours
//!   drop-main                                    destroy the window and its xdg_wm_base (the
//!                                                `extra ... newbind` windows stay)
//!   rebind N                                     bind xdg_wm_base N times more, then destroy every bind but
//!                                                the last, which new windows are made on ("extra ... newbind"
//!                                                apart)
//!   app-id ID                                    set_app_id on the window
//!   nopong on|off                                stop (or go on) answering pings, even while reading
//!   pong-delay MS                                answer each ping MS after it came (0: at once)
//!   input-empty                                  an empty input region on the toplevel's surface
//!   noack on|off                                 stop (or go on) acknowledging configures
//!   ack-last                                     acknowledge the last configure once: the configures that follow
//!   toggle-maximize N                            N requests, maximize and unmaximize in turn, then the configures that came
//!   geometry X Y W H                             set_window_geometry and commit; "ok" or "dead ..."
//!   subsurface X Y W H / subsurface-size W H     a desynchronized child; its new size, its commit only
//!   child-frames K MS / child-hide K             of `subsurfaces`, the K-th: frame callbacks asked one after
//!   / child-claim K W H AARRGGBB                 the other for MS, "done N"; its picture taken away; drawn
//!                                                again and said to be opaque, whatever its color is
//!   retoplevel [mapped]                          a new xdg_toplevel on the same surface, mapped (mapped:
//!                                                the old one destroyed while still shown)
//!   (a color of eight hex digits, AARRGGBB with AA not 0: a translucent ARGB buffer; 01RRGGBB:
//!   a busy opaque picture around that color, bands of hue, checks and lines; 02000000: flat
//!   blocks of six colors, 80 pixels a side, that a page of the framework can draw the same: the
//!   material's comparison with the framework's own, test/material-look.py --match)
//!   shape drag ... sub X Y W H ...               rectangles to subtract after `sub`
//!   shape destroy-toplevel                       destroy the xdg_toplevel, keeping the surface
//!   kde-decoration server|client                 KDE's server-decoration protocol: request_mode; answers
//!                                                "configures N modes M"
//!   asks xdg|kde server|client|nothing           the same by either protocol with no commit, as of a
//!                                                hidden window; `nothing`: its object goes
//!   popup W H RRGGBB [grab SERIAL] [fractional]  a popup at (10, 10) of the window, with a
//!                                                grab: answers "ok done D" (D: popup_done seen);
//!                                                fractional: with a wp_fractional_scale_v1 object
//!   popup ... [later] [of=NAME]                  `later`: asked for and configured, no picture yet
//!                                                (`popup-redraw`); `of=`: out of that window (`d open`)
//!   popup-redraw W H RRGGBB [pending]            the popup drawn again; `pending`: not committed
//!   popup-told                                   "fractional F": the fractional scale (120ths) last
//!                                                told to the popup (0: none, or no such object)
//!   popup-destroy                                destroy it
//!   popup-exit HOW [submenu]                     rouge_popup_exit_v1 for it, or for its submenu: none,
//!                                                standard or fade, or a number the protocol has not
//!   popup-finish [submenu]                       rouge_popup_exit_v1's finish for it, or for its submenu
//!   popup-flood N W H RRGGBB                     N popups side by side, each asking for the standard
//!                                                exit, shown, then all destroyed in one batch
//!   popup-parents HOW                            popups asked for with these parents, in one batch, none shown:
//!                                                "ok" or "dead ..."; every one destroyed after. own: the
//!                                                popup's own xdg_surface; round: P2 from P1, P1 gone, and P1's
//!                                                xdg_surface given a popup from P2; again: the same from the
//!                                                window; twice: two popups of one xdg_surface; no-role: an
//!                                                xdg_surface with none; a number: as many, each from the last
//!   surface-parents HOW N                        N subsurfaces, each the last one's child, the first the
//!                                                window's; "ok" or "dead ..."; every one destroyed after. down:
//!                                                given their parents from the window down; up: from the last up,
//!                                                the window's last; joined: half of them down, the rest up, and
//!                                                then those put below the first half
//!   popup-hide                                   hide it as Chromium and GTK 4 do: the xdg_popup and its
//!                                                xdg_surface destroyed, then no buffer attached to the bare
//!                                                surface and a commit; the surface is kept (T683)
//!   popup-blink N                                on the kept surface, N times: a popup, committed with no
//!                                                buffer, and hidden once it is configured
//!   popup-over W H RRGGBB [grab SERIAL]          `popup` on the kept surface; with a popup still open, that
//!                                                one hidden and the new one asked for in one batch
//!   popup-of NAME X W H RRGGBB [grab SERIAL]     `popup` out of the layer surface NAME, a bar 28 points tall
//!                                                at the top: under it, its left edge at X; with a popup
//!                                                still open, that one destroyed and this one asked for in
//!                                                one batch (from one title of a bar to the next)
//!   submenu-destroy                              destroy only its submenu (Escape in a submenu)
//!   submenu W H RRGGBB grab SERIAL               a popup of the popup, with a grab: "ok done D"
//!   submenu-make W H                             the same asked for, with no grab and no commit yet
//!   submenu-made W H RRGGBB grab SERIAL          its grab and its first commit
//!   subsub W H RRGGBB grab SERIAL                `submenu` of the submenu
//!   popup-sub W H RRGGBB                         a subsurface of the popup, its picture committed, the
//!                                                popup not
//!   popup-ack                                    the last configure acknowledged and the popup
//!                                                committed (`noack`)
//!   popup-done                                   "done D configures C": popup_done and the popup's
//!                                                configures seen since the start
//!   popup-xy                                     where the last popup configure put it: "X Y"
//!   popup-reposition N                           N xdg_popup.reposition requests: "configures C", the
//!                                                popup's configures that came (none acknowledged while
//!                                                noack is on)
//!   move / resize EDGES                          xdg_toplevel.move or .resize (EDGES as xdg-shell's
//!                                                number) with the last button serial; "ok"
//!   feedback MS                                  wait for presentation feedback: "presented P discarded D"
//!   frame MS                                     a frame callback on a new commit (drawn again at the
//!                                                last configure's size if it changed): "done N"
//!   cursor-shape NAME                            a standard cursor by its CSS name (cursor-shape-v1), now and
//!                                                at each pointer enter
//!   order                                        "order E1 E2 ...": the press, release, keyboard enter and
//!                                                leave, and activated changes since the last `order`, in
//!                                                the order they came ("-": none)
//!   pointer                                      "enter E buttons B at X Y" seen so far (X Y: the last
//!                                                enter or motion, surface-local)
//!   pointer exact                                "X Y": the same place, not rounded
//!   leaves                                       "leaves L": pointer leaves seen so far
//!   first-configure                              how many ms the last window mapped waited for its first
//!                                                configure
//!   heard                                        "M P PX PY X Y K S D DX DY": the pointer's motions, its
//!                                                presses and where the last was, where it is now, keys
//!                                                pressed, scroll stops, drops and where the last was
//!   accept                                       take a drag that comes over (with `clipboard`)
//!   pointer-more                                 a second wl_pointer
//!   scrolled                                     "axis H V stops S discrete DH DV sources A,B": the
//!                                                (with PROBE_V120, the seat is bound at 8, and the
//!                                                wheel's angle sent follows as " v120 H V")
//!                                                scroll received since the start or the last
//!                                                scrolled-reset (axis values summed; "-": no source)
//!   scrolled-units                               "units H V": of the same scroll, what wxWidgets counts:
//!                                                whole 120ths of a wheel's click, 12 a point, what is
//!                                                left of one dropped at each event
//!   scrolled-reset                               the scroll received forgotten; "ok"
//!   log FILE / log-stop                          the probe log (T478, desktop/touchpad/docs/probe-log.md):
//!                                                every pointer event from now written to FILE, a line each
//!                                                as it is read (after a roundtrip: nothing sent before it);
//!                                                log-stop reads all that was sent before it and closes it
//!                                                `log FILE all`: the keyboard's coming and going, its keys, each
//!                                                offer of what is copied and the pointer's leaving too (T1683)
//!   hold                                         a pointer-gestures hold object on the pointer (T449),
//!                                                once (asked again, the same one): "ok", or "no gestures"
//!                                                when none is offered
//!   held                                         "begins B ends E cancelled C fingers F open O wrong W":
//!                                                the holds seen since `hold` (F: the last begin's fingers,
//!                                                0 none; O: 1 while a begin has had no end; W: begins
//!                                                while one was open and ends with none open)
//!   pinch                                        a pinch object (T1025), as `hold`'s
//!   pinched                                      "begins B changes N ends E cancelled C fingers F scale S
//!                                                turn T travel X Y open O wrong W": the pinches seen
//!                                                since `pinch` (S: the last change's scale; T and X Y: the
//!                                                turns and the travel of the last pinch summed; O and W as
//!                                                for `held`, a change with none open counts as wrong)
//!   configures                                   "configures N": the toplevel's configures seen in all
//!   serial                                       "serial N": the last button or key event's serial
//!                                                (`popup ... grab last` uses it)
//!   layer NAME LAYER W H RRGGBB (NAME is the namespace) [anchor=tblr] [exclusive=N] [margin=N|T,R,B,L] [keyboard=none|ondemand|exclusive] [first] [zone-later=MS] [screen=N] [argb] [opaque]
//!                                                (zone-later: the first commit without the zone, which comes MS after the configure with the buffer, as kit's does)
//!                                                (argb: its picture has an alpha channel, all opaque; opaque: it says so)
//!                                                a layer surface (background, bottom, top, overlay);
//!                                                answers "configured W H"; first: its first buffer's
//!                                                commit asks a frame callback and presentation feedback
//!   layer-anchor NAME tblr                       its anchors changed, committed
//!   layer-commit NAME [damage]                   commit it again asking both, with or without damage
//!   layer-first MS D N                           wait until D frame callbacks and N feedbacks have come in
//!                                                all: "done D presented P discarded X after A B" (A, B: ms
//!                                                from the last layer commit to the last of each, or -1)
//!   layer-zone NAME N                            its exclusive zone set to N, committed
//!   layer-keyboard NAME none|ondemand|exclusive  which keyboard it asks for, committed
//!   layer-ask NAME [W H]                         that size asked for, or nothing new, committed with no buffer:
//!                                                "configured W H", or "none" in 300 ms
//!   layer-draw NAME W H RRGGBB [argb] [opaque]   a new picture, and that size asked for with it; a frame callback
//!   layer-level NAME LAYER                       moved to another layer, committed
//!   layer-unmap NAME                             its picture taken away: "configured" if that is answered with one, "none"
//!   layer-map NAME W H RRGGBB [argb] [opaque]    shown again, as a new one: "configured W H", or "none" in 2 s
//!   popup-ask NAME [under]                       a popup of it asked for: "done N configured B", and destroyed
//!                                                (under: and one of that popup)
//!   layer-input NAME X Y W H                     its input region, committed
//!   output-told                                  "enter N leave N": how often its surfaces were told of an output
//!   outlive                                      the process ends with code 1; a child of its goes on with its connections
//!   layer-frames NAME MS [W H RRGGBB]            committed again with a frame callback each time the last one is
//!                                                done, for MS ms: "done N" (with nothing drawn anew; or every
//!                                                other time with a picture of that)
//!   layer-destroy NAME [menu]                    destroy it (menu: the open popup first, in one batch)
//!   keys                                         "keys K enter E releases R": key presses, keyboard enters and key releases seen
//!   mods                                         "mods M": the modifiers held, as the keyboard last told (1: Shift)
//!   keylog                                       "keylog K+M K-M ...": each key press and release since the last
//!                                                `keylog`, as evdev code and the modifiers told before it
//!   syms                                         "syms NAME@LAYOUT ...": the sign of each key press since the last
//!                                                `syms`, by the keymap and the modifiers as then told, and the layout
//!   groups                                       "groups NAME|NAME on G": the layouts in its keymap, and which
//!                                                of them it was told to type with, from 0
//!   typed                                        "keymaps N locked L typed TEXT name NAME": the keymaps it was
//!                                                given and the layout it types with, the locked modifiers as last
//!                                                told (2: Caps Lock), and what its key presses wrote by that
//!                                                keymap since the last `typed` ("-": nothing)
//!   pings                                        "pings N closes C": pings and close requests seen
//!   words                                        "words W before C": closes_for_quit heard, and the closes
//!                                                that one came just before (T3032)
//!   shape ear                                    the shape object and nothing said through it
//!   freeze / thaw                                stop reading the Wayland connection (a client that
//!                                                has stopped answering) / read it again
//!   pid                                          "pid N"
//!   feed                                         the focused window's feed (ROUGE_SHELL_FEED), read now:
//!                                                {"lines":[...],"partial":N,"eof":B}, every line so far;
//!                                                "feed none" without the variable. The same for the locked
//!                                                screen's line (ROUGE_SHELL_LOCK), and `feed-write`
//!   feed-write [HEX]                             a write to the feed, of these bytes (a line with an x if
//!                                                not said): "wrote" or "refused KIND"
//!   title TEXT                                   the window's title set
//!   title-flood N LEN                            N titles of LEN characters set in a row
//!   title-hex HEX                                the title set to these UTF-8 bytes (any character)
//!   title-each N LEN                             N titles of LEN characters, a roundtrip after each
//!   title-for MS LEN                             for MS ms, titles of LEN characters (a count, then
//!                                                U+1D54F, four bytes each), a roundtrip after each:
//!                                                "ok K", K the titles set
//!   exit N REASON                                REASON on standard error, then exit with status N
//!   has GLOBAL                                   "yes" or "no": whether the global is offered
//!   number GLOBAL                                the global's number, 0 when it is not offered
//!   idle-ask NAME MS [input]                     ext_idle_notify_v1 (T764): a notice after MS with nobody at
//!                                                the machine (input: counting input alone); the manager is
//!                                                destroyed at once, the notice outlives it
//!   idle-told NAME                               what it was told, with the ms since it was asked for:
//!                                                "idled 412 resumed 640 ..." ("-": nothing)
//!   idle-drop NAME                               the notice destroyed
//!   keep-awake on|off                            zwp_idle_inhibit_manager_v1 on the window's surface: one
//!                                                more object; every one destroyed
//!   keep-awake many N                            N more surfaces that ask, never shown
//!   keep-awake drop N                            the Nth object of those there are, from 0, destroyed
//!   awake-ask ID [N]                             rouge_awake_v1: N more objects (1 if not said) that say
//!                                                this app asks
//!   awake-ask-drop N                             the Nth of them there is, from 0, destroyed
//!   press-ask ID                                 rouge_press_v1: "pressed TOKEN" or "not"
//!   press-goes-to TOKEN ID                       rouge_press_v1: goes_to
//!   parent-ask ID [PID] | parent-drop            rouge_parent_v1: "parent HANDLE" or "none", the answer's
//!                                                object kept; every one destroyed
//!   toplevel ... menus=SERVICE,PATH              the address of its menus, given before it is a window
//!   app-menus give SERVICE PATH [extra]          org_kde_kwin_appmenu: one more object that gives the
//!                                                window's surface this address (extra: the newest of the
//!                                                extra windows')
//!   app-menus set N SERVICE PATH | drop N        the Nth object there is, from 0: another address; its release
//!   material state                               rouge_material_v1's manager bound (once): "drawn D", the
//!                                                last state told (or "drawn none")
//!   material version N                           bind the manager up to version N from here on (1 if not said)
//!   material win|popup|layer:NAME fill RRGGBBAA  set_fill (version 2; nothing committed)
//!   material win|popup|layer:NAME fill-flood N   N set_fill of as many colors, no commit
//!   material win|popup|layer:NAME tint N         set_tint (version 3, the shell's alone; nothing committed)
//!   material win|popup rects X Y W H R [...]     set_rects on the surface's material object (made on first
//!                                                use; nothing committed): "ok" or "dead ..."
//!   pictures LAYER places N...                   rouge_window_pictures_v1's set_places on that layer surface, with
//!                                                these int32 as they are, thirteen a place (nothing committed)
//!   pictures LAYER commit | second | destroy | gone
//!                                                commit the surface; a second object for it; destroy the
//!                                                object; the surface destroyed, then a set_places
//!   material win|popup ints N...                 set_rects with these int32 as they are (not whole rects)
//!   material win|popup none | commit | second | destroy | flood N | gone
//!                                                an empty set; commit the surface; a second object for it;
//!                                                destroy it; N set_rects of one rectangle, no commit;
//!                                                (win) the window's surface destroyed, then a set_rects
//!   toplevel ... whole | fractional              draw at the scale the compositor tells (scale.rs): whole,
//!                                                at wl_surface.preferred_buffer_scale (set_buffer_scale);
//!                                                fractional, at wp_fractional_scale_v1's (a buffer of
//!                                                round(size x scale), wp_viewporter to the size). Either
//!                                                draws a pattern, not a color: the pixel at (x, y) of the
//!                                                buffer is (x & 255, y & 255, RR), so that a picture shows
//!                                                whether it is shown one for one. Without either, the
//!                                                window draws at 1 whatever it is told (`pattern`: the
//!                                                same pattern, at 1).
//!   card                                        the card opened for drawing (probe/card.rs): "ok
//!                                                WHAT" or "error WHY"
//!   draws FRAMES LOG                             the window drawn on the card FRAMES times, each on the
//!                                                last one's callback; a line a frame to LOG
//!   scale-told                                   "buffer B fractional F": the last preferred buffer scale
//!                                                and fractional scale (in 120ths) told, 0 when none came
//!   scale-heard                                  the same without asking the compositor anything: what has come by
//!                                                itself, also while the compositor's loop is held (T830)
//!   redraw                                       draw the window again at its size and the scale told now
//!   layer NAME LAYER W H RRGGBB fractional       drawn as a `fractional` window is: a pattern at the
//!                                                scale told to the surface, through a viewport
//!   layer-size                                   "size W H": the last layer surface configure's size
//!   layers-told                                  "told N": how many of them came since the last `layers-told`
//!   buffer-scale N                               set_buffer_scale(N) and commit (no new buffer): "ok" or "dead ..."
//!   viewport W H                                 a `fractional` window's viewport destination, committed: "ok" or "dead ..."
//!   scale-order                                  "scale configure ...": the scale events (preferred buffer scale,
//!                                                fractional scale) and toplevel configures since the last `scale-order`
//!   cursor-told / icon-told                      "buffer N": the preferred buffer scale last told to the
//!                                                `cursor` surface / the drag icon (0: none)
//!   cursor-xcursor FILE NOMINAL FRAME STYLE [DX DY] [flip] [turned] [cut]
//!                                                a frame of an Xcursor file (the image of that nominal size,
//!                                                the FRAME-th of them) as the pointer's cursor, its pixels as
//!                                                they are; STYLE b1: at buffer scale 1 (GTK 3), b2: at buffer
//!                                                scale 2 (Qt, SDL at 2), vp: through a viewport to its size
//!                                                in points, NOMINAL / 24 (SDL); the hot spot is the frame's in
//!                                                points (+ DX, DY); flip: one byte of its middle pixel changed;
//!                                                turned: the buffer's transform 180; cut: its pool's file cut
//!                                                to nothing before the commit (a read of it faults).
//!                                                "ok WxH hot X Y"
//!   cursor-frames MS                             the cursor surface committed again (damage, no new buffer)
//!                                                with a frame callback each time the last one is done, for
//!                                                MS ms: "done N"
//!   cursor-hot HX HY                             the cursor surface set again with this hot spot: "ok"
//!   cursor-offset DX DY                          the last cursor picture attached again in a new buffer with
//!                                                wl_surface.offset DX DY, committed: "ok"
//!   cursor-again                                 the last cursor-xcursor picture attached again in a new
//!                                                buffer, committed: "released N", the buffers released so far
//!   cursor-hide                                  wl_pointer.set_cursor with no surface: "ok"
//!   cursor-tree RGB HX HY [X Y]...               a 16x16 cursor surface with its hotspot at (HX, HY) and a
//!                                                16x16 subsurface at each (X, Y), set as the pointer's: "ok"
//!   clipboard                                    the seat's data device, as a toolkit makes at its start
//!   copy TEXT                                    wl_data_device.set_selection with it (text/plain)
//!   copy-picture N                               the same with N bytes of an image/png
//!   copy-own TEXT                                as `copy`, and what this one copied stays TEXT also after
//!                                                another of its copies that was not taken: "ok"
//!   copy-drop | copy-none                        what it last copied destroyed; nothing copied any more: "ok"
//!   types N LEN                                  the next copy or drag announces N types of LEN letters more, after
//!                                                text/plain
//!   told-types                                   the types of the last copy or drag it was told of: "N types B bytes
//!                                                first F", "last L" when more than one, and "out of order" when
//!                                                `types`' are
//!   paste / pasted                               asks for what is copied: "asked", or "nothing" (none offered);
//!                                                then what came: "text TEXT". The client that copied has to
//!                                                read its events in between (any command with a wait)
//!   paste dragged                                the same for what is dragged over it, before the drop
//!   paste picture                                the same for an image/png; `pasted` says "bytes N sum S" of it
//!   paste older                                  the same of the copy it was told of before the last one
//!   keep-offers D N                              D more data devices, then N copies with `types 255 63`, no
//!                                                offer destroyed: "ok", or "dead ..." once it is cut off
//!   offers                                       "offers N after S": how often it was told that something is copied,
//!                                                and the serial of its last press when it last was
//!   pastes N / pasted-all                        asks for what is copied N times: "empty E", those that have an empty
//!                                                answer already; then "given G", those that had text once each came
//!   drag-icon [RRGGBB W H]                       wl_data_device.start_drag with an icon (8x8 if none is said),
//!                                                from the window, with the last button serial: "ok"
//!   drag-draw RRGGBB W H [DX DY]                 the icon drawn again, moved by wl_surface.offset DX DY: "ok"
//!   drag-child X Y W H RRGGBB                    a subsurface of the icon at (X, Y): "ok"
//!   drag ... say=WORD long=N picture=N           what a read is answered with; N bytes of text; an image/png of N
//!   asks-kept MIME | flags | read-all            a read whose writing end is kept, whether one was made not
//!                                                to wait; all that was asked, read to its end (T3212)
//!   reject | set-none | drag-performed           what is accepted, or the action, taken back; the drag's
//!                                                source: how often told that the drop was made
//!   drag-cancel                                  the drag's data source destroyed, the icon kept: "ok"
//!   drag-frames MS                               `cursor-frames` for the icon
//!   drag-timed RRGGBB W H                        `drag-draw`, asking both: "callback C presented P" (the
//!                                                events that came)
//!   paced N MS                                   N frames, each drawn when the last one's callback came, each
//!                                                asking presentation feedback: "done D presented P ms T"
//!   timed                                        one frame: "callback C presented P", in ms from its commit: when
//!                                                its callback arrived, and the time its feedback says
//!   pace MS WORK                                 for MS, a frame at each callback, WORK ms in the drawing:
//!                                                {"seen": the button events come before each was begun,
//!                                                "shown": when each was presented (monotonic, ms; null
//!                                                for one that never was), "held":
//!                                                the buffers not yet released at each one's start,
//!                                                "told": when each was begun, at its callback (monotonic, ms)}
//!   damages N SIDE STEP [FRAMES [X Y]]           its picture again, with N separate damages of SIDE pixels (or
//!                                                WIDTHxHEIGHT), one every STEP from X Y (0 0); FRAMES times,
//!                                                each at the last one's callback: "ok ms T"
//!   regions opaque N SIDE STEP FRAMES            its picture again FRAMES times, each with such a region of N
//!                                                separate rectangles of SIDE pixels, one every STEP: "ok ms T"
//!   crowd N SIDE STEP                            N more children of SIDE in each of its windows, one every STEP
//!   crowd N SIDE STEP OWN                        and each window opaque by a region of OWN columns
//!   crowd-frame D O RRGGBB FRAMES                all of them drawn again FRAMES times, each with 1 or 64 damages (D)
//!                                                and an opaque region of O rectangles (0: none): "ok ms T"
//!   damages-kept COMMITS N SIDE STEP              COMMITS with N of them each and no buffer, then its picture
//!   token last|release|enter|none|N [APP]        xdg-activation-v1: a token asked with the serial of the last
//!                                                press, the last release or the last pointer enter, with none,
//!                                                or with N, for the app APP, and with the window's surface if
//!                                                there is one: "token TEXT"
//!   start PATH [left|apart]                      another of these, driven through the socket at PATH, as a
//!                                                terminal starts a program: "started PID"
//!   tokens N                                     N tokens asked with no serial: "tokens FIRST LAST"
//!                                                (With PROBE_CONTROL, a compositor's control socket, each
//!                                                window opens as one the person asked for: with a token of
//!                                                its `test_token`. What `start` starts does not have it.)
//!   extra-gone                                   the last of them goes; answers "extras N"
//!   close                                        the window goes as an app closes it: its shape, its
//!                                                decoration, its toplevel, its surface, in one batch
//!   window-flood N W H RRGGBB TIMES              N windows, shown, then all destroyed in one batch, the
//!                                                last first; TIMES over: "ok MS", how long it took
//!   asked off|on                                 its windows from now on open without that token, or with it
//!   activate TEXT                                xdg_activation_v1.activate on the window's surface: "ok"
//!   activate-extra TEXT                          the same on the newest of the extra windows'

//!   still N                                      N commits with nothing new (no buffer, no damage): "ok"
//!   capture ON set WHOLE [X Y W H ...] | many N | commit | destroy | second
//!                                                rouge_capture_v1 for ON: `win`, `sub` (its
//!                                                subsurface), `popup`, `submenu`, `layer:NAME` or a `d` window's
//!                                                name; `many`: a region of N rectangles; "ok" or "dead ..."
//!   capture-many N                               an object for each of N new surfaces: "ok" or "dead ..."
//!   quit

use std::{
    os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd},
    time::{Duration, Instant},
};

use std::io::Write as _;

/// `asked off`: windows open without the token of PROBE_CONTROL.
static UNASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The last pool file `buffer` made, for `pool-cut`.
static LAST_POOL: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

#[path = "probe/card.rs"]
mod card;
#[path = "probe/text.rs"]
mod text;

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod shape_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    use wayland_protocols::xdg::shell::client::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        use wayland_protocols::xdg::shell::client::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-window-shape-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-window-shape-v1.xml");
}
use shape_proto::{rouge_window_shape_manager_v1::RougeWindowShapeManagerV1, rouge_window_shape_v1::RougeWindowShapeV1};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod material_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-material-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-material-v1.xml");
}
use material_proto::{
    rouge_material_manager_v1::{self, RougeMaterialManagerV1},
    rouge_material_v1::RougeMaterialV1,
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod exit_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-popup-exit-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-popup-exit-v1.xml");
}
use exit_proto::rouge_popup_exit_manager_v1::{Exit, RougePopupExitManagerV1};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod awake_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-awake-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-awake-v1.xml");
}
use awake_proto::{rouge_awake_ask_v1::RougeAwakeAskV1, rouge_awake_manager_v1::RougeAwakeManagerV1};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod menus_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/kde-appmenu.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/kde-appmenu.xml");
}
use menus_proto::{org_kde_kwin_appmenu::OrgKdeKwinAppmenu, org_kde_kwin_appmenu_manager::OrgKdeKwinAppmenuManager};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod pictures_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-window-pictures-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-window-pictures-v1.xml");
}
use pictures_proto::{rouge_window_pictures_manager_v1::RougeWindowPicturesManagerV1, rouge_window_pictures_v1::RougeWindowPicturesV1};

const _PICTURES_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-window-pictures-v1.xml");

const _MENUS_PROTOCOL: &[u8] = include_bytes!("../protocols/kde-appmenu.xml");

const _AWAKE_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-awake-v1.xml");

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod press_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-press-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-press-v1.xml");
}
use press_proto::{rouge_press_manager_v1::RougePressManagerV1, rouge_press_v1, rouge_press_v1::RougePressV1};

const _PRESS_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-press-v1.xml");

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod parent_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-parent-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-parent-v1.xml");
}
use parent_proto::{rouge_parent_manager_v1::RougeParentManagerV1, rouge_parent_v1, rouge_parent_v1::RougeParentV1};

const _PARENT_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-parent-v1.xml");

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod capture_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-capture-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-capture-v1.xml");
}
use capture_proto::{rouge_capture_manager_v1::RougeCaptureManagerV1, rouge_capture_v1::RougeCaptureV1};

const _CAPTURE_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-capture-v1.xml");

const _EXIT_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-popup-exit-v1.xml");

const _MATERIAL_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-material-v1.xml");

/// The XML as an input of this file (see src/painter.rs).
const _SHAPE_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-window-shape-v1.xml");

use smithay::input::keyboard::xkb;
use std::os::unix::fs::FileExt;
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{self, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, ZwlrLayerSurfaceV1},
};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop,
    globals::{GlobalList, GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer,
        wl_callback::{self, WlCallback},
        wl_compositor::WlCompositor,
        wl_data_device::WlDataDevice,
        wl_data_device_manager::WlDataDeviceManager,
        wl_data_source::WlDataSource,
        wl_keyboard::{self, WlKeyboard},
        wl_output::WlOutput,
        wl_pointer::{self, WlPointer},
        wl_registry::WlRegistry,
        wl_seat::{self, WlSeat},
        wl_shm::{self, WlShm},
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    ext::idle_notify::v1::client::{
        ext_idle_notification_v1::{self, ExtIdleNotificationV1},
        ext_idle_notifier_v1::ExtIdleNotifierV1,
    },
    wp::idle_inhibit::zv1::client::{zwp_idle_inhibit_manager_v1::ZwpIdleInhibitManagerV1, zwp_idle_inhibitor_v1::ZwpIdleInhibitorV1},
    wp::pointer_gestures::zv1::client::{
        zwp_pointer_gesture_hold_v1::{self, ZwpPointerGestureHoldV1},
        zwp_pointer_gesture_pinch_v1::{self, ZwpPointerGesturePinchV1},
        zwp_pointer_gestures_v1::ZwpPointerGesturesV1,
    },
    wp::cursor_shape::v1::client::{
        wp_cursor_shape_device_v1::{self, WpCursorShapeDeviceV1},
        wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    },
    wp::fractional_scale::v1::client::{
        wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
        wp_fractional_scale_v1::{self, WpFractionalScaleV1},
    },
    wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
    wp::presentation_time::client::{
        wp_presentation::WpPresentation,
        wp_presentation_feedback::{self, WpPresentationFeedback},
    },
    xdg::{
        activation::v1::client::{
            xdg_activation_token_v1::{self, XdgActivationTokenV1},
            xdg_activation_v1::XdgActivationV1,
        },
        decoration::zv1::client::{
            zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
            zxdg_toplevel_decoration_v1::{self, ZxdgToplevelDecorationV1},
        },
        dialog::v1::client::{xdg_dialog_v1::XdgDialogV1, xdg_wm_dialog_v1::XdgWmDialogV1},
        foreign::zv2::client::{
            zxdg_exported_v2::{self, ZxdgExportedV2},
            zxdg_exporter_v2::ZxdgExporterV2,
            zxdg_imported_v2::{self, ZxdgImportedV2},
            zxdg_importer_v2::ZxdgImporterV2,
        },
        shell::client::{
            xdg_popup::{self, XdgPopup},
            xdg_positioner::XdgPositioner,
            xdg_surface::{self, XdgSurface},
            xdg_toplevel::{self, XdgToplevel},
            xdg_wm_base::{self, XdgWmBase},
        },
    },
};

#[derive(Default)]
struct State {
    /// The token that the next window shows as it appears (`extra ... token=`).
    show_token: Option<String>,
    /// What `press-ask` was answered.
    press_answer: Option<String>,
    /// What `parent-ask` was answered.
    parent_answer: Option<String>,
    /// Configure events of the toplevel's xdg_surface, and the last size.
    configures: u32,
    configured: bool,
    /// How long the last window mapped waited for its first configure.
    first_configure: Duration,
    configured_at: Option<Instant>,
    size: (i32, i32),
    popup_configured: bool,
    popup_pending: bool,
    /// Where the last xdg_popup.configure put the popup, in its parent's coordinates.
    popup_xy: (i32, i32),
    decorations: u32,
    kde_modes: u32,
    enters: u32,
    /// Pointer leaves seen (`pointer`).
    leaves: u32,
    buttons: u32,
    /// Do not acknowledge configures (`noack on`).
    noack: bool,
    /// The last configure's surface and serial (for `ack-last`).
    last_configure: Option<(XdgSurface, u32)>,
    /// The last toplevel configure's maximized and fullscreen states.
    last_states: (bool, bool),
    is_resizing: bool,
    is_suspended: bool,
    can_minimize: bool,
    layers_closed: u32,
    /// A cursor of our own (`cursor`), set at each pointer enter.
    cursor: Option<WlSurface>,
    /// A standard shape asked by name (`cursor-shape`), set at each pointer
    /// enter, with the device it is set through.
    cursor_shape: Option<(WpCursorShapeDeviceV1, wp_cursor_shape_device_v1::Shape)>,
    enter_serial: u32,
    /// The handles given and not yet read (`d export`), and the uses of
    /// others' that have ended (`d ended`).
    handles: Vec<String>,
    ended: std::collections::HashSet<wayland_client::backend::ObjectId>,
    /// The surface the pointer is on (`pfocus`).
    pointer_on: Option<wayland_client::backend::ObjectId>,
    /// Drags that came over a window of ours, and drops (`dragged`; needs
    /// `clipboard`).
    dragged: (u32, u32),
    drag_left: u32,
    /// The activation tokens given and not yet read (`token`).
    tokens: Vec<String>,
    /// Where the pointer last entered or moved, surface-local.
    pointer_at: (f64, f64),
    /// For `heard`: the pointer's motions, its presses and where the last
    /// was; where a drag is (`accept`), and where the last was dropped.
    moves: u32,
    presses: u32,
    press_at: (f64, f64),
    drag_at: (f64, f64),
    drop_at: (f64, f64),
    accepts: bool,
    /// The scroll received (T369): the axis values summed, horizontal and
    /// vertical; the stops; the wheel's discrete steps summed; the sources.
    axis: [f64; 2],
    axis_stops: u32,
    axis_discrete: [i32; 2],
    axis_v120: [i32; 2],
    axis_units: [i32; 2],
    axis_sources: Vec<String>,
    /// The holds received (T449): begins, ends, of them cancelled, and the
    /// last begin's fingers.
    hold: Option<ZwpPointerGestureHoldV1>,
    holds: (u32, u32, u32, u32),
    hold_open: bool,
    hold_wrong: u32,
    /// The pinches received (T1025).
    pinch: Option<ZwpPointerGesturePinchV1>,
    pinches: Pinches,
    /// The probe log (T478; desktop/touchpad/docs/probe-log.md): every
    /// pointer event received, a line each as it comes (`log FILE`), and the
    /// axis events of the pointer frame in progress.
    log: Option<std::fs::File>,
    /// The log has the keyboard, the copy and the pointer's comings and goings too.
    is_log_full: bool,
    log_axis: LogAxis,
    pings: u32,
    closes: u32,
    /// `closes_for_quit` heard, the closes it came before, and whether one waits for its close.
    words: u32,
    worded: u32,
    is_worded: bool,
    presented: u32,
    /// When each presented frame was, in ms of the monotonic clock.
    shown: Vec<f64>,
    /// `pace`: each of its frames, when it was presented; null for one that never was.
    shown_of: Vec<Option<f64>>,
    discarded: u32,
    done: u32,
    /// Buffers the compositor released (wl_buffer.release).
    released: u32,
    /// The last cursor-xcursor picture: its size and pixels.
    cursor_px: Option<(i32, i32, Vec<u8>)>,
    /// When the last frame callback and presentation feedback came.
    done_at: Option<Instant>,
    feedback_at: Option<Instant>,
    layer_commit_at: Option<Instant>,
    popup_done: u32,
    /// Configures of the popup seen in all.
    popup_configures: u32,
    seat: Option<WlSeat>,
    pointer: Option<WlPointer>,
    keyboard: Option<WlKeyboard>,
    /// The serial of the last button or key event this client was sent.
    /// The serial of the last key or button press, as toolkits keep it
    /// for a popup grab (GTK's implicit grab serial); `release_serial`, the
    /// last release's.
    input_serial: u32,
    /// The clipboard: the seat's device, what this client copied, what is
    /// offered to it, and the pipe it pastes from.
    clipboard: Option<(WlDataDeviceManager, WlDataDevice)>,
    copied: String,
    /// What each of `copy-own` is, by its source.
    copied_own: std::collections::HashMap<wayland_client::backend::ObjectId, String>,
    /// The size of the picture it copied instead (`copy-picture`).
    picture: usize,
    copy_source: Option<WlDataSource>,
    /// More types for the next copy or drag (`types`), and those it was last told of.
    more_types: (usize, usize),
    told_types: Vec<String>,
    selection: Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
    /// The one before it.
    older: Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
    pasting: Option<std::io::PipeReader>,
    /// The same of `pastes`; what is dragged over it; and how often it was told of a copy, with its
    /// last press's serial at the last.
    pastings: Vec<std::io::PipeReader>,
    kept: Vec<(std::io::PipeReader, std::io::PipeWriter)>,
    drag_performed: u32,
    drag_offer: Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
    /// The one of the drag that came over a window of ours before.
    left_offer: Option<wayland_client::protocol::wl_data_offer::WlDataOffer>,
    finished: u32,
    offers: (u32, u32),
    release_serial: u32,
    keys: u32,
    kb_enters: u32,
    key_releases: u32,
    /// The keys the last keyboard enter said were held (T555).
    enter_held: Vec<u32>,
    /// The modifiers held, as last told.
    mods_held: u32,
    keylog: Vec<String>,
    /// The sign that each key press was, and in which layout (`syms`).
    syms: Vec<String>,
    /// What it makes of its keys by the keymap it was given (`typed`).
    xkb: Option<xkb::State>,
    keymaps: u32,
    locked: u32,
    typed: String,
    /// Drags this client started that were cancelled (`drag`), and copies.
    drag_cancelled: u32,
    /// `sent` and `actions`.
    sends: u32,
    source_actions: u32,
    /// The surface the keyboard is on (its last enter, none after a leave).
    kb_on: Option<wayland_client::backend::ObjectId>,
    /// Where each key press came (`kb_on` then), until `keys-on` reads them.
    keys_on: Vec<Option<wayland_client::backend::ObjectId>>,
    /// The keyboard's enters (true) and leaves, with their surfaces, until
    /// `kevents` reads them.
    kb_events: Vec<(bool, Option<wayland_client::backend::ObjectId>)>,
    /// Its surfaces told that they are on an output, and that they are not.
    on_output: (u32, u32),
    has_output: bool,
    /// The output bound by its number (`output-told N`), kept to name it later.
    kept_output: Option<WlOutput>,
    /// The last layer surface configure's size.
    layer_size: Option<(u32, u32)>,
    /// How many of them came, for `layers-told`.
    layers_told: u32,
    /// The last wl_surface.preferred_buffer_scale and fractional scale
    /// (120ths) told; 0: none.
    told_buffer: i32,
    told_fractional: u32,
    /// The preferred buffer scale last told to each surface.
    told_each: std::collections::HashMap<wayland_client::backend::ObjectId, i32>,
    /// The fractional scale last told to each wp_fractional_scale_v1, and
    /// the popup's (not the window's `told_fractional`).
    told_fractional_each: std::collections::HashMap<wayland_client::backend::ObjectId, u32>,
    popup_fractional: Option<wayland_client::backend::ObjectId>,
    /// rouge_material_v1 (`material`): the version its manager is bound at (0: 1), the manager,
    /// the last state it told, and the window's and the popup's objects.
    material_version: u32,
    material_mgr: Option<RougeMaterialManagerV1>,
    material_drawn: Option<u32>,
    material_win: Option<RougeMaterialV1>,
    material_popup: Option<RougeMaterialV1>,
    material_layers: std::collections::HashMap<String, RougeMaterialV1>,
    /// rouge_window_pictures_v1 (`pictures`), by the layer's name.
    pictures: std::collections::HashMap<String, RougeWindowPicturesV1>,
    /// Scale events and toplevel configures, in order (`order`).
    events: Vec<&'static str>,
    /// The drag icon and what keeps its drag alive (`drag-icon`).
    icon: Option<WlSurface>,
    drag: Option<(WlDataSource, WlDataDevice, WlDataDeviceManager)>,
    /// Do not answer pings (`nopong on`), even while reading.
    nopong: bool,
    /// Answer a ping this long after it came (`pong-delay`).
    pong_delay: Duration,
    /// The last xdg_toplevel.configure_bounds, and whether a new window
    /// takes it (`toplevel ... bounds`).
    bounds: Option<(i32, i32)>,
    use_bounds: bool,
    /// Kept within the bounds at each `frame` (`toplevel ... within`), as a
    /// toolkit that shrinks its window into the room it is told it has.
    within: bool,
    /// The smallest size it said it takes (`toplevel ... min=WxH`; 0: none).
    min: (i32, i32),
    /// The order of the events that tell an app about a press and its
    /// window's activation (`order`): kenter, kleave, press, release,
    /// active, inactive (the toplevel's activated state changing). At most
    /// 64 kept.
    order: Vec<&'static str>,
    activated: bool,
    /// What its text inputs, its keyboard and its pointer were told, as it came (`t told`, `t heard`).
    heard: Vec<text::Heard>,
    /// What the sessions and the windows in them were told (`s ...`).
    sessions_told: Vec<String>,
    /// Each notice (`idle-ask`): when it was asked for, and what it was told.
    idle: std::collections::HashMap<wayland_client::backend::ObjectId, (Instant, Vec<String>)>,
}

/// A pointer frame's axis events, gathered for one line of the probe log.
#[derive(Default)]
struct LogAxis {
    time: Option<u32>,
    source: Option<String>,
    value: [Option<f64>; 2],
    stop: [bool; 2],
    discrete: [Option<i32>; 2],
}

/// The monotonic clock, in microseconds: when an event was read.
fn monotonic_us() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the struct given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
}

impl State {
    /// One line of the probe log, if it is on: `t` the event's own time
    /// (milliseconds on Wayland), `arr` when it was read.
    fn log(&mut self, kind: &str, time_ms: u32, mut fields: serde_json::Value) {
        let Some(f) = &mut self.log else { return };
        fields["k"] = kind.into();
        fields["t"] = (u64::from(time_ms) * 1000).into();
        fields["arr"] = monotonic_us().into();
        let _ = writeln!(f, "{fields}");
    }

    /// One line of what `log FILE all` has beside the rest.
    fn log_more(&mut self, kind: &str, fields: serde_json::Value) {
        if self.is_log_full {
            self.log(kind, 0, fields);
        }
    }

    /// The scroll of the pointer frame that just ended, as one line.
    fn log_frame(&mut self) {
        let a = std::mem::take(&mut self.log_axis);
        if a.time.is_none() && a.value.iter().all(Option::is_none) && !a.stop.contains(&true) {
            return;
        }
        let mut line = serde_json::json!({
            "unit": "pt",
            "source": a.source,
            "phase": if a.stop.contains(&true) { "end" } else { "change" },
            "momentum": "none",
        });
        for (i, axis) in ["x", "y"].into_iter().enumerate() {
            if let Some(v) = a.value[i] {
                line[format!("d{axis}")] = v.into();
            }
            if let Some(d) = a.discrete[i] {
                line[format!("discrete_{axis}")] = d.into();
            }
        }
        let stops: Vec<&str> = ["x", "y"].into_iter().zip(a.stop).filter(|s| s.1).map(|s| s.0).collect();
        if !stops.is_empty() {
            line["stop"] = stops.into();
        }
        self.log("scroll", a.time.unwrap_or(0), line);
    }

    fn note(&mut self, what: &'static str) {
        if self.order.len() < 64 {
            self.order.push(what);
        }
    }
}

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod session_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    use wayland_protocols::xdg::shell::client::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        use wayland_protocols::xdg::shell::client::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/xdg-session-management-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/xdg-session-management-v1.xml");
}
use session_proto::{
    xdg_session_manager_v1::{Reason, XdgSessionManagerV1},
    xdg_session_v1::{self, XdgSessionV1},
    xdg_toplevel_session_v1::{self, XdgToplevelSessionV1},
};

const _SESSION_PROTOCOL: &[u8] = include_bytes!("../protocols/xdg-session-management-v1.xml");

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod restore_proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-restore-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/rouge-restore-v1.xml");
}
use restore_proto::{
    rouge_restore_held_v1::{self, RougeRestoreHeldV1},
    rouge_restore_manager_v1::RougeRestoreManagerV1,
    rouge_restore_waiting_v1::{self, RougeRestoreWaitingV1},
};

const _RESTORE_PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-restore-v1.xml");

/// Task Manager's orders (`q ...`, rouge_quit_v1), each program's on a connection of its own, as the
/// framework has it. `q order COPY...`, a copy its units' starts with commas between: one order, and
/// what it was told (`asked0 no_window1`); `q told`: what the last one was told by now. `none`: the compositor offers this program no manager.
mod quits {
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("protocols/rouge-quit-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("protocols/rouge-quit-v1.xml");
    }
    use proto::rouge_quit_manager_v1::RougeQuitManagerV1;
    use proto::rouge_quit_order_v1::{self, RougeQuitOrderV1};

    const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-quit-v1.xml");

    #[derive(Default)]
    struct Heard(Vec<String>);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    delegate_noop!(Heard: ignore RougeQuitManagerV1);

    impl Dispatch<RougeQuitOrderV1, ()> for Heard {
        fn event(s: &mut Self, _: &RougeQuitOrderV1, e: rouge_quit_order_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            s.0.push(match e {
                rouge_quit_order_v1::Event::Asked { copy } => format!("asked{copy}"),
                rouge_quit_order_v1::Event::NoWindow { copy } => format!("no_window{copy}"),
                rouge_quit_order_v1::Event::Refused => "refused".into(),
                rouge_quit_order_v1::Event::Kept { copy } => format!("kept{copy}"),
                rouge_quit_order_v1::Event::Stays { copy, answers } => format!("stays{copy}={answers}"),
                rouge_quit_order_v1::Event::Done => "done".into(),
            });
        }
    }

    #[derive(Default)]
    pub struct Quits(Vec<(Connection, EventQueue<Heard>, Heard)>);

    impl Quits {
        pub fn command(&mut self, a: &[&str]) -> String {
            match a {
                // `q order1`: by version 1 of the protocol.
                [word @ ("order" | "order1"), copies @ ..] => {
                    let conn = Connection::connect_to_env().expect("a connection");
                    let (globals, mut queue) = registry_queue_init::<Heard>(&conn).expect("globals");
                    let Ok(manager) = globals.bind::<RougeQuitManagerV1, _, _>(&queue.handle(), 1..=if *word == "order1" { 1 } else { 2 }, ()) else { return "none".into() };
                    let order = manager.get_order(&queue.handle(), ());
                    for (copy, starts) in (0..).zip(copies) {
                        starts.split(',').for_each(|start| order.add(copy, start.to_string()));
                    }
                    order.commit();
                    let mut heard = Heard::default();
                    queue.roundtrip(&mut heard).expect("answered");
                    self.0.push((conn, queue, heard));
                }
                ["told"] => {}
                // What one before the last was told: `q told 1` for the one before it.
                ["told", back] => return self.told(back.parse().expect("a number")),
                _ => return "?".into(),
            }
            self.told(0)
        }

        fn told(&mut self, back: usize) -> String {
            let (_, queue, heard) = self.0.iter_mut().rev().nth(back).expect("an order");
            queue.roundtrip(heard).expect("answered");
            heard.0.join(" ")
        }
    }
}

/// Sessions of an app, and windows with names in them (`s ...`). What a
/// request that the protocol forbids is answered with ends the connection:
/// `error` and its code, and then nothing.
#[derive(Default)]
struct Sessions {
    manager: Option<XdgSessionManagerV1>,
    sessions: std::collections::HashMap<String, XdgSessionV1>,
    windows: std::collections::HashMap<String, (Win, Option<XdgToplevelSessionV1>)>,
    restore: Option<RougeRestoreManagerV1>,
    waiting: Option<RougeRestoreWaitingV1>,
}

impl Sessions {
    fn restore(&mut self, cx: &Ctx) -> &RougeRestoreManagerV1 {
        self.restore.get_or_insert_with(|| cx.globals.bind(&cx.qh, 2..=2, ()).expect("rouge_restore_manager_v1"))
    }

    /// What the compositor told since, or its error.
    fn told(cx: &mut Ctx) -> String {
        if cx.queue.roundtrip(&mut cx.state).is_err() {
            return cx.conn.protocol_error().map_or("gone".into(), |e| format!("error {} {}", e.object_interface, e.code));
        }
        std::mem::take(&mut cx.state.sessions_told).join(" ")
    }

    /// Committed without a picture: what it is told in answer, which is the size it draws at then
    /// (`is_own`: its own instead).
    fn asked(cx: &mut Ctx, win: &mut Win, is_own: bool) -> String {
        win.surface.commit();
        while !cx.state.configured {
            cx.dispatch_for(Duration::from_millis(20));
        }
        let (size, states) = (cx.state.size, cx.state.last_states);
        if size.0 > 0 && size.1 > 0 && !is_own {
            (win.w, win.h) = size;
        }
        format!("{}x{} max={} full={}", size.0, size.1, states.0, states.1)
    }

    fn drawn(cx: &mut Ctx, win: &mut Win) {
        cx.draw(win);
        win.surface.commit();
    }

    fn command(&mut self, cx: &mut Ctx, a: &[&str]) -> String {
        match a {
            // `-`: a new one.
            ["get", s, id, reason] => {
                let m = self.manager.get_or_insert_with(|| cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_session_manager_v1"));
                let reason = reason.parse::<u32>().unwrap();
                let id = (*id != "-").then(|| id.to_string());
                let session = match Reason::try_from(reason) {
                    Ok(reason) => m.get_session(reason, id, &cx.qh, ()),
                    Err(()) => {
                        let ask = session_proto::xdg_session_manager_v1::Request::GetSession { reason: wayland_client::WEnum::Unknown(reason), session_id: id };
                        m.send_constructor(ask, cx.qh.make_data::<XdgSessionV1, ()>(())).unwrap()
                    }
                };
                self.sessions.insert(s.to_string(), session);
                Self::told(cx)
            }
            // `name=NAME in=SESSION [add]`; `own`: drawn at the size asked for here, whatever it is
            // told; `max=WxH`, `min=WxH`; `over=W`; `late`: named after its first commit; `server`;
            // `empty`: one more commit without a picture before its first; `waits`: no picture yet;
            // `app=ID`: what it says that it is.
            ["open", w, width, height, rgb, flags @ ..] => {
                let has = |f: &str| flags.contains(&f);
                let with = |f: &str| flags.iter().find_map(|x| x.strip_prefix(f));
                let pair = |f: &str| with(f).and_then(|v| v.split_once('x')).map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()));
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let toplevel = xdg.get_toplevel(&cx.qh, ());
                toplevel.set_title(format!("title of {w}"));
                toplevel.set_app_id(with("app=").unwrap_or("org.rouge.CompositorProbe").into());
                if let Some(over) = with("over=") {
                    toplevel.set_parent(Some(&self.windows[over].0.toplevel));
                }
                if let Some((w, h)) = pair("min=") {
                    toplevel.set_min_size(w, h);
                }
                if let Some((w, h)) = pair("max=") {
                    toplevel.set_max_size(w, h);
                }
                let mut win = Win {
                    surface, xdg, toplevel, w: width.parse().unwrap(), h: height.parse().unwrap(), rgb: u32::from_str_radix(rgb, 16).unwrap(),
                    decoration: None, shape: None, kde: None, child: None, many: Vec::new(), draw: Draw::One, fractional: None,
                };
                if has("server") {
                    let m: ZxdgDecorationManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("decoration manager");
                    let d = m.get_toplevel_decoration(&win.toplevel, &cx.qh, ());
                    d.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
                    win.decoration = Some(d);
                }
                if has("late") {
                    win.surface.commit();
                    cx.roundtrip();
                }
                let named = with("in=").zip(with("name=")).map(|(s, name)| {
                    let (s, name) = (&self.sessions[s], name.to_string());
                    if has("add") { s.add_toplevel(&win.toplevel, name, &cx.qh, ()) } else { s.restore_toplevel(&win.toplevel, name, &cx.qh, ()) }
                });
                if has("twice") {
                    self.sessions[with("in=").unwrap()].restore_toplevel(&win.toplevel, "another".into(), &cx.qh, ());
                }
                let told = Self::told(cx);
                if !told.is_empty() {
                    return told;
                }
                if !has("late") {
                    (cx.state.configured, cx.state.size) = (false, (0, 0));
                }
                let asked = Self::asked(cx, &mut win, has("own"));
                if has("empty") {
                    win.surface.commit();
                    cx.roundtrip();
                }
                if !has("waits") {
                    Self::drawn(cx, &mut win);
                }
                self.windows.insert(w.to_string(), (win, named));
                format!("{asked} {}", Self::told(cx)).trim_end().into()
            }
            // Drawn at the size it has, and then at the one it is told, if that is another (with
            // `freeze` before, it has not read that one as it draws).
            ["draw", w] => {
                let win = &mut self.windows.get_mut(*w).unwrap().0;
                Self::drawn(cx, win);
                cx.roundtrip();
                let size = cx.state.size;
                if size.0 > 0 && size.1 > 0 && size != (win.w, win.h) {
                    (win.w, win.h) = size;
                    Self::drawn(cx, win);
                }
                format!("{}x{} {}", win.w, win.h, Self::told(cx)).trim_end().into()
            }
            // Its mode, and then drawn at the size it is told.
            ["mode", w, mode] => {
                let win = &mut self.windows.get_mut(*w).unwrap().0;
                match *mode {
                    "max" => win.toplevel.set_maximized(),
                    "unmax" => win.toplevel.unset_maximized(),
                    "full" => win.toplevel.set_fullscreen(None),
                    _ => win.toplevel.unset_fullscreen(),
                }
                cx.roundtrip();
                (win.w, win.h) = cx.state.size;
                cx.draw(win);
                win.surface.commit();
                cx.roundtrip();
                format!("{}x{}", win.w, win.h)
            }
            // Drawn at a size of its own.
            ["size", w, width, height] => {
                let win = &mut self.windows.get_mut(*w).unwrap().0;
                (win.w, win.h) = (width.parse().unwrap(), height.parse().unwrap());
                cx.draw(win);
                win.surface.commit();
                Self::told(cx)
            }
            ["hide", w] => {
                let s = &self.windows[*w].0.surface;
                s.attach(None, 0, 0);
                s.commit();
                Self::told(cx)
            }
            ["show", w] => {
                (cx.state.configured, cx.state.size) = (false, (0, 0));
                let win = &mut self.windows.get_mut(*w).unwrap().0;
                // (Hidden, it is as it was made: all that was said of it is said again.)
                win.toplevel.set_title(format!("title of {w}"));
                let asked = Self::asked(cx, win, false);
                Self::drawn(cx, win);
                format!("{asked} {}", Self::told(cx)).trim_end().into()
            }
            ["close", w] => {
                let (win, _) = self.windows.remove(*w).unwrap();
                win.decoration.inspect(ZxdgToplevelDecorationV1::destroy);
                win.toplevel.destroy();
                win.xdg.destroy();
                win.surface.destroy();
                Self::told(cx)
            }
            // Its session object goes, and it stays.
            ["unname", w] => {
                self.windows.get_mut(*w).unwrap().1.take().unwrap().destroy();
                Self::told(cx)
            }
            ["rename", w, name] => {
                self.windows[*w].1.as_ref().unwrap().rename(name.to_string());
                Self::told(cx)
            }
            ["remove", s, name] => {
                self.sessions[*s].remove_toplevel(name.to_string());
                Self::told(cx)
            }
            ["drop", s] => {
                self.sessions.remove(*s).unwrap().remove();
                Self::told(cx)
            }
            ["end", s] => {
                self.sessions.remove(*s).unwrap().destroy();
                Self::told(cx)
            }
            // Which windows of the session with this id are to come back.
            ["waiting", id] => {
                self.waiting = Some(self.restore(cx).get_waiting(id.to_string(), &cx.qh, ()));
                Self::told(cx)
            }
            // And which it may still be asked for.
            ["held", id] => {
                self.restore(cx).get_held(id.to_string(), &cx.qh, ());
                Self::told(cx)
            }
            // These were all that it brings.
            ["brought"] => {
                self.waiting.take().unwrap().brought();
                Self::told(cx)
            }
            ["told"] => Self::told(cx),
            _ => format!("unknown: s {}", a.join(" ")),
        }
    }
}

/// How a window draws (`toplevel ... whole | fractional`).
#[derive(Clone, Copy, PartialEq)]
enum Draw {
    /// At 1, whatever it is told: one color.
    One,
    /// At 1, whatever it is told: the pattern.
    OnePattern,
    /// At the preferred buffer scale, a pattern.
    Whole,
    /// At the fractional scale, a pattern, through a viewport.
    Fractional,
}

struct Win {
    surface: WlSurface,
    xdg: XdgSurface,
    toplevel: XdgToplevel,
    w: i32,
    h: i32,
    rgb: u32,
    decoration: Option<ZxdgToplevelDecorationV1>,
    shape: Option<RougeWindowShapeV1>,
    kde: Option<wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration::OrgKdeKwinServerDecoration>,
    /// A child surface (`subsurface`), desynchronized.
    child: Option<(WlSurface, wayland_client::protocol::wl_subsurface::WlSubsurface)>,
    /// Many child surfaces (`subsurfaces`), kept alive.
    many: Vec<(WlSurface, wayland_client::protocol::wl_subsurface::WlSubsurface)>,
    draw: Draw,
    /// For `fractional`: the objects that tell its scale and size it.
    fractional: Option<(WpFractionalScaleV1, WpViewport)>,
}

/// A window with a name (`d open`), and its xdg_dialog object, if it has one.
struct Named {
    win: Win,
    dialog: Option<XdgDialogV1>,
}

/// Windows by name, which may be dialogs of one another, of the main window or
/// of another client's (`d ...`), and windows' handles.
#[derive(Default)]
struct Dialogs {
    windows: std::collections::HashMap<String, Named>,
    exported: Vec<(String, ZxdgExportedV2)>,
    imported: std::collections::HashMap<String, ZxdgImportedV2>,
    /// xdg_dialog objects whose window has gone (`d close NAME keep`, `d again`).
    old: Vec<XdgDialogV1>,
}

impl Dialogs {
    fn mark(&mut self, cx: &Ctx, name: &str, is_modal: bool) {
        let d = self.windows.get_mut(name).unwrap();
        let toplevel = &d.win.toplevel;
        let o = d.dialog.get_or_insert_with(|| {
            let m: XdgWmDialogV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_wm_dialog_v1");
            let o = m.get_xdg_dialog(toplevel, &cx.qh, ());
            m.destroy();
            o
        });
        if is_modal { o.set_modal() } else { o.unset_modal() }
    }

    fn command(&mut self, cx: &mut Ctx, main: Option<&Win>, a: &[&str]) -> String {
        let surface = |all: &Self, name: &str| if name == "main" { main.unwrap().surface.clone() } else { all.windows[name].win.surface.clone() };
        let toplevel = |all: &Self, name: &str| if name == "main" { main.unwrap().toplevel.clone() } else { all.windows[name].win.toplevel.clone() };
        match a {
            // `modal`, `over=NAME`, `via=IMPORT`; `later`: not shown yet;
            // `again`: a new window on the surface of the one with that name,
            // whose xdg_dialog object is kept.
            ["open", name, w, h, rgb, flags @ ..] => {
                let has = |f: &str| flags.contains(&f);
                let with = |f: &str| flags.iter().find_map(|x| x.strip_prefix(f));
                let surface = match self.windows.remove(*name).filter(|_| has("again")) {
                    None => cx.compositor.create_surface(&cx.qh, ()),
                    Some(d) => {
                        self.old.extend(d.dialog);
                        d.win.toplevel.destroy();
                        d.win.xdg.destroy();
                        d.win.surface.attach(None, 0, 0);
                        d.win.surface.commit();
                        d.win.surface
                    }
                };
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let top = xdg.get_toplevel(&cx.qh, ());
                top.set_title(name.to_string());
                top.set_app_id("org.rouge.CompositorProbe".into());
                if let Some(over) = with("over=") {
                    top.set_parent(Some(&toplevel(self, over)));
                }
                if let Some(i) = with("via=") {
                    self.imported[i].set_parent_of(&surface);
                }
                let mut win = Win {
                    surface, xdg, toplevel: top, w: w.parse().unwrap(), h: h.parse().unwrap(), rgb: u32::from_str_radix(rgb, 16).unwrap(),
                    decoration: None, shape: None, kde: None, child: None, many: Vec::new(), draw: Draw::One, fractional: None,
                };
                if has("server") {
                    let m: ZxdgDecorationManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("decoration manager");
                    let d = m.get_toplevel_decoration(&win.toplevel, &cx.qh, ());
                    d.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
                    win.decoration = Some(d);
                }
                self.windows.insert(name.to_string(), Named { win, dialog: None });
                if has("modal") {
                    self.mark(cx, name, true);
                }
                if !has("later") {
                    cx.map(&mut self.windows.get_mut(*name).unwrap().win, false);
                }
                "ok".into()
            }
            // Drawn at another size of its own, with nothing asked of it.
            ["size", name, w, h] => {
                let win = &mut self.windows.get_mut(*name).unwrap().win;
                (win.w, win.h) = (w.parse().unwrap(), h.parse().unwrap());
                cx.draw(win);
                win.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            // Many small windows with these flags, shown together: over the
            // main one, each over the last (`chain`), or over none (`alone`).
            ["many", n, flags @ ..] => {
                let n: usize = n.parse().unwrap();
                for i in 0..n {
                    let name = format!("m{i}");
                    let over = if i > 0 && flags.contains(&"chain") { format!("over=m{}", i - 1) } else { "over=main".into() };
                    let mut all = vec!["open", &name, "40", "30", "8855aa", "later"];
                    all.extend((!flags.contains(&"alone") && !flags.contains(&"chain")).then_some(over.as_str()));
                    all.extend(flags);
                    self.command(cx, main, &all);
                    let win = &mut self.windows.get_mut(&name).unwrap().win;
                    win.surface.commit();
                    if flags.contains(&"chain") {
                        // A parent is one that is shown.
                        cx.roundtrip();
                        self.command(cx, main, &["over", &name, over.trim_start_matches("over=")]);
                    }
                    if flags.contains(&"chain") || i % 100 == 99 || i == n - 1 {
                        cx.roundtrip();
                        for j in if flags.contains(&"chain") { i } else { i / 100 * 100 }..=i {
                            let win = &mut self.windows.get_mut(&format!("m{j}")).unwrap().win;
                            cx.draw(win);
                            win.surface.commit();
                        }
                        cx.roundtrip();
                    }
                }
                "ok".into()
            }
            // `w h`: at that size, not the one it had.
            ["show", name, size @ ..] => {
                if let [w, h] = size {
                    let win = &mut self.windows.get_mut(*name).unwrap().win;
                    (win.w, win.h) = (w.parse().unwrap(), h.parse().unwrap());
                }
                cx.map(&mut self.windows.get_mut(*name).unwrap().win, false);
                "ok".into()
            }
            // Drawn at the size it was last told.
            ["fit", name] => {
                // What was asked of it meanwhile is read first.
                cx.told();
                let wn = &mut self.windows.get_mut(*name).unwrap().win;
                (wn.w, wn.h) = cx.state.size;
                cx.draw(wn);
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["hide", name] => {
                let s = &self.windows[*name].win.surface;
                s.attach(None, 0, 0);
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["activate", name, token] => {
                let act: XdgActivationV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_activation_v1");
                act.activate(token.to_string(), &surface(self, name));
                act.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["over", name, over] => {
                let top = toplevel(self, name);
                top.set_parent((*over != "none").then(|| toplevel(self, over)).as_ref());
                cx.roundtrip();
                "ok".into()
            }
            ["over-flood", name, over, n] => {
                let (top, over) = (toplevel(self, name), toplevel(self, over));
                for i in 0..n.parse::<u32>().unwrap() {
                    top.set_parent((i % 2 == 1).then_some(&over));
                }
                cx.roundtrip();
                "ok".into()
            }
            // The same request by an app over and over: `modal` or `zoom`, on
            // and off; `climb`, a parent above the last, `t0`, `t1` and so on.
            ["flood", what, name, n] => {
                if *what == "modal" {
                    self.mark(cx, name, false);
                }
                if *what == "show" {
                    for i in 0..n.parse::<u32>().unwrap() {
                        self.windows[&format!("s{i}")].win.surface.commit();
                    }
                }
                cx.roundtrip();
                let top = toplevel(self, name);
                for i in 0..n.parse::<u32>().unwrap() {
                    if ["show", "close"].contains(what) {
                        // `s0`, `s1` and so on, opened `later`.
                        let name = format!("s{i}");
                        if *what == "close" {
                            let Named { win, dialog } = self.windows.remove(&name).unwrap();
                            dialog.iter().for_each(XdgDialogV1::destroy);
                            win.toplevel.destroy();
                            win.xdg.destroy();
                            win.surface.destroy();
                        } else {
                            let win = &mut self.windows.get_mut(&name).unwrap().win;
                            cx.draw(win);
                            win.surface.commit();
                        }
                        continue;
                    }
                    match (*what, i % 2 == 0) {
                        ("modal", on) => self.mark(cx, name, on),
                        ("zoom", true) => top.set_maximized(),
                        ("zoom", false) => top.unset_maximized(),
                        ("climb", _) => top.set_parent(Some(&toplevel(self, &format!("t{i}")))),
                        _ => return format!("unknown: {what}"),
                    }
                }
                cx.roundtrip();
                "ok".into()
            }
            // A second xdg_dialog object for one window: an error of the protocol.
            ["twice", name] => {
                self.mark(cx, name, true);
                let m: XdgWmDialogV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_wm_dialog_v1");
                m.get_xdg_dialog(&toplevel(self, name), &cx.qh, ());
                let r = cx.queue.roundtrip(&mut cx.state).is_err();
                (if r { "the connection ended" } else { "ok" }).into()
            }
            ["mark", name, how] => {
                self.mark(cx, name, *how == "modal");
                cx.roundtrip();
                "ok".into()
            }
            ["unmark", name] => {
                if let Some(o) = self.windows.get_mut(*name).unwrap().dialog.take() {
                    o.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            // The objects of windows that have gone are used, and destroyed.
            ["old", how @ ("mark" | "unmark")] => {
                for o in &self.old {
                    if *how == "mark" { o.set_modal() } else { o.unset_modal() }
                }
                cx.roundtrip();
                "ok".into()
            }
            ["old"] => {
                for o in self.old.drain(..) {
                    o.set_modal();
                    o.unset_modal();
                    o.set_modal();
                    o.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["close", name, how @ ..] => {
                let d = self.windows.remove(*name).unwrap();
                match d.dialog {
                    Some(o) if how == ["keep"] => self.old.push(o),
                    Some(o) => o.destroy(),
                    None => {}
                }
                if let Some(o) = d.win.decoration {
                    o.destroy();
                }
                d.win.toplevel.destroy();
                d.win.xdg.destroy();
                d.win.surface.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["export", name, n @ ..] => {
                let m: ZxdgExporterV2 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("zxdg_exporter_v2");
                let s = surface(self, name);
                let n: usize = n.first().map_or(1, |n| n.parse().unwrap());
                let made: Vec<_> = (0..n).map(|_| m.export_toplevel(&s, &cx.qh, ())).collect();
                cx.roundtrip();
                m.destroy();
                let handles = std::mem::take(&mut cx.state.handles);
                self.exported.extend(handles.iter().cloned().zip(made));
                format!("handles {}", handles.join(" "))
            }
            ["unexport", handle] => {
                self.exported.retain(|(h, o)| {
                    if *handle == "all" || h == handle {
                        o.destroy();
                    }
                    *handle != "all" && h != handle
                });
                cx.roundtrip();
                "ok".into()
            }
            ["import", name, handle, n @ ..] => {
                let m: ZxdgImporterV2 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("zxdg_importer_v2");
                let n: usize = n.first().map_or(1, |n| n.parse().unwrap());
                for i in 0..n {
                    let name = if n == 1 { name.to_string() } else { format!("{name}{i}") };
                    self.imported.insert(name, m.import_toplevel(handle.to_string(), &cx.qh, ()));
                }
                cx.roundtrip();
                m.destroy();
                "ok".into()
            }
            ["unimport", name] => {
                self.imported.remove(*name).unwrap().destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["ended"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let mut names: Vec<&str> = self.imported.iter().filter(|(_, o)| cx.state.ended.contains(&o.id())).map(|(n, _)| n.as_str()).collect();
                names.sort();
                format!("ended {} of {}: {}", names.len(), self.imported.len(), names.join(","))
            }
            ["via", name, import] => {
                self.imported[*import].set_parent_of(&surface(self, name));
                cx.roundtrip();
                "ok".into()
            }
            // A surface that is no window's: an error of the protocol.
            ["wrong", what, import @ ..] => {
                let s = cx.compositor.create_surface(&cx.qh, ());
                if *what == "export" {
                    let m: ZxdgExporterV2 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("zxdg_exporter_v2");
                    m.export_toplevel(&s, &cx.qh, ());
                } else {
                    self.imported[import[0]].set_parent_of(&s);
                }
                let r = cx.queue.roundtrip(&mut cx.state).is_err();
                (if r { "the connection ended" } else { "ok" }).into()
            }
            _ => format!("unknown: d {}", a.join(" ")),
        }
    }
}

struct Popup {
    surface: WlSurface,
    xdg: XdgSurface,
    popup: XdgPopup,
    /// `popup ... fractional`: its fractional scale object.
    fractional: Option<WpFractionalScaleV1>,
}

impl Popup {
    /// Its role destroyed, then its bare surface committed with no buffer.
    fn hide(self) -> WlSurface {
        self.popup.destroy();
        self.xdg.destroy();
        self.surface.attach(None, 0, 0);
        self.surface.commit();
        self.surface
    }
}

struct Ctx {
    conn: Connection,
    queue: EventQueue<State>,
    qh: QueueHandle<State>,
    globals: GlobalList,
    compositor: WlCompositor,
    wm: XdgWmBase,
    shm: WlShm,
    state: State,
}

/// Maps the files named in `PROBE_MAPS` (a colon between two) for as long as
/// the probe lives, as a program has its toolkit's library (T755).
fn map_files() {
    use std::os::fd::AsRawFd;
    let Ok(files) = std::env::var("PROBE_MAPS") else { return };
    for name in files.split(':') {
        let f = std::fs::File::open(name).expect(name);
        // SAFETY: a new private mapping of a file, never read or unmapped.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
        assert!(at != libc::MAP_FAILED, "{name}: {}", std::io::Error::last_os_error());
    }
}

/// A picture whose first `high` rows are `top` and the others `rest` (RRGGBB), committed as new from
/// row `y` on for `h` rows (`bands`).
fn banded(cx: &Ctx, wn: &Win, high: i32, top: &str, rest: &str, (y, h): (i32, i32)) {
    let word = |c: &str| (0xff00_0000 | u32::from_str_radix(c, 16).unwrap()).to_le_bytes();
    let row = |c: &str| word(c).repeat(wn.w as usize);
    let px = [row(top).repeat(high as usize), row(rest).repeat((wn.h - high) as usize)].concat();
    let buf = cx.buffer_as(wn.w, wn.h, &px, wl_shm::Format::Xrgb8888);
    wn.surface.attach(Some(&buf), 0, 0);
    wn.surface.damage_buffer(0, y, wn.w, h);
    wn.surface.commit();
}

/// One pixel of `paint`'s pictures, XRGB: thin stripes of two widths and colors; noise; white
/// strokes a pixel and two wide on black, as small text is; a smooth dark gradient; a red half beside a
/// blue one, and red bands above and below blue.
fn painted(kind: &str, x: i32, y: i32, w: i32) -> u32 {
    let hash = |a: i32, b: i32| (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77).rotate_left(13);
    match kind {
        "stripes" if (y / 160) % 2 == 0 => {
            if x.rem_euclid(6) < 3 { 0xff_ffff } else { 0x00_0000 }
        }
        "stripes" => {
            if x.rem_euclid(94) < 47 { 0xe0_2020 } else { 0x10_30c0 }
        }
        "noise" => hash(x, y).wrapping_mul(0x2545_f491) >> 8,
        "text" => {
            // Lines of letters 7 wide and 11 high, each a few strokes of its own.
            let (col, row, cx, cy) = (x.div_euclid(9), y / 18, x.rem_euclid(9), y % 18);
            let strokes = hash(col, row).wrapping_mul(0x2545_f491) >> 20;
            let ink = cx < 7 && cy < 11 && ((strokes & 1 != 0 && cx < 2) || (strokes & 2 != 0 && cy == 0) || (strokes & 4 != 0 && cy == 5) || (strokes & 8 != 0 && cx == 5) || (strokes & 16 != 0 && cx == cy / 2));
            if ink { 0xff_ffff } else { 0x00_0000 }
        }
        "halves" => {
            if x < 400 { 0xe0_2020 } else { 0x10_30c0 }
        }
        // Across instead of down: red 60 from the top and from 540 on, blue between.
        "bands" => {
            if (60..540).contains(&y) { 0x10_30c0 } else { 0xe0_2020 }
        }
        _ => {
            let v = (8 + x.max(0) * 40 / w.max(1)) as u32;
            v << 16 | v << 8 | (v + v / 4)
        }
    }
}

/// The clock of wp_presentation (CLOCK_MONOTONIC here), in ms.
fn monotonic_ms() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec of ours.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as f64 * 1000.0 + t.tv_nsec as f64 / 1e6
}

fn main() {
    map_files();
    let conn = Connection::connect_to_env().expect("connect to the compositor");
    let (globals, queue) = registry_queue_init::<State>(&conn).expect("registry");
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).expect("wl_compositor");
    let wm: XdgWmBase = globals.bind(&qh, 1..=6, ()).expect("xdg_wm_base");
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).expect("wl_shm");
    let seat: WlSeat = globals.bind(&qh, 1..=if std::env::var_os("PROBE_V120").is_some() { 8 } else { 7 }, ()).expect("wl_seat");
    let mut cx = Ctx { conn, queue, qh, globals, compositor, wm, shm, state: State { seat: Some(seat), ..State::default() } };
    cx.roundtrip();

    let mut win: Option<Win> = None;
    // More windows of the same connection (`extra`), kept mapped.
    let mut extras: Vec<Win> = Vec::new();
    let mut popup: Option<Popup> = None;
    // A popup of `popup` (`submenu`).
    let mut submenu: Option<Popup> = None;
    // A popup of `submenu` (`subsub`).
    let mut subsub: Option<Popup> = None;
    // `popup-hide`: the hidden popup's surface, for `popup-over`.
    let mut kept: Option<WlSurface> = None;
    // Windows by name, and windows' handles (`d ...`).
    let mut dialogs = Dialogs::default();
    // `capture`: each surface's object, with the surface: a new popup gets a new one.
    let mut captures: std::collections::HashMap<String, (WlSurface, RougeCaptureV1)> = Default::default();
    let mut sessions = Sessions::default();
    let mut quits = quits::Quits::default();
    let mut texts = text::Texts::default();
    // The card, once opened for drawing (`card`).
    let mut card: Option<card::Card> = None;
    // Drags started (`drag`): their sources and devices, kept alive.
    let mut drags = Vec::new();
    let mut layers: std::collections::HashMap<String, (WlSurface, ZwlrLayerSurfaceV1)> = Default::default();
    let mut notices: std::collections::HashMap<String, ExtIdleNotificationV1> = Default::default();
    let mut keepers: Vec<ZwpIdleInhibitorV1> = Vec::new();
    let mut asks: Vec<RougeAwakeAskV1> = Vec::new();
    let mut parents: Vec<RougeParentV1> = Vec::new();
    let mut menus: Vec<OrgKdeKwinAppmenu> = Vec::new();
    let args: Vec<String> = std::env::args().collect();
    let (input_fd, mut output): (OwnedFd, Box<dyn std::io::Write>) = match args.get(1).map(String::as_str) {
        Some("--connect") => {
            let s = std::os::unix::net::UnixStream::connect(&args[2]).expect("connect to the check");
            (OwnedFd::from(s.try_clone().unwrap()), Box::new(s))
        }
        _ => (std::io::stdin().as_fd().try_clone_to_owned().unwrap(), Box::new(std::io::stdout())),
    };
    let mut frozen = false;
    // The focused window's feed, when started as a piece of the shell
    // (the compositor's feed.rs): read only when asked (`feed`). Or the line of
    // the piece that draws the locked screen (lock_program.rs), which has no feed.
    let mut feed: Option<std::fs::File> = std::env::var("ROUGE_SHELL_FEED").or_else(|_| std::env::var("ROUGE_SHELL_LOCK")).or_else(|_| std::env::var("ROUGE_SHELL_SETUP")).ok().and_then(|v| v.parse::<i32>().ok()).map(|fd| {
        // SAFETY: the descriptor the compositor handed us, ours from now on.
        let f = unsafe { std::fs::File::from_raw_fd(fd) };
        // SAFETY: fcntl on that descriptor.
        unsafe { libc::fcntl(fd, libc::F_SETFL, libc::fcntl(fd, libc::F_GETFL) | libc::O_NONBLOCK) };
        f
    });
    let (mut feed_buf, mut feed_lines, mut feed_eof): (Vec<u8>, Vec<String>, bool) = (Vec::new(), Vec::new(), false);
    loop {
        if !frozen {
            cx.wait_input(input_fd.as_raw_fd());
        }
        let Some(line) = read_line(input_fd.as_raw_fd()) else { break };
        let a: Vec<&str> = line.split_whitespace().collect();
        // What answers from the events heard, or sends back what it heard (a serial), reads first what
        // was sent before the command (T2437): the control socket answers a check before the events
        // of that turn are on their way here. Not while frozen, when nothing is to be read.
        let hears_first = a.first().is_some_and(|c| {
            matches!(*c, "token" | "pings" | "maximize" | "unmaximize" | "toggle-maximize" | "fullscreen")
                || matches!(*c, "decoration" | "decoration-toggle")
                || matches!(*c, "cursor" | "cursor-shape" | "cursor-xcursor" | "cursor-hot" | "cursor-hide" | "cursor-tree")
                || matches!(*c, "copy" | "copy-own" | "copy-files" | "copy-none" | "copy-picture" | "keep-offers")
        });
        if !frozen && hears_first {
            let _ = cx.queue.roundtrip(&mut cx.state);
        }
        let answer = match a.as_slice() {
            ["toplevel", w, h, rgb, flags @ ..] => {
                let (w, h, rgb) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let surface = cx.compositor.create_surface(&cx.qh, ());
                if let Some((service, path)) = flags.iter().find_map(|f| f.strip_prefix("menus=")?.split_once(',')) {
                    let m: OrgKdeKwinAppmenuManager = cx.globals.bind(&cx.qh, 2..=2, ()).expect("org_kde_kwin_appmenu_manager");
                    menus.push(m.create(&surface, &cx.qh, ()));
                    menus.last().unwrap().set_address(service.into(), path.into());
                    m.release();
                }
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let toplevel = xdg.get_toplevel(&cx.qh, ());
                toplevel.set_title("probe".into());
                toplevel.set_app_id(flags.iter().find_map(|f| f.strip_prefix("app=")).unwrap_or("org.rouge.CompositorProbe").into());
                if flags.contains(&"maximized") {
                    toplevel.set_maximized();
                }
                if flags.contains(&"fullscreen") {
                    toplevel.set_fullscreen(None);
                }
                let draw = if flags.contains(&"whole") {
                    Draw::Whole
                } else if flags.contains(&"fractional") {
                    Draw::Fractional
                } else if flags.contains(&"pattern") {
                    Draw::OnePattern
                } else {
                    Draw::One
                };
                let fractional = (draw == Draw::Fractional).then(|| {
                    let m: WpFractionalScaleManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("fractional scale manager");
                    let v: WpViewporter = cx.globals.bind(&cx.qh, 1..=1, ()).expect("viewporter");
                    (m.get_fractional_scale(&surface, &cx.qh, ()), v.get_viewport(&surface, &cx.qh, ()))
                });
                let mut wn = Win { surface, xdg, toplevel, w, h, rgb, decoration: None, shape: None, kde: None, child: None, many: Vec::new(), draw, fractional };
                cx.state.use_bounds = flags.contains(&"bounds");
                cx.state.within = flags.contains(&"within");
                cx.state.min = flags
                    .iter()
                    .find_map(|f| f.strip_prefix("min=")?.split_once('x'))
                    .map_or((0, 0), |(w, h)| (w.parse().unwrap(), h.parse().unwrap()));
                if cx.state.min != (0, 0) {
                    wn.toplevel.set_min_size(cx.state.min.0, cx.state.min.1);
                }
                cx.state.bounds = None;
                // A server frame asked for before the first commit.
                if flags.contains(&"server") || flags.contains(&"either") {
                    let m: ZxdgDecorationManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("decoration manager");
                    let d = m.get_toplevel_decoration(&wn.toplevel, &cx.qh, ());
                    if flags.contains(&"server") {
                        d.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
                    }
                    wn.decoration = Some(d);
                }
                if flags.contains(&"nobuffer") {
                    cx.asked_for(&wn.surface);
                    cx.state.configured = false;
                    wn.surface.commit();
                    while !cx.state.configured {
                        cx.dispatch_for(Duration::from_millis(50));
                    }
                } else {
                    cx.map(&mut wn, flags.contains(&"feedback"));
                }
                win = Some(wn);
                "ok".to_string()
            }
            ["extra", n, w, h, rgb, more @ ..] => {
                let (n, w, h, rgb): (usize, i32, i32, u32) = (n.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                // `newbind`: on a second xdg_wm_base of this connection.
                let wm: XdgWmBase = if more.contains(&"newbind") { cx.globals.bind(&cx.qh, 1..=6, ()).expect("xdg_wm_base") } else { cx.wm.clone() };
                for _ in 0..n {
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    let xdg = wm.get_xdg_surface(&surface, &cx.qh, ());
                    let toplevel = xdg.get_toplevel(&cx.qh, ());
                    toplevel.set_title("probe extra".into());
                    if let Some(id) = more.iter().find_map(|o| o.strip_prefix("app=")) {
                        toplevel.set_app_id(id.into());
                    }
                    if more.contains(&"child") {
                        toplevel.set_parent(win.as_ref().map(|w| &w.toplevel));
                    }
                    let mut wn = Win { surface, xdg, toplevel, w, h, rgb, decoration: None, shape: None, kde: None, child: None, many: Vec::new(), draw: Draw::One, fractional: None };
                    cx.state.show_token = more.iter().find_map(|o| o.strip_prefix("token=")).map(str::to_string);
                    cx.map(&mut wn, false);
                    extras.push(wn);
                }
                format!("extras {}", extras.len())
            }
            ["d", rest @ ..] => dialogs.command(&mut cx, win.as_ref(), rest),
            ["capture", on, rest @ ..] => {
                let surface = match *on {
                    "win" => win.as_ref().unwrap().surface.clone(),
                    "sub" => win.as_ref().unwrap().child.as_ref().expect("a subsurface first").0.clone(),
                    "popup" => popup.as_ref().expect("a popup first").surface.clone(),
                    "submenu" => submenu.as_ref().expect("a submenu first").surface.clone(),
                    _ => match on.strip_prefix("layer:") {
                        Some(name) => layers[name].0.clone(),
                        None => dialogs.windows[*on].win.surface.clone(),
                    },
                };
                let mgr: RougeCaptureManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("capture manager");
                if captures.get(*on).is_some_and(|(of, _)| *of != surface) {
                    captures.remove(*on).unwrap().1.destroy();
                }
                let object = captures.entry(on.to_string()).or_insert_with(|| (surface.clone(), mgr.get_capture(&surface, &cx.qh, ()))).1.clone();
                let region = |rects: Vec<[i32; 4]>| {
                    let r = cx.compositor.create_region(&cx.qh, ());
                    rects.iter().for_each(|&[x, y, w, h]| r.add(x, y, w, h));
                    r
                };
                match rest {
                    ["set", whole, nums @ ..] => {
                        let n: Vec<i32> = nums.iter().map(|v| v.parse().unwrap()).collect();
                        let r = (!n.is_empty()).then(|| region(n.as_chunks::<4>().0.to_vec()));
                        object.set_hidden(r.as_ref(), whole.parse().unwrap());
                        r.iter().for_each(|r| r.destroy());
                    }
                    ["many", n] => {
                        let r = region((0..n.parse().unwrap()).map(|i| [i, 0, 1, 1]).collect());
                        object.set_hidden(Some(&r), 0);
                        r.destroy();
                    }
                    ["commit"] => surface.commit(),
                    ["destroy"] => {
                        object.destroy();
                        captures.remove(*on);
                    }
                    ["second"] => {
                        mgr.get_capture(&surface, &cx.qh, ());
                    }
                    _ => panic!("bad capture command"),
                }
                mgr.destroy();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["capture-many", n] => {
                let mgr: RougeCaptureManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("capture manager");
                for _ in 0..n.parse::<usize>().unwrap() {
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    mgr.get_capture(&surface, &cx.qh, ());
                }
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["s", rest @ ..] => sessions.command(&mut cx, rest),
            ["q", rest @ ..] => quits.command(rest),
            ["t", rest @ ..] => texts.command(&mut cx, win.as_ref(), rest),
            ["drag-left"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("left {}", cx.state.drag_left)
            }
            ["dragged"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("over {} dropped {}", cx.state.dragged.0, cx.state.dragged.1)
            }
            ["unmap", what @ ..] => {
                let wn = win.as_ref().unwrap();
                wn.surface.attach(None, 0, 0);
                wn.surface.commit();
                if what == ["popup"]
                    && let Some(p) = popup.take()
                {
                    cx.state.material_popup = None;
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["remap"] => {
                cx.map(win.as_mut().unwrap(), false);
                "ok".into()
            }
            // Up to its first picture, which is then any command's that draws one.
            ["remap", "bare"] => {
                cx.state.configured = false;
                win.as_ref().unwrap().surface.commit();
                while !cx.state.configured {
                    cx.dispatch_for(Duration::from_millis(50));
                }
                "ok".into()
            }
            ["unmaximize"] => {
                let before = cx.state.configures;
                win.as_ref().unwrap().toplevel.unset_maximized();
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["maximize"] => {
                let before = cx.state.configures;
                win.as_ref().unwrap().toplevel.set_maximized();
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["decoration", mode @ ..] => {
                let wn = win.as_mut().unwrap();
                if wn.decoration.is_none() {
                    let m: ZxdgDecorationManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("decoration manager");
                    wn.decoration = Some(m.get_toplevel_decoration(&wn.toplevel, &cx.qh, ()));
                    cx.roundtrip();
                }
                let (before, dbefore) = (cx.state.configures, cx.state.decorations);
                let d = wn.decoration.as_ref().unwrap();
                match mode {
                    ["either"] => d.unset_mode(),
                    ["server"] => d.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide),
                    _ => d.set_mode(zxdg_toplevel_decoration_v1::Mode::ClientSide),
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                // As a client does: the acknowledged state applies at a commit.
                wn.surface.commit();
                cx.roundtrip();
                format!("configures {} decorations {}", cx.state.configures - before, cx.state.decorations - dbefore)
            }
            ["decoration-toggle", n] => {
                // N set_mode requests, server and client in turn, with no
                // commit: "configures C", the configures that came.
                let wn = win.as_mut().unwrap();
                if wn.decoration.is_none() {
                    let m: ZxdgDecorationManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("decoration manager");
                    wn.decoration = Some(m.get_toplevel_decoration(&wn.toplevel, &cx.qh, ()));
                }
                let before = cx.state.configures;
                for i in 0..n.parse::<u32>().unwrap() {
                    let mode = if i % 2 == 0 { zxdg_toplevel_decoration_v1::Mode::ServerSide } else { zxdg_toplevel_decoration_v1::Mode::ClientSide };
                    wn.decoration.as_ref().unwrap().set_mode(mode);
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["minimize"] => {
                win.as_ref().unwrap().toplevel.set_minimized();
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                "ok".into()
            }
            ["can-minimize"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("can {}", cx.state.can_minimize as u8)
            }
            ["fullscreen", on] => {
                let wn = win.as_ref().unwrap();
                let before = cx.state.configures;
                if *on == "on" {
                    wn.toplevel.set_fullscreen(None);
                } else {
                    wn.toplevel.unset_fullscreen();
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["order"] => {
                // What came since the last `order`, in the order it came.
                cx.dispatch_for(Duration::from_millis(50));
                let o = std::mem::take(&mut cx.state.order);
                format!("order {}", if o.is_empty() { "-".to_string() } else { o.join(" ") })
            }
            ["configures"] => {
                cx.dispatch_for(Duration::from_millis(50));
                format!("configures {}", cx.state.configures)
            }
            ["states"] => {
                cx.dispatch_for(Duration::from_millis(50));
                let (m, f) = cx.state.last_states;
                format!("states max {} full {} size {} {}", m as u8, f as u8, cx.state.size.0, cx.state.size.1)
            }
            ["buffer", w, h] => {
                // A buffer of this size, whatever the configure said.
                let (w, h): (i32, i32) = (w.parse().unwrap(), h.parse().unwrap());
                let wn = win.as_mut().unwrap();
                (wn.w, wn.h) = (w, h);
                let buf = cx.buffer(w, h, wn.rgb);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.damage_buffer(0, 0, w, h);
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["repaint", format @ ("argb" | "xrgb"), word] => {
                let word = u32::from_str_radix(word, 16).unwrap();
                let format = if *format == "argb" { wl_shm::Format::Argb8888 } else { wl_shm::Format::Xrgb8888 };
                let wn = win.as_ref().unwrap();
                let px = word.to_le_bytes().repeat((wn.w * wn.h) as usize);
                let buf = cx.buffer_as(wn.w, wn.h, &px, format);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.damage_buffer(0, 0, wn.w, wn.h);
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["bands", high, top, rest, y, h] => {
                let wn = win.as_ref().unwrap();
                banded(&cx, wn, high.parse().unwrap(), top, rest, (y.parse().unwrap(), h.parse().unwrap()));
                cx.roundtrip();
                "ok".into()
            }
            ["bands-for", ms, high, a, b, rest] => {
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                let mut n = 0;
                while Instant::now() < end {
                    let wn = win.as_ref().unwrap();
                    banded(&cx, wn, high.parse().unwrap(), if n % 2 == 0 { a } else { b }, rest, (0, wn.h));
                    cx.roundtrip();
                    n += 1;
                    std::thread::sleep(Duration::from_millis(20));
                }
                format!("done {n}")
            }
            ["paint", kind, shift] => {
                // What a blur is judged over (test/headless-check.py, `blur_look`), its content
                // moved `shift` pixels to the left.
                let shift: i32 = shift.parse().unwrap();
                let wn = win.as_ref().unwrap();
                let mut px = Vec::with_capacity((wn.w * wn.h * 4) as usize);
                for y in 0..wn.h {
                    for x in 0..wn.w {
                        px.extend_from_slice(&painted(kind, x + shift, y, wn.w).to_le_bytes());
                    }
                }
                let buf = cx.buffer_as(wn.w, wn.h, &px, wl_shm::Format::Xrgb8888);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.damage_buffer(0, 0, wn.w, wn.h);
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["cursor-shape", name] => {
                // A standard shape by its CSS name (cursor-shape-v1), set now
                // and at each enter.
                const NAMES: [&str; 34] = [
                    "default", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text", "vertical-text", "alias",
                    "copy", "move", "no-drop", "not-allowed", "grab", "grabbing", "e-resize", "n-resize", "ne-resize", "nw-resize",
                    "s-resize", "se-resize", "sw-resize", "w-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize",
                    "col-resize", "row-resize", "all-scroll", "zoom-in", "zoom-out",
                ];
                let i = NAMES.iter().position(|n| n == name).expect("a cursor-shape name");
                let shape = wp_cursor_shape_device_v1::Shape::try_from(i as u32 + 1).unwrap();
                if cx.state.cursor_shape.is_none() {
                    let m: WpCursorShapeManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("cursor shape manager");
                    let d = m.get_pointer(cx.state.pointer.as_ref().unwrap(), &cx.qh, ());
                    cx.state.cursor_shape = Some((d, shape));
                }
                let d = cx.state.cursor_shape.as_ref().unwrap().0.clone();
                cx.state.cursor_shape = Some((d.clone(), shape));
                cx.state.cursor = None;
                d.set_shape(cx.state.enter_serial, shape);
                cx.roundtrip();
                "ok".into()
            }
            ["cursor", rgb] => {
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let c = u32::from_str_radix(rgb, 16).unwrap() | 0xff00_0000;
                cx.state.cursor_px = Some((16, 16, c.to_le_bytes().repeat(16 * 16)));
                let buf = cx.buffer(16, 16, u32::from_str_radix(rgb, 16).unwrap());
                surface.attach(Some(&buf), 0, 0);
                surface.damage_buffer(0, 0, 16, 16);
                surface.commit();
                if let Some(p) = &cx.state.pointer {
                    p.set_cursor(cx.state.enter_serial, Some(&surface), 0, 0);
                }
                cx.state.cursor = Some(surface);
                if let Some((d, _)) = cx.state.cursor_shape.take() {
                    d.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["cursor-xcursor", file, nominal, frame, style, rest @ ..] => {
                let (nominal, frame): (u32, usize) = (nominal.parse().unwrap(), frame.parse().unwrap());
                let (flip, turned, cut) = (rest.contains(&"flip"), rest.contains(&"turned"), rest.contains(&"cut"));
                let d: Vec<i32> = rest.iter().filter_map(|s| s.parse().ok()).collect();
                let (dx, dy) = (d.first().copied().unwrap_or(0), d.get(1).copied().unwrap_or(0));
                let data = std::fs::read(file).expect("the Xcursor file");
                let u = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
                let mut found = Vec::new();
                for k in 0..u(12) as usize {
                    let pos = u(16 + k * 12 + 8) as usize;
                    if u(16 + k * 12) == 0xfffd_0002 && u(pos + 8) == nominal {
                        found.push(pos);
                    }
                }
                let pos = *found.get(frame).expect("no such frame");
                let (w, h, hx, hy) = (u(pos + 16) as i32, u(pos + 20) as i32, u(pos + 24) as i32, u(pos + 28) as i32);
                let mut px = data[pos + 36..pos + 36 + (w * h * 4) as usize].to_vec();
                if flip {
                    let mid = ((h / 2 * w + w / 2) * 4) as usize;
                    px[mid] ^= 1;
                }
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let buf = if cut { cx.buffer_cut(w, h, &px) } else { cx.buffer_of(w, h, &px) };
                cx.state.cursor_px = Some((w, h, px));
                if turned {
                    surface.set_buffer_transform(wayland_client::protocol::wl_output::Transform::_180);
                }
                let pt = |v: i32| (v as f64 * 24.0 / nominal as f64).round() as i32;
                let (hot_x, hot_y) = match *style {
                    "b1" => (hx, hy),
                    "b2" => {
                        surface.set_buffer_scale(2);
                        (hx / 2, hy / 2)
                    }
                    "vp" => {
                        let v: WpViewporter = cx.globals.bind(&cx.qh, 1..=1, ()).expect("viewporter");
                        let vp = v.get_viewport(&surface, &cx.qh, ());
                        vp.set_destination(pt(w), pt(h));
                        (pt(hx), pt(hy))
                    }
                    _ => panic!("style b1, b2 or vp"),
                };
                surface.attach(Some(&buf), 0, 0);
                surface.damage_buffer(0, 0, w, h);
                surface.commit();
                let (hot_x, hot_y) = (hot_x + dx, hot_y + dy);
                if let Some(p) = &cx.state.pointer {
                    p.set_cursor(cx.state.enter_serial, Some(&surface), hot_x, hot_y);
                }
                cx.state.cursor = Some(surface);
                if let Some((d, _)) = cx.state.cursor_shape.take() {
                    d.destroy();
                }
                if cut {
                    // Its pool cut: the compositor ends this client when it reads the cursor,
                    // with a protocol error. An expected end, said as such, not a panic.
                    match cx.queue.roundtrip(&mut cx.state) {
                        Ok(_) => format!("ok {w}x{h} hot {hot_x} {hot_y}"),
                        Err(e) => format!("ended as expected ({e})"),
                    }
                } else {
                    cx.roundtrip();
                    format!("ok {w}x{h} hot {hot_x} {hot_y}")
                }
            }
            [which @ ("cursor-frames" | "drag-frames"), ms] => {
                let s = if *which == "drag-frames" { &cx.state.icon } else { &cx.state.cursor };
                let s = s.clone().expect("a cursor or a drag icon");
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                let start = cx.state.done;
                while Instant::now() < end {
                    let before = cx.state.done;
                    s.frame(&cx.qh, ());
                    s.damage_buffer(0, 0, 1, 1);
                    s.commit();
                    while cx.state.done == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(5));
                    }
                }
                format!("done {}", cx.state.done - start)
            }
            ["cursor-hot", hx, hy] => {
                // The current cursor surface set again with this hot spot.
                let s = cx.state.cursor.clone().expect("a cursor surface");
                if let Some(p) = &cx.state.pointer {
                    p.set_cursor(cx.state.enter_serial, Some(&s), hx.parse().unwrap(), hy.parse().unwrap());
                }
                cx.roundtrip();
                "ok".into()
            }
            ["cursor-offset", dx, dy] => {
                // The last picture again in a new buffer, moved by
                // wl_surface.offset: the hot spot moves by minus the offset.
                let s = cx.state.cursor.clone().expect("a cursor surface");
                let (w, h, px) = cx.state.cursor_px.clone().expect("a cursor picture");
                let buf = cx.buffer_of(w, h, &px);
                s.offset(dx.parse().unwrap(), dy.parse().unwrap());
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["cursor-again"] => {
                let s = cx.state.cursor.clone().expect("a cursor surface");
                let (w, h, px) = cx.state.cursor_px.clone().expect("a cursor-xcursor picture");
                let buf = cx.buffer_of(w, h, &px);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(100));
                format!("released {}", cx.state.released)
            }
            ["cursor-hide"] => {
                if let Some(p) = &cx.state.pointer {
                    p.set_cursor(cx.state.enter_serial, None, 0, 0);
                }
                cx.state.cursor = None;
                if let Some((d, _)) = cx.state.cursor_shape.take() {
                    d.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["cursor-tree", rgb, hx, hy, rest @ ..] => {
                let rgb = u32::from_str_radix(rgb, 16).unwrap();
                let (hx, hy): (i32, i32) = (hx.parse().unwrap(), hy.parse().unwrap());
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                for at in rest.chunks(2) {
                    let (x, y): (i32, i32) = (at[0].parse().unwrap(), at[1].parse().unwrap());
                    let child = cx.compositor.create_surface(&cx.qh, ());
                    let ss = sc.get_subsurface(&child, &surface, &cx.qh, ());
                    ss.set_position(x, y);
                    let buf = cx.buffer(16, 16, rgb);
                    child.attach(Some(&buf), 0, 0);
                    child.damage_buffer(0, 0, 16, 16);
                    child.commit();
                }
                let buf = cx.buffer(16, 16, rgb);
                surface.attach(Some(&buf), 0, 0);
                surface.damage_buffer(0, 0, 16, 16);
                surface.commit();
                if let Some(p) = &cx.state.pointer {
                    p.set_cursor(cx.state.enter_serial, Some(&surface), hx, hy);
                }
                cx.state.cursor = Some(surface);
                cx.roundtrip();
                "ok".into()
            }
            ["input-empty"] => {
                let wn = win.as_ref().unwrap();
                let r = cx.compositor.create_region(&cx.qh, ());
                wn.surface.set_input_region(Some(&r));
                r.destroy();
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["ack-last"] => {
                cx.dispatch_for(Duration::from_millis(50));
                let before = cx.state.configures;
                if let Some((s, serial)) = cx.state.last_configure.clone() {
                    s.ack_configure(serial);
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["toggle-maximize", n] => {
                let before = cx.state.configures;
                let wn = win.as_ref().unwrap();
                for i in 0..n.parse::<u32>().unwrap() {
                    if i % 2 == 0 {
                        wn.toplevel.set_maximized();
                    } else {
                        wn.toplevel.unset_maximized();
                    }
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                format!("configures {}", cx.state.configures - before)
            }
            ["noack", on] => {
                cx.state.noack = *on == "on";
                "ok".into()
            }
            ["geometry", x, y, w, h] => {
                let wn = win.as_ref().unwrap();
                wn.xdg.set_window_geometry(x.parse().unwrap(), y.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap());
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["subsurface", x, y, w, h] => {
                let (x, y, w, h): (i32, i32, i32, i32) = (x.parse().unwrap(), y.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                let wn = win.as_mut().unwrap();
                let s = cx.compositor.create_surface(&cx.qh, ());
                let ss = sc.get_subsurface(&s, &wn.surface, &cx.qh, ());
                ss.set_position(x, y);
                ss.set_desync();
                let buf = cx.buffer(w, h, 0x777777);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                wn.surface.commit();
                wn.child = Some((s, ss));
                cx.roundtrip();
                "ok".into()
            }
            ["subsurfaces", n, x, y, w, h, rgb @ ..] => {
                // `n` children stacked at one place, one buffer shared,
                // applied with the parent's commit (synchronized): opaque
                // gray, or the color given (AARRGGBB: translucent).
                let rgb = rgb.first().map_or(0x777777, |v| u32::from_str_radix(v, 16).unwrap());
                let n: usize = n.parse().unwrap();
                let (x, y, w, h): (i32, i32, i32, i32) = (x.parse().unwrap(), y.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                let buf = cx.buffer(w, h, rgb);
                let wn = win.as_mut().unwrap();
                for _ in 0..n {
                    let s = cx.compositor.create_surface(&cx.qh, ());
                    let ss = sc.get_subsurface(&s, &wn.surface, &cx.qh, ());
                    ss.set_position(x, y);
                    s.attach(Some(&buf), 0, 0);
                    s.damage_buffer(0, 0, w, h);
                    s.commit();
                    wn.many.push((s, ss));
                    // A round trip now and then: the socket's buffer is not
                    // filled faster than the compositor reads it.
                    if wn.many.len().is_multiple_of(100) && cx.queue.roundtrip(&mut cx.state).is_err() {
                        break;
                    }
                }
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => format!("ok {}", wn.many.len()),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["crowd", n, side, step, own @ ..] => {
                // N synchronized children in each of its windows, in rows;
                // OWN: each window's own opaque region in so many columns.
                let (n, side, step): (i32, i32, i32) = (n.parse().unwrap(), side.parse().unwrap(), step.parse().unwrap());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                for wn in win.iter_mut().chain(&mut extras) {
                    let across = ((wn.w - side) / step + 1).max(1);
                    let down = ((wn.h - side) / step + 1).max(1);
                    for k in 0..n {
                        let s = cx.compositor.create_surface(&cx.qh, ());
                        let ss = sc.get_subsurface(&s, &wn.surface, &cx.qh, ());
                        ss.set_position(k % across * step, k / across % down * step);
                        wn.many.push((s, ss));
                    }
                    if let [n] = own {
                        let (n, region) = (n.parse::<i32>().unwrap(), cx.compositor.create_region(&cx.qh, ()));
                        for k in 0..n {
                            region.add(wn.w * k / n, 0, wn.w * (k + 1) / n - wn.w * k / n, wn.h);
                        }
                        wn.surface.set_opaque_region(Some(&region));
                        region.destroy();
                        // (With a picture: a region alone is not looked at.)
                        cx.draw(wn);
                    }
                    wn.surface.commit();
                    cx.roundtrip();
                }
                format!("ok {}", win.iter().chain(&extras).map(|wn| wn.many.len()).sum::<usize>())
            }
            ["crowd-frame", damages, opaque, rgb, frames] => {
                // Each child of each window drawn again, opaque in every
                // pixel though its buffer has alpha: all of it damaged, in
                // one piece or in 64, and a region of up to 64 that says less
                // than is so; then their parents' commits, and the first
                // window's callback.
                let (d, o): (i32, i32) = (damages.parse().unwrap(), opaque.parse().unwrap());
                let rgb = 0xff00_0000 | u32::from_str_radix(rgb, 16).unwrap();
                let bufs = [cx.buffer(128, 128, rgb), cx.buffer(128, 128, rgb)];
                let at = |k: i32| (k % 8 * 16, k / 8 % 8 * 16);
                let region = cx.compositor.create_region(&cx.qh, ());
                for (x, y) in (0..o).map(at) {
                    region.add(x, y, 8, 8);
                }
                let start = Instant::now();
                for f in 0..frames.parse::<usize>().unwrap() {
                    let before = cx.state.done;
                    for wn in win.iter().chain(&extras) {
                        for (k, (s, _)) in wn.many.iter().enumerate() {
                            s.attach(Some(&bufs[f % 2]), 0, 0);
                            let side = if d == 1 { 128 } else { 16 };
                            for (x, y) in (0..d).map(at) {
                                s.damage_buffer(x, y, side, side);
                            }
                            s.set_opaque_region((o > 0).then_some(&region));
                            s.commit();
                            // (Before the socket is full.)
                            if k % 16 == 15 {
                                cx.roundtrip();
                            }
                        }
                    }
                    win.as_ref().unwrap().surface.frame(&cx.qh, ());
                    for wn in win.iter().chain(&extras) {
                        wn.surface.commit();
                    }
                    let end = Instant::now() + Duration::from_secs(20);
                    while cx.state.done == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(2));
                    }
                }
                region.destroy();
                format!("ok ms {}", start.elapsed().as_millis())
            }
            ["child-frames", k, ms] => {
                // The K-th of `subsurfaces` asks a frame callback, and again
                // each time one comes, for MS.
                let wn = win.as_ref().unwrap();
                let s = &wn.many[k.parse::<usize>().unwrap()].0;
                let (d0, end) = (cx.state.done, Instant::now() + Duration::from_millis(ms.parse().unwrap()));
                let mut asked = 0;
                while Instant::now() < end {
                    if cx.state.done - d0 == asked {
                        s.frame(&cx.qh, ());
                        s.commit();
                        wn.surface.commit();
                        asked += 1;
                    }
                    cx.dispatch_for(Duration::from_millis(5));
                }
                format!("done {}", cx.state.done - d0)
            }
            ["child-hide", k] => {
                // The K-th of `subsurfaces` shows nothing from now on.
                let wn = win.as_ref().unwrap();
                let s = &wn.many[k.parse::<usize>().unwrap()].0;
                s.attach(None, 0, 0);
                s.commit();
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["child-claim", k, w, h, rgb] => {
                // The K-th of `subsurfaces` drawn again, WxH in this color,
                // and said to be opaque whatever the color is. (With a new
                // buffer: the compositor reads the region when one comes.)
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let wn = win.as_ref().unwrap();
                let s = &wn.many[k.parse::<usize>().unwrap()].0;
                let r = cx.compositor.create_region(&cx.qh, ());
                r.add(0, 0, w, h);
                s.set_opaque_region(Some(&r));
                let buf = cx.buffer(w, h, rgb);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["subsurface-size", w, h] => {
                let (w, h): (i32, i32) = (w.parse().unwrap(), h.parse().unwrap());
                let wn = win.as_ref().unwrap();
                let (s, _) = wn.child.as_ref().unwrap();
                let buf = cx.buffer(w, h, 0x777777);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                // Its own commit only: desynchronized, the parent does not commit.
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["retoplevel", how @ ..] => {
                // A new toplevel on the same surface: unmapped (unless
                // `mapped`: the role's objects destroyed while shown), the
                // role's objects destroyed, new ones made, mapped again.
                let wn = win.as_mut().unwrap();
                if how != ["mapped"] {
                    wn.surface.attach(None, 0, 0);
                    wn.surface.commit();
                }
                wn.shape = None;
                wn.decoration = None;
                wn.toplevel.destroy();
                wn.xdg.destroy();
                wn.xdg = cx.wm.get_xdg_surface(&wn.surface, &cx.qh, ());
                wn.toplevel = wn.xdg.get_toplevel(&cx.qh, ());
                wn.toplevel.set_title("probe".into());
                wn.toplevel.set_app_id("org.rouge.CompositorProbe".into());
                cx.map(wn, false);
                "ok".into()
            }
            ["material", "version", n] => {
                cx.state.material_version = n.parse().unwrap();
                cx.state.material_mgr = None;
                "ok".into()
            }
            ["material", "state"] => {
                if cx.state.material_mgr.is_none() {
                    cx.state.material_mgr = cx.globals.bind(&cx.qh, 1..=cx.state.material_version.max(1), ()).ok();
                }
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => match cx.state.material_drawn {
                        Some(d) => format!("drawn {d}"),
                        None => "drawn none".into(),
                    },
                    Err(e) => format!("dead {e}"),
                }
            }
            ["material", "managers", n] => {
                // Many managers bound by one client (reader two's S5): how
                // long the compositor takes to answer them all, in ms.
                // A roundtrip every 256, so that neither side's buffer of
                // messages fills (each bind is answered by a state event).
                let t = std::time::Instant::now();
                let mut res = Ok(0);
                for k in 0..n.parse::<usize>().unwrap() {
                    let _: RougeMaterialManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("material manager");
                    if k % 256 == 255 && res.is_ok() {
                        res = cx.queue.roundtrip(&mut cx.state);
                    }
                }
                match res.and_then(|_| cx.queue.roundtrip(&mut cx.state)) {
                    Ok(_) => format!("ok {:.1}", t.elapsed().as_secs_f64() * 1000.0),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["pool-cut"] => {
                // The last buffer's pool file cut to nothing after the buffer was attached and
                // read (T530, T588): the compositor's next read of it faults. Not committed.
                let file = LAST_POOL.lock().unwrap().take();
                match file {
                    Some(f) => {
                        f.set_len(0).expect("cut");
                        "ok".into()
                    }
                    None => "no buffer".into(),
                }
            }
            ["binds", what @ ("material" | "compositor"), n, when @ ("every" | "end")] => {
                // Where the cost of many binds grows (T530): `n` binds of one
                // global, a roundtrip every 256 or only at the end; in ms.
                let t = std::time::Instant::now();
                let mut res = Ok(0);
                for k in 0..n.parse::<usize>().unwrap() {
                    if *what == "material" {
                        let _: RougeMaterialManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("material manager");
                    } else {
                        let _: WlCompositor = cx.globals.bind(&cx.qh, 4..=6, ()).expect("wl_compositor");
                    }
                    if *when == "every" && k % 256 == 255 && res.is_ok() {
                        res = cx.queue.roundtrip(&mut cx.state);
                    }
                }
                match res.and_then(|_| cx.queue.roundtrip(&mut cx.state)) {
                    Ok(_) => format!("ok {:.1}", t.elapsed().as_secs_f64() * 1000.0),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["material", which, rest @ ..] if matches!(*which, "win" | "popup") || which.starts_with("layer:") => {
                if cx.state.material_mgr.is_none() {
                    cx.state.material_mgr = Some(cx.globals.bind(&cx.qh, 1..=cx.state.material_version.max(1), ()).expect("material manager"));
                }
                let layer = which.strip_prefix("layer:");
                let mgr = cx.state.material_mgr.clone().unwrap();
                let surface = match layer {
                    Some(name) => layers[name].0.clone(),
                    None if *which == "win" => win.as_ref().unwrap().surface.clone(),
                    None => popup.as_ref().unwrap().surface.clone(),
                };
                let mut of_layer = layer.and_then(|name| cx.state.material_layers.remove(name));
                let slot = match layer {
                    Some(_) => &mut of_layer,
                    None if *which == "win" => &mut cx.state.material_win,
                    None => &mut cx.state.material_popup,
                };
                if slot.is_none() && !matches!(rest, ["commit"] | ["destroy"] | ["second"]) {
                    *slot = Some(mgr.get_material(&surface, &cx.qh, ()));
                }
                if matches!(rest, ["gone"]) {
                    // The window and its surface go; the material object stays, and is asked.
                    if let Some(wn) = win.take() {
                        wn.toplevel.destroy();
                        wn.xdg.destroy();
                        wn.surface.destroy();
                    }
                }
                let m = slot.clone();
                let bytes = |v: &[i32]| v.iter().flat_map(|n| n.to_ne_bytes()).collect::<Vec<u8>>();
                match rest {
                    ["rects", nums @ ..] | ["ints", nums @ ..] => {
                        let n: Vec<i32> = nums.iter().map(|v| v.parse().unwrap()).collect();
                        m.unwrap().set_rects(bytes(&n));
                    }
                    ["none"] => m.unwrap().set_rects(Vec::new()),
                    ["fill", rgba] => m.unwrap().set_fill(u32::from_str_radix(rgba, 16).unwrap()),
                    ["tint", n] => m.unwrap().set_tint(n.parse().unwrap()),
                    ["fill-flood", n] => {
                        let o = m.unwrap();
                        for i in 0..n.parse::<u32>().unwrap() {
                            o.set_fill(i.wrapping_mul(0x9e37_79b9));
                            // What the compositor has not read yet stays within the socket: past
                            // it the client's own library gives up. An error comes again below.
                            if i % 2000 == 1999 {
                                let _ = cx.queue.roundtrip(&mut cx.state);
                            }
                        }
                    }
                    ["gone"] => m.unwrap().set_rects(bytes(&[0, 0, 10, 10, 0])),
                    ["commit"] => surface.commit(),
                    ["second"] => {
                        mgr.get_material(&surface, &cx.qh, ());
                    }
                    ["destroy"] => {
                        if let Some(o) = slot.take() {
                            o.destroy();
                        }
                    }
                    ["flood", n] => {
                        let o = m.unwrap();
                        for i in 0..n.parse::<i32>().unwrap() {
                            o.set_rects(bytes(&[i % 50, 0, 10, 10, i % 33]));
                        }
                    }
                    _ => panic!("bad material command"),
                }
                if let (Some(name), Some(o)) = (layer, of_layer) {
                    cx.state.material_layers.insert(name.to_string(), o);
                }
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["pictures", name, rest @ ..] => {
                let mgr: RougeWindowPicturesManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("window pictures manager");
                let bytes = |v: &[i32]| v.iter().flat_map(|n| n.to_ne_bytes()).collect::<Vec<u8>>();
                match rest {
                    ["commit"] => layers[*name].0.commit(),
                    ["second"] => {
                        mgr.get_window_pictures(&layers[*name].0, &cx.qh, ());
                    }
                    ["destroy"] => cx.state.pictures.remove(*name).unwrap().destroy(),
                    ["gone"] => {
                        let (surface, layer) = layers.remove(*name).unwrap();
                        layer.destroy();
                        surface.destroy();
                        cx.state.pictures[*name].set_places(Vec::new());
                    }
                    ["places", nums @ ..] => {
                        let n: Vec<i32> = nums.iter().map(|v| v.parse().unwrap()).collect();
                        let surface = &layers[*name].0;
                        cx.state.pictures.entry(name.to_string()).or_insert_with(|| mgr.get_window_pictures(surface, &cx.qh, ())).set_places(bytes(&n));
                    }
                    _ => panic!("bad pictures command"),
                }
                mgr.destroy();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["shape", rest @ ..] => {
                let wn = win.as_mut().unwrap();
                let mgr: RougeWindowShapeManagerV1 = cx.globals.bind(&cx.qh, 1..=5, ()).expect("shape manager");
                if wn.shape.is_none() && !matches!(rest, ["commit"] | ["destroy"] | ["destroy-toplevel"]) {
                    wn.shape = Some(mgr.get_window_shape(&wn.toplevel, &cx.qh, ()));
                }
                let sh = wn.shape.clone();
                let region = |rects: &[(i32, i32, i32, i32)]| {
                    let r = cx.compositor.create_region(&cx.qh, ());
                    for (x, y, w, h) in rects {
                        r.add(*x, *y, *w, *h);
                    }
                    r
                };
                match rest {
                    ["radius", r] => sh.unwrap().set_corner_radius(r.parse().unwrap()),
                    ["drag", nums @ ..] => {
                        // Rectangles to add, then after `sub` rectangles to subtract.
                        let split = nums.iter().position(|v| *v == "sub").unwrap_or(nums.len());
                        let parse = |v: &[&str]| -> Vec<(i32, i32, i32, i32)> {
                            let n: Vec<i32> = v.iter().map(|v| v.parse().unwrap()).collect();
                            n.as_chunks::<4>().0.iter().map(|c| (c[0], c[1], c[2], c[3])).collect()
                        };
                        let r = region(&parse(&nums[..split]));
                        for (x, y, w, h) in parse(nums.get(split + 1..).unwrap_or(&[])) {
                            r.subtract(x, y, w, h);
                        }
                        sh.unwrap().set_drag_region(Some(&r));
                        r.destroy();
                    }
                    ["destroy-toplevel"] => {
                        wn.toplevel.destroy();
                    }
                    ["drag-many", n] => {
                        let rects: Vec<_> = (0..n.parse::<i32>().unwrap()).map(|i| (i * 3, 0, 2, 2)).collect();
                        let r = region(&rects);
                        sh.unwrap().set_drag_region(Some(&r));
                        r.destroy();
                    }
                    ["drag-none"] => sh.unwrap().set_drag_region(None),
                    ["controls", x, y] => sh.unwrap().set_controls(x.parse().unwrap(), y.parse().unwrap()),
                    // Its raw number: 0 light, 1 dark, the rest neither. Sent as the
                    // number it is, which the generated request cannot do.
                    ["appearance", n] => {
                        let sh = sh.unwrap();
                        let request = shape_proto::rouge_window_shape_v1::Request::SetAppearance {
                            appearance: match n.parse::<u32>().unwrap() {
                                0 => WEnum::Value(shape_proto::rouge_window_shape_v1::Appearance::Light),
                                1 => WEnum::Value(shape_proto::rouge_window_shape_v1::Appearance::Dark),
                                other => WEnum::Unknown(other),
                            },
                        };
                        let _ = sh.send_request(request);
                    }
                    ["disable", n] => sh.unwrap().set_disabled_controls(n.parse().unwrap()),
                    // Its raw number, as the appearance: 0 none, 1 not answering, the rest neither.
                    ["mark", n] => {
                        let sh = sh.unwrap();
                        let request = shape_proto::rouge_window_shape_v1::Request::SetOwnMark {
                            mark: match n.parse::<u32>().unwrap() {
                                0 => WEnum::Value(shape_proto::rouge_window_shape_v1::OwnMark::None),
                                1 => WEnum::Value(shape_proto::rouge_window_shape_v1::OwnMark::NotAnswering),
                                other => WEnum::Unknown(other),
                            },
                        };
                        let _ = sh.send_request(request);
                    }
                    ["ear"] => {}
                    ["commit"] => wn.surface.commit(),
                    ["second"] => {
                        mgr.get_window_shape(&wn.toplevel, &cx.qh, ());
                    }
                    ["destroy"] => {
                        if let Some(s) = wn.shape.take() {
                            s.destroy();
                        }
                    }
                    ["flood", n] => {
                        let s = sh.unwrap();
                        for i in 0..n.parse::<u32>().unwrap() {
                            s.set_corner_radius(i % 33);
                        }
                    }
                    _ => panic!("bad shape command"),
                }
                mgr.destroy();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["asks", "xdg", what] => {
                let d = win.as_mut().unwrap().decoration.take().expect("a decoration");
                match *what {
                    "server" => d.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide),
                    "client" => d.set_mode(zxdg_toplevel_decoration_v1::Mode::ClientSide),
                    _ => d.destroy(),
                }
                win.as_mut().unwrap().decoration = (*what != "nothing").then_some(d);
                cx.roundtrip();
                "ok".into()
            }
            ["asks", "kde", what] => {
                use wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration::Mode as KdeMode;
                let d = win.as_mut().unwrap().kde.take().expect("a decoration of KDE's");
                match *what {
                    "server" => d.request_mode(KdeMode::Server),
                    "client" => d.request_mode(KdeMode::Client),
                    _ => d.release(),
                }
                win.as_mut().unwrap().kde = (*what != "nothing").then_some(d);
                cx.roundtrip();
                "ok".into()
            }
            ["kde-decoration", mode] => {
                use wayland_protocols_misc::server_decoration::client::{
                    org_kde_kwin_server_decoration::Mode as KdeMode, org_kde_kwin_server_decoration_manager::OrgKdeKwinServerDecorationManager,
                };
                let wn = win.as_mut().unwrap();
                if wn.kde.is_none() {
                    let m: OrgKdeKwinServerDecorationManager = cx.globals.bind(&cx.qh, 1..=1, ()).expect("kde decoration manager");
                    wn.kde = Some(m.create(&wn.surface, &cx.qh, ()));
                    cx.roundtrip();
                }
                let (before, mbefore) = (cx.state.configures, cx.state.kde_modes);
                wn.kde.as_ref().unwrap().request_mode(if *mode == "server" { KdeMode::Server } else { KdeMode::Client });
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(200));
                wn.surface.commit();
                cx.roundtrip();
                format!("configures {} modes {}", cx.state.configures - before, cx.state.kde_modes - mbefore)
            }
            ["popup" | "popup-at" | "popup-up" | "popup-over" | "popup-of", ..] => {
                // `popup-of NAME X W H RGB`: out of a layer surface, no window needed.
                let bar = (a[0] == "popup-of").then(|| (layers[a[1]].1.clone(), a[2].parse::<i32>().unwrap()));
                // `popup-at X Y W H RGB`: moved by (X, Y) from where `popup` puts it.
                let (offset, rest) = if a[0] == "popup-at" {
                    ((a[1].parse::<i32>().unwrap(), a[2].parse::<i32>().unwrap()), &a[3..])
                } else if bar.is_some() {
                    ((0, 0), &a[3..])
                } else {
                    ((0, 0), &a[1..])
                };
                let fractional = rest.contains(&"fractional");
                let later = rest.contains(&"later");
                let of = rest.iter().find_map(|x| x.strip_prefix("of="));
                let rest: Vec<&str> = rest.iter().copied().filter(|x| !matches!(*x, "fractional" | "later") && !x.starts_with("of=")).collect();
                let [w, h, rgb, grab @ ..] = &rest[..] else { panic!("popup W H RGB") };
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                if !grab.is_empty() {
                    // The input the check just gave through the control
                    // socket is answered there before the compositor flushes
                    // its events to this client: a roundtrip first, so that
                    // `last` is that input's serial and not an older one.
                    cx.roundtrip();
                }
                let done_before = cx.state.popup_done;
                let parent = bar.is_none().then(|| of.map_or_else(|| &win.as_ref().unwrap().xdg, |name| &dialogs.windows[name].win.xdg));
                let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                pos.set_size(w, h);
                use wayland_protocols::xdg::shell::client::xdg_positioner::{Anchor, ConstraintAdjustment, Gravity};
                if let Some((_, x)) = &bar {
                    pos.set_anchor_rect(*x, 0, 40, 28);
                    pos.set_anchor(Anchor::BottomLeft);
                    pos.set_gravity(Gravity::BottomRight);
                    pos.set_constraint_adjustment(ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY);
                    if let Some(p) = popup.take() {
                        p.popup.destroy();
                        p.xdg.destroy();
                        p.surface.destroy();
                    }
                } else if a[0] == "popup-up" {
                    pos.set_anchor_rect(10, 0, 1, 1);
                    pos.set_anchor(Anchor::Top);
                    pos.set_gravity(Gravity::Top);
                    pos.set_constraint_adjustment(ConstraintAdjustment::SlideX | ConstraintAdjustment::SlideY);
                } else {
                    pos.set_anchor_rect(10, 10, 1, 1);
                }
                pos.set_offset(offset.0, offset.1);
                let surface = if a[0] == "popup-over" {
                    let surface = popup.take().map(Popup::hide).or_else(|| kept.take()).expect("a popup or a hidden one");
                    // As Chromium does before the role is made again.
                    surface.attach(None, 0, 0);
                    surface.commit();
                    surface
                } else {
                    cx.compositor.create_surface(&cx.qh, ())
                };
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let p = xdg.get_popup(parent, &pos, &cx.qh, ());
                if let Some((layer, _)) = &bar {
                    layer.get_popup(&p);
                }
                let fs = fractional.then(|| {
                    let m: WpFractionalScaleManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("fractional scale manager");
                    m.get_fractional_scale(&surface, &cx.qh, ())
                });
                cx.state.popup_fractional = fs.as_ref().map(|f| f.id());
                if let ["grab", serial] = grab {
                    let serial = match *serial {
                        "last" => cx.state.input_serial,
                        "release" => cx.state.release_serial,
                        s => s.parse().unwrap(),
                    };
                    p.grab(cx.state.seat.as_ref().unwrap(), serial);
                }
                surface.commit();
                cx.state.popup_configured = false;
                while !cx.state.popup_configured {
                    cx.dispatch_for(Duration::from_millis(50));
                }
                if !later {
                    let buf = cx.buffer(w, h, rgb);
                    surface.attach(Some(&buf), 0, 0);
                    surface.damage_buffer(0, 0, w, h);
                    surface.commit();
                }
                cx.roundtrip();
                popup = Some(Popup { surface, xdg, popup: p, fractional: fs });
                if a[0] == "popup-up" {
                    format!("ok {} {}", cx.state.popup_xy.0, cx.state.popup_xy.1)
                } else if grab.is_empty() {
                    "ok".into()
                } else {
                    cx.dispatch_for(Duration::from_millis(300));
                    format!("ok done {}", cx.state.popup_done - done_before)
                }
            }
            ["popup-redraw", w, h, rgb, how @ ..] => {
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let surface = &popup.as_ref().expect("a popup first").surface;
                let buf = cx.buffer(w, h, rgb);
                surface.attach(Some(&buf), 0, 0);
                surface.damage_buffer(0, 0, w, h);
                // `pending`: for `popup-destroy committed`.
                if how != ["pending"] {
                    surface.commit();
                }
                cx.roundtrip();
                "ok".into()
            }
            // `submenu-make`: asked of the compositor, with no commit and so no grab asked yet.
            ["submenu-make", w, h] => {
                let parent = &popup.as_ref().expect("a popup first").xdg;
                let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                pos.set_size(w.parse().unwrap(), h.parse().unwrap());
                pos.set_anchor_rect(5, 5, 1, 1);
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let p = xdg.get_popup(Some(parent), &pos, &cx.qh, ());
                cx.roundtrip();
                submenu = Some(Popup { surface, xdg, popup: p, fractional: None });
                "ok".into()
            }
            // `submenu`; `submenu-made`: the grab and the first commit of the one `submenu-make`
            // made; `subsub`: a popup of the submenu.
            [which @ ("submenu" | "submenu-made" | "subsub"), w, h, rgb, "grab", serial] => {
                cx.roundtrip();
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let done_before = cx.state.popup_done;
                let serial = if *serial == "last" { cx.state.input_serial } else { serial.parse().unwrap() };
                let made = if *which == "submenu-made" {
                    submenu.take().expect("submenu-make first")
                } else {
                    let parent = if *which == "subsub" { &submenu } else { &popup };
                    let parent = &parent.as_ref().expect("a popup first").xdg;
                    let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                    pos.set_size(w, h);
                    pos.set_anchor_rect(5, 5, 1, 1);
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                    let p = xdg.get_popup(Some(parent), &pos, &cx.qh, ());
                    Popup { surface, xdg, popup: p, fractional: None }
                };
                made.popup.grab(cx.state.seat.as_ref().unwrap(), serial);
                made.surface.commit();
                cx.state.popup_configured = false;
                // One refused as it is made has popup_done and no configure. One whose menus
                // were ended before this commit was told then, and has neither.
                let end = Instant::now() + Duration::from_secs(1);
                while !cx.state.popup_configured && cx.state.popup_done == done_before && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(50));
                }
                if cx.state.popup_configured {
                    let buf = cx.buffer(w, h, rgb);
                    made.surface.attach(Some(&buf), 0, 0);
                    made.surface.damage_buffer(0, 0, w, h);
                    made.surface.commit();
                }
                cx.roundtrip();
                *(if *which == "subsub" { &mut subsub } else { &mut submenu }) = Some(made);
                cx.dispatch_for(Duration::from_millis(300));
                format!("ok done {}", cx.state.popup_done - done_before)
            }
            // A subsurface of the popup with a picture of its own, and no commit of the popup.
            ["popup-sub", w, h, rgb] => {
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                let child = cx.compositor.create_surface(&cx.qh, ());
                let buf = cx.buffer(w, h, rgb);
                child.attach(Some(&buf), 0, 0);
                child.commit();
                sc.get_subsurface(&child, &popup.as_ref().expect("a popup first").surface, &cx.qh, ());
                cx.roundtrip();
                "ok".into()
            }
            // The last configure acknowledged now (`noack`), and committed.
            ["popup-ack"] => {
                let (xdg, serial) = cx.state.last_configure.clone().expect("a configure");
                xdg.ack_configure(serial);
                popup.as_ref().expect("a popup first").surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["surface-parents", how, n] => {
                let n: usize = n.parse().unwrap();
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                let all: Vec<WlSurface> = (0..n).map(|_| cx.compositor.create_surface(&cx.qh, ())).collect();
                let main = &win.as_ref().unwrap().surface;
                let down = match *how {
                    "down" => n,
                    "joined" => n / 2,
                    _ => 0,
                };
                let order = (0..down).chain((down..n).rev());
                let subs: Vec<_> = order.map(|i| sc.get_subsurface(&all[i], if i == 0 { main } else { &all[i - 1] }, &cx.qh, ())).collect();
                main.commit();
                let answer = match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                };
                subs.iter().for_each(|s| s.destroy());
                all.iter().for_each(|s| s.destroy());
                let _ = cx.queue.roundtrip(&mut cx.state);
                answer
            }
            ["popup-exit", how, of @ ..] => {
                let mgr: RougePopupExitManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("popup exit manager");
                let of = if of.is_empty() { &popup } else { &submenu };
                let surface = &of.as_ref().expect("a popup first").surface;
                match *how {
                    "none" => mgr.set_exit(surface, Exit::None),
                    "standard" => mgr.set_exit(surface, Exit::Standard),
                    "fade" => mgr.set_exit(surface, Exit::Fade),
                    n => mgr
                        .send_request(exit_proto::rouge_popup_exit_manager_v1::Request::SetExit { surface: surface.clone(), exit: WEnum::Unknown(n.parse().unwrap()) })
                        .expect("sent"),
                }
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["popup-finish", of @ ..] => {
                let mgr: RougePopupExitManagerV1 = cx.globals.bind(&cx.qh, 2..=2, ()).expect("popup exit manager 2");
                let of = if of.is_empty() { &popup } else { &submenu };
                mgr.finish(&of.as_ref().expect("a popup first").surface);
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                }
            }
            ["popup-flood", n, w, h, rgb] => {
                let mgr: RougePopupExitManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("popup exit manager");
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let mut all = Vec::new();
                for i in 0..n.parse::<i32>().unwrap() {
                    let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                    pos.set_size(w, h);
                    pos.set_anchor_rect(10, 10, 1, 1);
                    // Each a little to the left of and above the one before, which so stays seen.
                    pos.set_offset(-i * 6, -i * 2);
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                    let p = xdg.get_popup(Some(&win.as_ref().unwrap().xdg), &pos, &cx.qh, ());
                    mgr.set_exit(&surface, Exit::Standard);
                    surface.commit();
                    cx.state.popup_configured = false;
                    while !cx.state.popup_configured {
                        cx.dispatch_for(Duration::from_millis(20));
                    }
                    let buf = cx.buffer(w, h, rgb);
                    surface.attach(Some(&buf), 0, 0);
                    surface.damage_buffer(0, 0, w, h);
                    surface.commit();
                    all.push(Popup { surface, xdg, popup: p, fractional: None });
                }
                // Each on the screen before any goes.
                cx.dispatch_for(Duration::from_millis(400));
                for p in all.into_iter().rev() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["popup-parents", how] => {
                let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                pos.set_size(20, 20);
                pos.set_anchor_rect(10, 10, 1, 1);
                let bare = || {
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                    (surface, xdg)
                };
                let from = |xdg: &XdgSurface, parent: &XdgSurface| xdg.get_popup(Some(parent), &pos, &cx.qh, ());
                let main = &win.as_ref().unwrap().xdg;
                let mut all = vec![bare()];
                let mut popups = Vec::new();
                match *how {
                    "own" => popups.push(from(&all[0].1, &all[0].1)),
                    "round" | "again" => {
                        all.push(bare());
                        let first = from(&all[0].1, main);
                        popups.push(from(&all[1].1, &all[0].1));
                        first.destroy();
                        popups.push(from(&all[0].1, if *how == "round" { &all[1].1 } else { main }));
                    }
                    "twice" => popups.extend([from(&all[0].1, main), from(&all[0].1, main)]),
                    "no-role" => {
                        all.push(bare());
                        popups.push(from(&all[1].1, &all[0].1));
                    }
                    n => {
                        popups.push(from(&all[0].1, main));
                        for i in 1..n.parse::<usize>().unwrap() {
                            all.push(bare());
                            popups.push(from(&all[i].1, &all[i - 1].1));
                        }
                    }
                }
                let answer = match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead {e}"),
                };
                for p in popups.iter().rev() {
                    p.destroy();
                }
                for (surface, xdg) in all.iter().rev() {
                    xdg.destroy();
                    surface.destroy();
                }
                let _ = cx.queue.roundtrip(&mut cx.state);
                answer
            }
            ["popup-xy"] => format!("{} {}", cx.state.popup_xy.0, cx.state.popup_xy.1),
            ["popup-reposition", n] => {
                let n: u32 = n.parse().unwrap();
                let before = cx.state.popup_configures;
                if let Some(p) = popup.as_ref() {
                    for k in 0..n {
                        let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                        pos.set_size(80, 40);
                        pos.set_anchor_rect(10 + (k % 7) as i32, 10, 1, 1);
                        p.popup.reposition(&pos, k);
                        pos.destroy();
                    }
                }
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(300));
                format!("configures {}", cx.state.popup_configures - before)
            }
            ["move-serial", serial] => {
                win.as_ref().unwrap().toplevel._move(cx.state.seat.as_ref().unwrap(), serial.parse().unwrap());
                cx.roundtrip();
                "ok".into()
            }
            ["rebind", n] => {
                let mut binds = Vec::new();
                for _ in 0..n.parse::<usize>().unwrap() {
                    let next = cx.globals.bind(&cx.qh, 1..=6, ()).expect("xdg_wm_base");
                    binds.push(std::mem::replace(&mut cx.wm, next));
                }
                cx.roundtrip();
                binds.drain(..).for_each(|wm| wm.destroy());
                cx.roundtrip();
                "ok".into()
            }
            ["app-id", id] => match &win {
                Some(wn) => {
                    wn.toplevel.set_app_id(id.to_string());
                    cx.roundtrip();
                    "ok".into()
                }
                None => "no window".into(),
            },
            ["nopong", on] => {
                cx.state.nopong = *on == "on";
                "ok".into()
            }
            ["pong-delay", ms] => {
                cx.state.pong_delay = Duration::from_millis(ms.parse().unwrap());
                "ok".into()
            }
            ["move"] => {
                let serial = cx.last_press();
                win.as_ref().unwrap().toplevel._move(cx.state.seat.as_ref().unwrap(), serial);
                cx.roundtrip();
                "ok".into()
            }
            ["resize", edges] => {
                let e = xdg_toplevel::ResizeEdge::try_from(edges.parse::<u32>().unwrap()).unwrap();
                let serial = cx.last_press();
                win.as_ref().unwrap().toplevel.resize(cx.state.seat.as_ref().unwrap(), serial, e);
                cx.roundtrip();
                "ok".into()
            }
            ["popup-done"] => {
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(100));
                format!("done {} configures {}", cx.state.popup_done, cx.state.popup_configures)
            }
            ["submenu-destroy"] => {
                if let Some(p) = subsub.take() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                if let Some(p) = submenu.take() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["popup-hide"] => {
                kept = popup.take().map(Popup::hide);
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["popup-blink", n] => {
                let surface = kept.take().expect("a hidden popup");
                let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                pos.set_size(20, 20);
                pos.set_anchor_rect(10, 10, 1, 1);
                for _ in 0..n.parse::<usize>().unwrap() {
                    let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                    let p = xdg.get_popup(Some(&win.as_ref().unwrap().xdg), &pos, &cx.qh, ());
                    surface.commit();
                    cx.state.popup_configured = false;
                    while !cx.state.popup_configured {
                        cx.dispatch_for(Duration::from_millis(20));
                    }
                    p.destroy();
                    xdg.destroy();
                    surface.attach(None, 0, 0);
                    surface.commit();
                }
                kept = Some(surface);
                cx.roundtrip();
                "ok".into()
            }
            ["popup-destroy", how @ ..] => {
                // `committed`: what is pending on it is committed in the same flush, so that no
                // frame is drawn between the two.
                if how == ["committed"] {
                    popup.as_ref().unwrap().surface.commit();
                }
                // Its material object outlives it, inert (material.rs); a new
                // popup gets a new one.
                cx.state.material_popup = None;
                // Its submenus first, the last first, as the protocol asks.
                if let Some(p) = subsub.take() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                if let Some(p) = submenu.take() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                if let Some(p) = popup.take() {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["feedback", ms] => {
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                while cx.state.presented + cx.state.discarded == 0 && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(20));
                }
                format!("presented {} discarded {}", cx.state.presented, cx.state.discarded)
            }
            ["frame", ms] => {
                cx.told();
                let wn = win.as_mut().unwrap();
                let before = cx.state.done;
                wn.surface.frame(&cx.qh, ());
                // Drawn again at the size of the last configure, if it
                // changed; with `within` and no size, shrunk into the bounds.
                let (cw, ch) = cx.state.size;
                let to = if cw > 0 && ch > 0 {
                    Some((cw, ch))
                } else if cx.state.within {
                    cx.state.bounds.filter(|(w, h)| *w > 0 && *h > 0).map(|(bw, bh)| (wn.w.min(bw).max(cx.state.min.0), wn.h.min(bh).max(cx.state.min.1)))
                } else {
                    None
                };
                if let Some(to) = to
                    && to != (wn.w, wn.h)
                {
                    (wn.w, wn.h) = to;
                    cx.draw(wn);
                }
                wn.surface.damage_buffer(0, 0, 1, 1);
                wn.surface.commit();
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                while cx.state.done == before && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(20));
                }
                if cx.state.done == before {
                    // Not drawn yet: the commit is with the compositor.
                    cx.roundtrip();
                }
                format!("done {}", cx.state.done - before)
            }
            ["resizing"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("resizing {}", cx.state.is_resizing as u8)
            }
            ["suspended"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("suspended {}", cx.state.is_suspended as u8)
            }
            ["layers-closed"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("closed {}", cx.state.layers_closed)
            }
            ["serial"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("serial {}", cx.state.input_serial)
            }
            ["serial", "release"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("serial {}", cx.state.release_serial)
            }
            ["pointer"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let (x, y) = cx.state.pointer_at;
                format!("enter {} buttons {} at {} {}", cx.state.enters, cx.state.buttons, x.round(), y.round())
            }
            ["pointer", "exact"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("{} {}", cx.state.pointer_at.0, cx.state.pointer_at.1)
            }
            ["leaves"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("leaves {}", cx.state.leaves)
            }
            ["first-configure"] => format!("{:.3}", cx.state.first_configure.as_secs_f64() * 1000.0),
            // One wl_pointer more, as a library with its own makes one.
            ["pointer-more"] => {
                let seat = cx.state.seat.as_ref().expect("a seat");
                seat.get_pointer(&cx.qh, ());
                cx.roundtrip();
                "ok".into()
            }
            // A drag that comes over a window from now on is taken (`clipboard`).
            ["accept"] => {
                cx.state.accepts = true;
                "ok".into()
            }
            ["heard"] => {
                cx.dispatch_for(Duration::from_millis(200));
                let st = &cx.state;
                format!(
                    "{} {} {} {} {} {} {} {} {} {} {}",
                    st.moves, st.presses, st.press_at.0.round(), st.press_at.1.round(), st.pointer_at.0.round(),
                    st.pointer_at.1.round(), st.keys, st.axis_stops, st.dragged.1, st.drop_at.0.round(), st.drop_at.1.round()
                )
            }
            ["scrolled"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let st = &cx.state;
                format!(
                    "axis {} {} stops {} discrete {} {} sources {}",
                    st.axis[0], st.axis[1], st.axis_stops, st.axis_discrete[0], st.axis_discrete[1],
                    if st.axis_sources.is_empty() { "-".to_string() } else { st.axis_sources.join(",") }
                ) + &std::env::var("PROBE_V120").map_or(String::new(), |_| format!(" v120 {} {}", st.axis_v120[0], st.axis_v120[1]))
            }
            ["scrolled-units"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("units {} {}", cx.state.axis_units[0], cx.state.axis_units[1])
            }
            ["hold"] if cx.state.hold.is_some() => "ok".into(),
            ["hold"] => {
                match (cx.globals.bind::<ZwpPointerGesturesV1, _, _>(&cx.qh, 3..=3, ()), cx.state.pointer.clone()) {
                    (Ok(m), Some(p)) => {
                        cx.state.hold = Some(m.get_hold_gesture(&p, &cx.qh, ()));
                        cx.roundtrip();
                        "ok".into()
                    }
                    _ => "no gestures".into(),
                }
            }
            ["held"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let (b, e, c, f) = cx.state.holds;
                format!("begins {b} ends {e} cancelled {c} fingers {f} open {} wrong {}", u8::from(cx.state.hold_open), cx.state.hold_wrong)
            }
            ["pinch"] if cx.state.pinch.is_some() => "ok".into(),
            ["pinch"] => {
                match (cx.globals.bind::<ZwpPointerGesturesV1, _, _>(&cx.qh, 1..=3, ()), cx.state.pointer.clone()) {
                    (Ok(m), Some(p)) => {
                        cx.state.pinch = Some(m.get_pinch_gesture(&p, &cx.qh, ()));
                        cx.roundtrip();
                        "ok".into()
                    }
                    _ => "no gestures".into(),
                }
            }
            ["pinched"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let p = &cx.state.pinches;
                format!(
                    "begins {} changes {} ends {} cancelled {} fingers {} scale {} turn {} travel {} {} open {} wrong {}",
                    p.begins, p.changes, p.ends, p.cancelled, p.fingers, p.scale, p.turn, p.travel[0], p.travel[1], u8::from(p.open), p.wrong
                )
            }
            ["scrolled-reset"] => {
                cx.dispatch_for(Duration::from_millis(100));
                cx.state.axis = [0.0; 2];
                cx.state.axis_stops = 0;
                cx.state.axis_discrete = [0; 2];
                cx.state.axis_v120 = [0; 2];
                cx.state.axis_units = [0; 2];
                cx.state.axis_sources.clear();
                "ok".into()
            }
            ["scale-heard"] => {
                cx.dispatch_for(Duration::from_millis(50));
                format!("buffer {} fractional {}", cx.state.told_buffer, cx.state.told_fractional)
            }
            ["scale-told"] => {
                cx.told();
                format!("buffer {} fractional {}", cx.state.told_buffer, cx.state.told_fractional)
            }
            ["buffer-scale", n] => {
                let wn = win.as_ref().unwrap();
                wn.surface.set_buffer_scale(n.parse().unwrap());
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["view", sx, sy, sw, sh, dw, dh, bw, bh] => {
                // A viewport's source and destination, with a new buffer of
                // BWxBH at buffer scale 1 (T352: the filter is chosen from
                // what is sampled; a renderer reads the view of a commit
                // that attaches a buffer).
                let wn = win.as_ref().unwrap();
                if let Some((_, vp)) = &wn.fractional {
                    vp.set_source(sx.parse().unwrap(), sy.parse().unwrap(), sw.parse().unwrap(), sh.parse().unwrap());
                    vp.set_destination(dw.parse().unwrap(), dh.parse().unwrap());
                }
                let (bw, bh): (i32, i32) = (bw.parse().unwrap(), bh.parse().unwrap());
                let buf = cx.buffer(bw, bh, wn.rgb);
                wn.surface.set_buffer_scale(1);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.damage_buffer(0, 0, bw, bh);
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["card"] => match card::Card::open(&mut cx) {
                Ok((opened, said)) => {
                    card = Some(opened);
                    format!("ok {said}")
                }
                Err(why) => format!("error {why}"),
            },
            ["draws", frames, log] => match card.as_mut() {
                Some(card) => card.draws(&mut cx, win.as_ref().unwrap(), frames.parse().unwrap(), log).unwrap_or_else(|why| {
                    // Heard even where nobody waits for the answer.
                    eprintln!("draws: {why}");
                    format!("error {why}")
                }),
                None => "error no card was opened (`card`)".into(),
            },
            ["damages", n, side, step, frames @ ..] => {
                // The window's picture again, in a new buffer, with N
                // separate damages of SIDE pixels, one every STEP; FRAMES
                // times, each when the last one's callback came. FRAMES X Y: the
                // first of them there, not at the window's corner.
                let (n, step): (i32, i32) = (n.parse().unwrap(), step.parse().unwrap());
                let (w, h) = side.split_once('x').unwrap_or((side, side));
                let (w, h): (i32, i32) = (w.parse().unwrap(), h.parse().unwrap());
                let at = |i: usize| frames.get(i).map_or(0, |v| v.parse::<i32>().unwrap());
                let (x, y) = (at(1), at(2));
                let frames: u32 = frames.first().map_or(1, |f| f.parse().unwrap());
                let wn = win.as_ref().unwrap();
                let bufs = [cx.buffer(wn.w, wn.h, wn.rgb), cx.buffer(wn.w, wn.h, wn.rgb)];
                let across = (wn.w / step).max(1);
                let start = Instant::now();
                for f in 0..frames {
                    let before = cx.state.done;
                    wn.surface.attach(Some(&bufs[f as usize % 2]), 0, 0);
                    for k in 0..n {
                        wn.surface.damage_buffer(x + k % across * step, y + k / across * step, w, h);
                    }
                    wn.surface.frame(&cx.qh, ());
                    wn.surface.commit();
                    let end = Instant::now() + Duration::from_secs(5);
                    while cx.state.done == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(2));
                    }
                }
                format!("ok ms {}", start.elapsed().as_millis())
            }
            ["damages-kept", commits, n, side, step] => {
                // COMMITS with N separate damages each and no new buffer,
                // then one with the window's picture again.
                let (n, side, step): (i32, i32, i32) = (n.parse().unwrap(), side.parse().unwrap(), step.parse().unwrap());
                let commits: i32 = commits.parse().unwrap();
                let wn = win.as_ref().unwrap();
                let across = (wn.w / step).max(1);
                for k in 0..n * commits {
                    wn.surface.damage_buffer(k % across * step, k / across * step, side, side);
                    if k % n == n - 1 {
                        wn.surface.commit();
                    }
                }
                let buf = cx.buffer(wn.w, wn.h, wn.rgb);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["regions", "opaque", n, side, step, frames] => {
                // FRAMES commits of its picture, each with an opaque region
                // of N separate rectangles of SIDE.
                let (n, side, step): (i32, i32, i32) = (n.parse().unwrap(), side.parse().unwrap(), step.parse().unwrap());
                let wn = win.as_ref().unwrap();
                let bufs = [cx.buffer(wn.w, wn.h, wn.rgb), cx.buffer(wn.w, wn.h, wn.rgb)];
                let across = (wn.w / step).max(1);
                let start = Instant::now();
                for f in 0..frames.parse::<usize>().unwrap() {
                    let before = cx.state.done;
                    let region = cx.compositor.create_region(&cx.qh, ());
                    for k in 0..n {
                        region.add(k % across * step, k / across * step, side, side);
                    }
                    wn.surface.set_opaque_region(Some(&region));
                    region.destroy();
                    wn.surface.attach(Some(&bufs[f % 2]), 0, 0);
                    wn.surface.damage_buffer(0, 0, 1, 1);
                    wn.surface.frame(&cx.qh, ());
                    wn.surface.commit();
                    let end = Instant::now() + Duration::from_secs(20);
                    while cx.state.done == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(2));
                    }
                }
                format!("ok ms {}", start.elapsed().as_millis())
            }
            ["rescale", n] => {
                // The window drawn at buffer scale N, the same size in
                // points: a new buffer N times its size.
                let n: i32 = n.parse().unwrap();
                let wn = win.as_ref().unwrap();
                let buf = cx.buffer(wn.w * n, wn.h * n, wn.rgb);
                wn.surface.set_buffer_scale(n);
                wn.surface.attach(Some(&buf), 0, 0);
                wn.surface.damage_buffer(0, 0, wn.w * n, wn.h * n);
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["opaque-max"] => {
                // The window's surface declared opaque from its origin to i32's end.
                let wn = win.as_ref().unwrap();
                let r = cx.compositor.create_region(&cx.qh, ());
                r.add(0, 0, i32::MAX, i32::MAX);
                wn.surface.set_opaque_region(Some(&r));
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["opaque"] => {
                // The window's surface declared opaque, whole.
                let wn = win.as_ref().unwrap();
                let r = cx.compositor.create_region(&cx.qh, ());
                r.add(0, 0, wn.w, wn.h);
                wn.surface.set_opaque_region(Some(&r));
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["popup-rescale", n, w, h, rgb] => {
                // The popup (WxH points) drawn at buffer scale N.
                let (n, w, h, rgb): (i32, i32, i32, u32) = (n.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let p = popup.as_ref().unwrap();
                let buf = cx.buffer(w * n, h * n, rgb);
                p.surface.set_buffer_scale(n);
                p.surface.attach(Some(&buf), 0, 0);
                p.surface.damage_buffer(0, 0, w * n, h * n);
                p.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["cursor-rescale", n] => {
                // The cursor (16x16 points) drawn at buffer scale N.
                let n: i32 = n.parse().unwrap();
                let c = cx.state.cursor.clone().unwrap();
                let buf = cx.buffer(16 * n, 16 * n, 0xff00ff);
                c.set_buffer_scale(n);
                c.attach(Some(&buf), 0, 0);
                c.damage_buffer(0, 0, 16 * n, 16 * n);
                c.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["cursor-fractional"] => {
                // A fractional scale object made for the cursor surface after
                // it became the cursor: the scale it is told.
                let m: WpFractionalScaleManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("fractional scale manager");
                let c = cx.state.cursor.clone().unwrap();
                let f = m.get_fractional_scale(&c, &cx.qh, ());
                cx.roundtrip();
                cx.dispatch_for(Duration::from_millis(100));
                format!("fractional {}", cx.state.told_fractional_each.get(&f.id()).copied().unwrap_or(0))
            }
            ["viewport", w, h] => {
                let wn = win.as_ref().unwrap();
                if let Some((_, vp)) = &wn.fractional {
                    vp.set_destination(w.parse().unwrap(), h.parse().unwrap());
                }
                wn.surface.commit();
                match cx.queue.roundtrip(&mut cx.state) {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("dead ({e})"),
                }
            }
            ["layers-told"] => {
                cx.roundtrip();
                format!("told {}", std::mem::take(&mut cx.state.layers_told))
            }
            ["layer-size"] => {
                cx.dispatch_for(Duration::from_millis(50));
                let (w, h) = cx.state.layer_size.unwrap_or((0, 0));
                format!("size {w} {h}")
            }
            ["redraw"] => {
                cx.told();
                let wn = win.as_mut().unwrap();
                cx.draw(wn);
                wn.surface.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["scale-order"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let s = cx.state.events.join(" ");
                cx.state.events.clear();
                if s.is_empty() { "none".into() } else { s }
            }
            ["popup-told"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let f = popup.as_ref().and_then(|p| p.fractional.as_ref()).and_then(|f| cx.state.told_fractional_each.get(&f.id())).copied().unwrap_or(0);
                format!("fractional {f}")
            }
            ["cursor-told"] | ["icon-told"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let which = if line.trim() == "cursor-told" { &cx.state.cursor } else { &cx.state.icon };
                let n = which.as_ref().and_then(|c| cx.state.told_each.get(&c.id())).copied().unwrap_or(0);
                format!("buffer {n}")
            }
            ["drag-icon", size @ ..] => {
                let (rgb, w, h) = match size {
                    [rgb, w, h] => (u32::from_str_radix(rgb, 16).unwrap(), w.parse().unwrap(), h.parse().unwrap()),
                    _ => (0x00ffff, 8, 8),
                };
                let icon = cx.compositor.create_surface(&cx.qh, ());
                let buf = cx.buffer(w, h, rgb);
                icon.attach(Some(&buf), 0, 0);
                icon.damage_buffer(0, 0, w, h);
                icon.commit();
                let mgr: WlDataDeviceManager = cx.globals.bind(&cx.qh, 1..=3, ()).expect("wl_data_device_manager");
                let src = mgr.create_data_source(&cx.qh, ());
                src.offer("text/plain".into());
                src.set_actions(wayland_client::protocol::wl_data_device_manager::DndAction::Copy);
                let dev = mgr.get_data_device(cx.state.seat.as_ref().unwrap(), &cx.qh, ());
                let (serial, wn) = (cx.last_press(), win.as_ref().unwrap());
                dev.start_drag(Some(&src), &wn.surface, Some(&icon), serial);
                cx.state.icon = Some(icon);
                cx.state.drag = Some((src, dev, mgr));
                cx.roundtrip();
                "ok".into()
            }
            ["drag-draw", rgb, w, h, offset @ ..] => {
                // The drag's picture drawn again, moved by wl_surface.offset.
                let (rgb, w, h): (u32, i32, i32) = (u32::from_str_radix(rgb, 16).unwrap(), w.parse().unwrap(), h.parse().unwrap());
                let s = cx.state.icon.clone().expect("a drag icon");
                if let [dx, dy] = offset {
                    s.offset(dx.parse().unwrap(), dy.parse().unwrap());
                }
                let buf = cx.buffer(w, h, rgb);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["drag-child", x, y, w, h, rgb] => {
                // A subsurface of the drag's picture.
                let (x, y, w, h): (i32, i32, i32, i32) = (x.parse().unwrap(), y.parse().unwrap(), w.parse().unwrap(), h.parse().unwrap());
                let sc: wayland_client::protocol::wl_subcompositor::WlSubcompositor = cx.globals.bind(&cx.qh, 1..=1, ()).expect("subcompositor");
                let icon = cx.state.icon.clone().expect("a drag icon");
                let s = cx.compositor.create_surface(&cx.qh, ());
                sc.get_subsurface(&s, &icon, &cx.qh, ()).set_position(x, y);
                let buf = cx.buffer(w, h, u32::from_str_radix(rgb, 16).unwrap());
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                icon.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["drag-cancel"] => {
                // The data source destroyed, as a toolkit does at Escape;
                // the picture's surface kept.
                cx.state.drag.as_ref().expect("a drag").0.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["drag-timed", rgb, w, h] => {
                // (A new buffer: a commit of damage alone draws no frame to
                // be presented.)
                let (rgb, w, h): (u32, i32, i32) = (u32::from_str_radix(rgb, 16).unwrap(), w.parse().unwrap(), h.parse().unwrap());
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                let s = cx.state.icon.clone().expect("a drag icon");
                let (d0, p0) = (cx.state.done, cx.state.presented);
                let buf = cx.buffer(w, h, rgb);
                s.frame(&cx.qh, ());
                p.feedback(&s, &cx.qh, ());
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.commit();
                cx.dispatch_until(Instant::now() + Duration::from_secs(2), |st| st.done > d0 && st.presented > p0);
                format!("callback {} presented {}", cx.state.done - d0, cx.state.presented - p0)
            }
            ["paced", n, ms] => {
                let n: u32 = n.parse().unwrap();
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                let (d0, p0) = (cx.state.done, cx.state.presented);
                let start = Instant::now();
                let end = start + Duration::from_millis(ms.parse().unwrap());
                let mut sent = 0;
                while cx.state.done - d0 < n && Instant::now() < end {
                    if cx.state.done - d0 == sent {
                        let wn = win.as_mut().unwrap();
                        cx.draw(wn);
                        wn.surface.frame(&cx.qh, ());
                        p.feedback(&wn.surface, &cx.qh, ());
                        wn.surface.commit();
                        sent += 1;
                    }
                    cx.dispatch_for(Duration::from_millis(5));
                }
                let took = start.elapsed().as_millis();
                cx.dispatch_for(Duration::from_millis(100));
                format!("done {} presented {} ms {took}", cx.state.done - d0, cx.state.presented - p0)
            }
            ["press-answer", ms] => {
                // What an app does with a press: at the button's, after MS, a new picture,
                // committed; its frame callback and `presented`, in ms after the commit (T2515).
                let ms: u64 = ms.parse().unwrap();
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                let b0 = cx.state.buttons;
                cx.dispatch_until(Instant::now() + Duration::from_secs(5), |st| st.buttons > b0);
                let pressed = cx.state.buttons > b0;
                cx.dispatch_for(Duration::from_millis(ms));
                let d0 = cx.state.done;
                cx.state.shown.clear();
                let wn = win.as_mut().unwrap();
                cx.draw(wn);
                wn.surface.frame(&cx.qh, ());
                p.feedback(&wn.surface, &cx.qh, ());
                wn.surface.commit();
                let (at, mono) = (Instant::now(), monotonic_ms());
                cx.dispatch_until(at + Duration::from_secs(2), |st| st.done > d0 && !st.shown.is_empty());
                let callback = cx.state.done_at.map_or(-1.0, |d| (d - at).as_secs_f64() * 1000.0);
                format!("pressed {} callback {callback:.1} presented {:.1}", u8::from(pressed), cx.state.shown.first().map_or(-1.0, |s| s - mono))
            }
            ["callback-loop", how, ms] => {
                // For MS, a frame callback asked and again each time one comes, with a commit:
                // `none` brings nothing else, `damage` a new picture, `outside` a new picture
                // whose damage is wholly outside it. Answers how many came (T2515).
                let ms: u64 = ms.parse().unwrap();
                // (A callback asked before, still on its way, is not counted.)
                cx.dispatch_for(Duration::from_millis(50));
                let (d0, end) = (cx.state.done, Instant::now() + Duration::from_millis(ms));
                let mut asked = 0;
                while Instant::now() < end {
                    if cx.state.done - d0 == asked {
                        let wn = win.as_mut().unwrap();
                        wn.surface.frame(&cx.qh, ());
                        match *how {
                            "damage" => cx.draw(wn),
                            "outside" => {
                                let buf = cx.buffer(wn.w, wn.h, wn.rgb);
                                wn.surface.attach(Some(&buf), 0, 0);
                                wn.surface.damage_buffer(100_000, 100_000, 1, 1);
                            }
                            _ => {}
                        }
                        wn.surface.commit();
                        asked += 1;
                    }
                    cx.dispatch_for(Duration::from_millis(1));
                }
                format!("done {}", cx.state.done - d0)
            }
            ["timed"] => {
                cx.dispatch_for(Duration::from_millis(50));
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                let d0 = cx.state.done;
                cx.state.shown.clear();
                let wn = win.as_mut().unwrap();
                cx.draw(wn);
                wn.surface.frame(&cx.qh, ());
                p.feedback(&wn.surface, &cx.qh, ());
                wn.surface.commit();
                let (at, mono) = (Instant::now(), monotonic_ms());
                cx.dispatch_until(at + Duration::from_secs(2), |st| st.done > d0 && !st.shown.is_empty());
                let callback = cx.state.done_at.map_or(-1.0, |d| (d - at).as_secs_f64() * 1000.0);
                format!("callback {callback:.1} presented {:.1}", cx.state.shown.first().map_or(-1.0, |s| s - mono))
            }
            ["pace", ms, work] => {
                let (ms, work): (u64, u64) = (ms.parse().unwrap(), work.parse().unwrap());
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                let (d0, b0, r0) = (cx.state.done, cx.state.buttons, cx.state.released);
                cx.state.shown_of.clear();
                let end = Instant::now() + Duration::from_millis(ms);
                let (mut seen, mut held, mut told) = (Vec::new(), Vec::new(), Vec::new());
                while Instant::now() < end {
                    let n = seen.len() as u32;
                    if cx.state.done - d0 == n {
                        // What came before it began to draw is in the frame.
                        seen.push(cx.state.buttons - b0);
                        told.push(monotonic_ms());
                        held.push(i64::from(n) - i64::from(cx.state.released - r0));
                        std::thread::sleep(Duration::from_millis(work));
                        let wn = win.as_mut().unwrap();
                        cx.draw(wn);
                        wn.surface.frame(&cx.qh, ());
                        cx.state.shown_of.push(None);
                        p.feedback(&wn.surface, &cx.qh, n as usize);
                        wn.surface.commit();
                    }
                    cx.dispatch_until(end, |st| st.done - d0 > n);
                }
                cx.dispatch_for(Duration::from_millis(200));
                serde_json::json!({"seen": seen, "shown": cx.state.shown_of, "held": held, "told": told}).to_string()
            }
            ["still", n] => {
                let wn = win.as_ref().unwrap();
                for _ in 0..n.parse::<u32>().unwrap() {
                    wn.surface.commit();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["token", which, app @ ..] => {
                let seat = cx.state.seat.clone().unwrap();
                let act: XdgActivationV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_activation_v1");
                let t = act.get_activation_token(&cx.qh, ());
                let serial = match *which {
                    "last" => Some(cx.state.input_serial),
                    "release" => Some(cx.state.release_serial),
                    "enter" => Some(cx.state.enter_serial),
                    "none" => None,
                    n => Some(n.parse().unwrap()),
                };
                if let Some(s) = serial {
                    t.set_serial(s, &seat);
                }
                if let [app] = app {
                    t.set_app_id(app.to_string());
                }
                if let Some(wn) = win.as_ref() {
                    t.set_surface(&wn.surface);
                }
                t.commit();
                cx.roundtrip();
                t.destroy();
                act.destroy();
                format!("token {}", cx.state.tokens.pop().unwrap_or_else(|| "(none)".into()))
            }
            // Another of these, driven through the socket at `path`, as a
            // terminal starts a program: this process's child, or left behind
            // by a shell that is the leader of its session (`left`), or in a
            // session of its own (`apart`).
            ["start", path, how @ ..] => {
                let me = std::env::current_exe().unwrap();
                let script = match how {
                    ["left"] => "(\"$0\" --connect \"$1\" &); sleep 3",
                    ["apart"] => "setsid -f \"$0\" --connect \"$1\"",
                    _ => "exec \"$0\" --connect \"$1\"",
                };
                let mut c = std::process::Command::new("setsid");
                c.args(["sh", "-c", script]).arg(me).arg(path).env_remove("PROBE_CONTROL").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
                format!("started {}", c.spawn().unwrap().id())
            }
            ["tokens", n] => {
                let act: XdgActivationV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_activation_v1");
                cx.state.tokens.clear();
                for i in 0..n.parse::<u32>().unwrap() {
                    let t = act.get_activation_token(&cx.qh, ());
                    t.commit();
                    if i % 50 == 49 {
                        cx.roundtrip();
                    }
                }
                cx.roundtrip();
                let all = std::mem::take(&mut cx.state.tokens);
                format!("tokens {} {}", all.first().unwrap(), all.last().unwrap())
            }
            ["extra-gone"] => {
                if let Some(wn) = extras.pop() {
                    wn.toplevel.destroy();
                    wn.xdg.destroy();
                    wn.surface.destroy();
                    cx.roundtrip();
                }
                format!("extras {}", extras.len())
            }
            ["close"] => {
                let wn = win.take().unwrap();
                // Its material object outlives it, inert (material.rs).
                cx.state.material_win = None;
                if let Some(s) = wn.shape {
                    s.destroy();
                }
                if let Some(d) = wn.decoration {
                    d.destroy();
                }
                wn.toplevel.destroy();
                wn.xdg.destroy();
                wn.surface.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["window-flood", n, w, h, rgb, times] => {
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let t0 = Instant::now();
                for _ in 0..times.parse::<usize>().unwrap() {
                    let mut all = Vec::new();
                    for _ in 0..n.parse::<usize>().unwrap() {
                        let surface = cx.compositor.create_surface(&cx.qh, ());
                        let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                        let toplevel = xdg.get_toplevel(&cx.qh, ());
                        let mut wn = Win { surface, xdg, toplevel, w, h, rgb, decoration: None, shape: None, kde: None, child: None, many: Vec::new(), draw: Draw::One, fractional: None };
                        cx.map(&mut wn, false);
                        all.push(wn);
                    }
                    // The last one's frame drawn: each was on the screen before any goes.
                    let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                    let last = all.last_mut().unwrap();
                    let before = cx.state.presented + cx.state.discarded;
                    p.feedback(&last.surface, &cx.qh, ());
                    cx.draw(last);
                    last.surface.commit();
                    let end = Instant::now() + Duration::from_secs(3);
                    while cx.state.presented + cx.state.discarded == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(5));
                    }
                    for wn in all.into_iter().rev() {
                        wn.toplevel.destroy();
                        wn.xdg.destroy();
                        wn.surface.destroy();
                    }
                    cx.roundtrip();
                }
                format!("ok {}", t0.elapsed().as_millis())
            }
            ["asked", how] => {
                UNASKED.store(*how == "off", std::sync::atomic::Ordering::Relaxed);
                "ok".into()
            }
            ["activate-extra", text] => {
                let act: XdgActivationV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_activation_v1");
                act.activate(text.to_string(), &extras.last().unwrap().surface);
                cx.roundtrip();
                act.destroy();
                "ok".into()
            }
            ["activate", text] => {
                let act: XdgActivationV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("xdg_activation_v1");
                act.activate(text.to_string(), &win.as_ref().unwrap().surface);
                cx.roundtrip();
                act.destroy();
                "ok".into()
            }
            // Every global it is offered, sorted.
            ["globals"] => {
                let mut names = cx.globals.contents().with_list(|l| l.iter().map(|g| g.interface.clone()).collect::<Vec<_>>());
                names.sort();
                names.join(" ")
            }
            ["has", name] => {
                let found = cx.globals.contents().with_list(|l| l.iter().any(|g| g.interface == *name));
                (if found { "yes" } else { "no" }).to_string()
            }
            ["number", name] => {
                cx.globals.contents().with_list(|l| l.iter().find(|g| g.interface == *name).map_or(0, |g| g.name)).to_string()
            }
            ["idle-ask", name, ms, input @ ..] => {
                let m: ExtIdleNotifierV1 = cx.globals.bind(&cx.qh, 2..=2, ()).expect("ext_idle_notifier_v1");
                let (seat, ms) = (cx.state.seat.clone().unwrap(), ms.parse().unwrap());
                let asked = Instant::now();
                let n = if input == ["input"] { m.get_input_idle_notification(ms, &seat, &cx.qh, ()) } else { m.get_idle_notification(ms, &seat, &cx.qh, ()) };
                m.destroy();
                cx.state.idle.insert(n.id(), (asked, Vec::new()));
                notices.insert(name.to_string(), n);
                cx.roundtrip();
                "ok".into()
            }
            ["idle-told", name] => {
                cx.roundtrip();
                let told = &cx.state.idle[&notices[*name].id()].1;
                if told.is_empty() { "-".into() } else { told.join(" ") }
            }
            ["idle-drop", name] => {
                notices.remove(*name).unwrap().destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["keep-awake", "on"] => {
                let m: ZwpIdleInhibitManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("zwp_idle_inhibit_manager_v1");
                keepers.push(m.create_inhibitor(&win.as_ref().unwrap().surface, &cx.qh, ()));
                m.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["keep-awake", "many", n] => {
                let m: ZwpIdleInhibitManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("zwp_idle_inhibit_manager_v1");
                for _ in 0..n.parse().unwrap() {
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    keepers.push(m.create_inhibitor(&surface, &cx.qh, ()));
                }
                m.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["keep-awake", "drop", n] => {
                keepers.remove(n.parse().unwrap()).destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["keep-awake", "off"] => {
                keepers.drain(..).for_each(|k| k.destroy());
                cx.roundtrip();
                "ok".into()
            }
            ["awake-ask", app, n @ ..] => match cx.globals.bind::<RougeAwakeManagerV1, _, _>(&cx.qh, 1..=1, ()) {
                Ok(m) => {
                    for _ in 0..n.first().map_or(1, |n| n.parse().unwrap()) {
                        asks.push(m.ask(app.to_string(), &cx.qh, ()));
                    }
                    m.destroy();
                    cx.roundtrip();
                    "ok".into()
                }
                Err(e) => format!("refused: {e}"),
            },
            ["press-goes-to", token, app] => match cx.globals.bind::<RougePressManagerV1, _, _>(&cx.qh, 2..=2, ()) {
                Ok(m) => {
                    m.goes_to(token.to_string(), app.to_string());
                    m.destroy();
                    cx.roundtrip();
                    "ok".into()
                }
                Err(e) => format!("refused: {e}"),
            },
            ["press-ask", app] => match cx.globals.bind::<RougePressManagerV1, _, _>(&cx.qh, 1..=1, ()) {
                Ok(m) => {
                    let one = m.ask(app.to_string(), &cx.qh, ());
                    cx.roundtrip();
                    one.destroy();
                    m.destroy();
                    cx.state.press_answer.take().unwrap_or_else(|| "no answer".into())
                }
                Err(e) => format!("refused: {e}"),
            },
            ["parent-ask", app, process @ ..] => match cx.globals.bind::<RougeParentManagerV1, _, _>(&cx.qh, 2..=2, ()) {
                Ok(m) => {
                    // "-": no id. With a number, the caller's process too.
                    let app = if *app == "-" { String::new() } else { app.to_string() };
                    parents.push(match process {
                        [p] => m.ask_caller(app, p.parse().unwrap(), &cx.qh, ()),
                        _ => m.ask(app, &cx.qh, ()),
                    });
                    cx.roundtrip();
                    m.destroy();
                    cx.state.parent_answer.take().unwrap_or_else(|| "no answer".into())
                }
                Err(e) => format!("refused: {e}"),
            },
            ["parent-drop"] => {
                parents.drain(..).for_each(|p| p.destroy());
                cx.roundtrip();
                "ok".into()
            }
            ["awake-ask-drop", n] => {
                asks.remove(n.parse().unwrap()).destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["app-menus", "give", service, path, on @ ..] => {
                let m: OrgKdeKwinAppmenuManager = cx.globals.bind(&cx.qh, 2..=2, ()).expect("org_kde_kwin_appmenu_manager");
                let window = if on == ["extra"] { extras.last().unwrap() } else { win.as_ref().unwrap() };
                let one = m.create(&window.surface, &cx.qh, ());
                one.set_address(service.to_string(), path.to_string());
                menus.push(one);
                m.release();
                cx.roundtrip();
                "ok".into()
            }
            ["app-menus", "set", n, service, path] => {
                menus[n.parse::<usize>().unwrap()].set_address(service.to_string(), path.to_string());
                cx.roundtrip();
                "ok".into()
            }
            // So many addresses, one after the other, the last `/flood/N`.
            ["app-menus", "flood", n, count] => {
                let one = &menus[n.parse::<usize>().unwrap()];
                for i in 1..=count.parse::<u32>().unwrap() {
                    one.set_address(":1.7".to_string(), format!("/flood/{i}"));
                    if i % 100 == 0 {
                        cx.roundtrip();
                    }
                }
                cx.roundtrip();
                "ok".into()
            }
            ["app-menus", "drop", n] => {
                menus.remove(n.parse().unwrap()).release();
                cx.roundtrip();
                "ok".into()
            }
            ["layer", name, layer, w, h, rgb, opts @ ..] => {
                use zwlr_layer_shell_v1::Layer as L;
                use zwlr_layer_surface_v1::{Anchor, KeyboardInteractivity as K};
                let shell: ZwlrLayerShellV1 = cx.globals.bind(&cx.qh, 1..=4, ()).expect("layer-shell");
                let layer = match *layer {
                    "background" => L::Background,
                    "bottom" => L::Bottom,
                    "top" => L::Top,
                    _ => L::Overlay,
                };
                let (w, h, rgb): (u32, u32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let mut first = false;
                // `zone-later=MS`: the first commit carries no exclusive
                // zone; it comes MS after the configure, with the buffer,
                // as kit's shell surface gives it (T351).
                let mut zone_later: Option<u64> = None;
                let mut zone: Option<i32> = None;
                // The name is the namespace, as kit's ShellSurface's is.
                // `screen=N`: the N-th output the compositor offers, `screen=kept` the one
                // `output-told N` bound, else one of its choosing.
                let output: Option<WlOutput> = opts.iter().find_map(|o| o.strip_prefix("screen=")).map(|n| {
                    cx.roundtrip();
                    if n == "kept" {
                        return cx.state.kept_output.clone().expect("an output kept");
                    }
                    let names: Vec<u32> = cx.globals.contents().with_list(|all| all.iter().filter(|g| g.interface == "wl_output").map(|g| g.name).collect());
                    cx.globals.registry().bind(names[n.parse::<usize>().unwrap()], 1, &cx.qh, ())
                });
                // `fractional`: drawn at the fractional scale told, a pattern, through a viewport.
                // (Made before the first commit, so that it is told by the configure.)
                let scaled = opts.contains(&"fractional").then(|| {
                    let m: WpFractionalScaleManagerV1 = cx.globals.bind(&cx.qh, 1..=1, ()).expect("fractional scale manager");
                    let v: WpViewporter = cx.globals.bind(&cx.qh, 1..=1, ()).expect("viewporter");
                    (m.get_fractional_scale(&surface, &cx.qh, ()), v.get_viewport(&surface, &cx.qh, ()))
                });
                let ls = shell.get_layer_surface(&surface, output.as_ref(), layer, name.to_string(), &cx.qh, ());
                ls.set_size(w, h);
                for o in opts {
                    match o.split_once('=') {
                        Some(("anchor", a)) => {
                            let mut an = Anchor::empty();
                            for c in a.chars() {
                                an |= match c {
                                    't' => Anchor::Top,
                                    'b' => Anchor::Bottom,
                                    'l' => Anchor::Left,
                                    _ => Anchor::Right,
                                };
                            }
                            ls.set_anchor(an);
                        }
                        Some(("exclusive", n)) => zone = Some(n.parse().unwrap()),
                        Some(("zone-later", ms)) => zone_later = Some(ms.parse().unwrap()),
                        Some(("margin", n)) => {
                            // N, or TOP,RIGHT,BOTTOM,LEFT
                            let m: Vec<i32> = n.split(',').map(|v| v.parse().unwrap()).collect();
                            match m.as_slice() {
                                [t, r, b, l] => ls.set_margin(*t, *r, *b, *l),
                                _ => ls.set_margin(m[0], m[0], m[0], m[0]),
                            }
                        }
                        Some(("keyboard", k)) => ls.set_keyboard_interactivity(match k {
                            "exclusive" => K::Exclusive,
                            "ondemand" => K::OnDemand,
                            _ => K::None,
                        }),
                        None if *o == "first" => first = true,
                        _ => {}
                    }
                }
                if let (Some(n), None) = (zone, zone_later) {
                    ls.set_exclusive_zone(n);
                }
                cx.state.layer_size = None;
                let (closed, asked) = (cx.state.layers_closed, Instant::now());
                surface.commit();
                // (A surface the compositor closes at once is never configured.)
                while cx.state.layer_size.is_none() && cx.state.layers_closed == closed && asked.elapsed() < Duration::from_secs(3) {
                    cx.dispatch_for(Duration::from_millis(50));
                }
                if let Some((cw, ch)) = cx.state.layer_size {
                    if let Some(ms) = zone_later {
                        cx.dispatch_for(Duration::from_millis(ms));
                        ls.set_exclusive_zone(zone.unwrap_or(0));
                    }
                    let (bw, bh) = (if cw > 0 { cw } else { w } as i32, if ch > 0 { ch } else { h } as i32);
                    let (buf, bw, bh) = match &scaled {
                        Some((f, viewport)) => {
                            cx.roundtrip();
                            let f = cx.state.told_fractional_each.get(&f.id()).copied().unwrap_or(120) as f64 / 120.0;
                            viewport.set_destination(bw, bh);
                            let (pw, ph) = ((bw as f64 * f).round() as i32, (bh as f64 * f).round() as i32);
                            (cx.pattern(pw, ph, rgb), pw, ph)
                        }
                        None => (cx.layer_buffer(bw, bh, rgb, opts), bw, bh),
                    };
                    cx.layer_opaque(&surface, opts);
                    surface.attach(Some(&buf), 0, 0);
                    surface.damage_buffer(0, 0, bw, bh);
                    cx.state.layer_commit_at = Some(Instant::now());
                    if first {
                        surface.frame(&cx.qh, ());
                        let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                        p.feedback(&surface, &cx.qh, ());
                    }
                    surface.commit();
                    cx.roundtrip();
                    layers.insert(name.to_string(), (surface, ls));
                    format!("configured {cw} {ch}")
                } else {
                    layers.insert(name.to_string(), (surface, ls));
                    (if cx.state.layers_closed > closed { "closed" } else { "unanswered" }).to_string()
                }
            }
            ["layer-anchor", name, a] => {
                use zwlr_layer_surface_v1::Anchor;
                let (s, l) = &layers[*name];
                let mut an = Anchor::empty();
                for c in a.chars() {
                    an |= match c {
                        't' => Anchor::Top,
                        'b' => Anchor::Bottom,
                        'l' => Anchor::Left,
                        _ => Anchor::Right,
                    };
                }
                l.set_anchor(an);
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["layer-commit", name, rest @ ..] => {
                let (s, _) = &layers[*name];
                s.frame(&cx.qh, ());
                let p: WpPresentation = cx.globals.bind(&cx.qh, 1..=1, ()).expect("wp_presentation");
                p.feedback(s, &cx.qh, ());
                if rest == ["damage"] {
                    s.damage_buffer(0, 0, 1, 1);
                }
                cx.state.layer_commit_at = Some(Instant::now());
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["layer-first", ms, d, n] => {
                let (d, n): (u32, u32) = (d.parse().unwrap(), n.parse().unwrap());
                let end = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                while (cx.state.done < d || cx.state.presented + cx.state.discarded < n) && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(5));
                }
                let st = &cx.state;
                let after = |t: Option<Instant>| match (st.layer_commit_at, t) {
                    (Some(c), Some(t)) if t >= c => format!("{}", (t - c).as_millis()),
                    _ => "-1".into(),
                };
                format!("done {} presented {} discarded {} after {} {}", st.done, st.presented, st.discarded, after(st.done_at), after(st.feedback_at))
            }
            ["layer-zone", name, n] => {
                let (s, l) = &layers[*name];
                l.set_exclusive_zone(n.parse().unwrap());
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["layer-keyboard", name, k] => {
                use zwlr_layer_surface_v1::KeyboardInteractivity as K;
                let (s, l) = &layers[*name];
                l.set_keyboard_interactivity(match *k {
                    "exclusive" => K::Exclusive,
                    "ondemand" => K::OnDemand,
                    _ => K::None,
                });
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["layer-draw", name, w, h, rgb, opts @ ..] => {
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let buf = cx.layer_buffer(w, h, rgb, opts);
                let (s, l) = &layers[*name];
                cx.layer_opaque(s, opts);
                l.set_size(w as u32, h as u32);
                s.attach(Some(&buf), 0, 0);
                s.damage_buffer(0, 0, w, h);
                s.frame(&cx.qh, ());
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            // A size asked for by itself, as a client that holds its picture
            // until it is answered does.
            ["layer-ask", name, size @ ..] => {
                let (s, l) = &layers[*name];
                if let [w, h] = size {
                    l.set_size(w.parse().unwrap(), h.parse().unwrap());
                }
                cx.roundtrip();
                cx.state.layer_size = None;
                s.commit();
                let end = Instant::now() + Duration::from_millis(300);
                while cx.state.layer_size.is_none() && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(5));
                }
                cx.state.layer_size.map_or_else(|| "none".into(), |(w, h)| format!("configured {w} {h}"))
            }
            // Moved to another layer.
            ["layer-level", name, level] => {
                use zwlr_layer_shell_v1::Layer as L;
                let (s, l) = &layers[*name];
                l.set_layer(match *level {
                    "background" => L::Background,
                    "bottom" => L::Bottom,
                    "top" => L::Top,
                    _ => L::Overlay,
                });
                s.commit();
                cx.roundtrip();
                "ok".into()
            }
            // Its picture taken away: whether a configure came for that.
            ["layer-unmap", name] => {
                cx.state.layer_size = None;
                let s = &layers[*name].0;
                s.attach(None, 0, 0);
                s.commit();
                cx.dispatch_for(Duration::from_millis(150));
                if cx.state.layer_size.is_some() { "configured" } else { "none" }.into()
            }
            // And shown again, as a new one: the size it is told.
            ["layer-map", name, w, h, rgb, opts @ ..] => {
                let (w, h, rgb): (i32, i32, u32) = (w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap());
                let (s, l) = &layers[*name];
                l.set_size(w as u32, h as u32);
                l.set_keyboard_interactivity(zwlr_layer_surface_v1::KeyboardInteractivity::Exclusive);
                cx.state.layer_size = None;
                s.commit();
                let end = Instant::now() + Duration::from_secs(2);
                while cx.state.layer_size.is_none() && Instant::now() < end {
                    cx.dispatch_for(Duration::from_millis(20));
                }
                let told = cx.state.layer_size;
                if told.is_some() {
                    let buf = cx.layer_buffer(w, h, rgb, opts);
                    cx.layer_opaque(s, opts);
                    s.attach(Some(&buf), 0, 0);
                    s.damage_buffer(0, 0, w, h);
                    s.commit();
                    cx.roundtrip();
                }
                told.map_or("none".into(), |(w, h)| format!("configured {w} {h}"))
            }
            // A popup of a layer surface that is asked for, and what comes of it.
            ["layer-input", name, of @ ..] => {
                let of: Vec<i32> = of.iter().map(|v| v.parse().unwrap()).collect();
                let r = cx.compositor.create_region(&cx.qh, ());
                r.add(of[0], of[1], of[2], of[3]);
                layers[*name].0.set_input_region(Some(&r));
                r.destroy();
                layers[*name].0.commit();
                cx.roundtrip();
                "ok".into()
            }
            ["popup-ask", name, under @ ..] => {
                let before = cx.state.popup_done;
                cx.state.popup_configured = false;
                let pos: XdgPositioner = cx.wm.create_positioner(&cx.qh, ());
                pos.set_size(40, 40);
                pos.set_anchor_rect(10, 10, 1, 1);
                let surface = cx.compositor.create_surface(&cx.qh, ());
                let xdg = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                let p = xdg.get_popup(None, &pos, &cx.qh, ());
                layers[*name].1.get_popup(&p);
                let under = under.first().map(|_| {
                    let surface = cx.compositor.create_surface(&cx.qh, ());
                    let of = cx.wm.get_xdg_surface(&surface, &cx.qh, ());
                    (of.get_popup(Some(&xdg), &pos, &cx.qh, ()), of, surface)
                });
                surface.commit();
                cx.dispatch_for(Duration::from_millis(150));
                let answer = format!("done {} configured {}", cx.state.popup_done - before, cx.state.popup_configured);
                if let Some((p, of, surface)) = under {
                    p.destroy();
                    of.destroy();
                    surface.destroy();
                }
                p.destroy();
                xdg.destroy();
                surface.destroy();
                cx.roundtrip();
                answer
            }
            // How often its surfaces were told that they are on an output, and
            // that they are not.
            // `output-told N`: the N-th output offered is bound, to hear of it too.
            ["output-told", which @ ..] => {
                if let Some(n) = which.first() {
                    // (A screen just added may not have been announced to this client yet.)
                    cx.roundtrip();
                    let names: Vec<u32> = cx.globals.contents().with_list(|all| all.iter().filter(|g| g.interface == "wl_output").map(|g| g.name).collect());
                    cx.state.kept_output = Some(cx.globals.registry().bind(names[n.parse::<usize>().unwrap()], 1, &cx.qh, ()));
                    cx.roundtrip();
                } else if !std::mem::replace(&mut cx.state.has_output, true) {
                    let _: WlOutput = cx.globals.bind(&cx.qh, 1..=4, ()).expect("an output");
                    cx.roundtrip();
                }
                cx.dispatch_for(Duration::from_millis(50));
                format!("enter {} leave {}", cx.state.on_output.0, cx.state.on_output.1)
            }
            // The process ends, and what it holds goes on in a child of its: its
            // connections, this one too.
            ["outlive"] => {
                // SAFETY: one thread; the parent ends there and then.
                if unsafe { libc::fork() } != 0 {
                    unsafe { libc::_exit(1) };
                }
                format!("pid {}", std::process::id())
            }
            ["layer-frames", name, ms, new @ ..] => {
                let s = layers[*name].0.clone();
                let picture = if let [w, h, rgb] = new { Some(cx.layer_buffer(w.parse().unwrap(), h.parse().unwrap(), u32::from_str_radix(rgb, 16).unwrap(), &["argb"])) } else { None };
                let (end, start) = (Instant::now() + Duration::from_millis(ms.parse().unwrap()), cx.state.done);
                let mut is_new = false;
                while Instant::now() < end {
                    let before = cx.state.done;
                    is_new = !is_new;
                    s.frame(&cx.qh, ());
                    if is_new && picture.is_some() {
                        s.attach(picture.as_ref(), 0, 0);
                    }
                    if is_new || picture.is_none() {
                        s.damage_buffer(0, 0, 1, 1);
                    }
                    s.commit();
                    while cx.state.done == before && Instant::now() < end {
                        cx.dispatch_for(Duration::from_millis(5));
                    }
                }
                format!("done {}", cx.state.done - start)
            }
            ["layer-destroy", name, menu @ ..] => {
                if let (["menu"], Some(p)) = (menu, popup.take_if(|_| !menu.is_empty())) {
                    p.popup.destroy();
                    p.xdg.destroy();
                    p.surface.destroy();
                }
                if let Some((s, l)) = layers.remove(*name) {
                    l.destroy();
                    s.destroy();
                }
                cx.roundtrip();
                "ok".into()
            }
            ["kfocus" | "pfocus" | "keys-on" | "kevents"] => {
                // Where the keyboard is (or the pointer, or each key came):
                // the window, its popup, the popup's submenu, a window with a
                // name, another surface, none.
                cx.dispatch_for(Duration::from_millis(100));
                let id = |s: Option<&WlSurface>| s.map(wayland_client::Proxy::id);
                let (main, menu, sub) = (id(win.as_ref().map(|w| &w.surface)), id(popup.as_ref().map(|p| &p.surface)), id(submenu.as_ref().map(|p| &p.surface)));
                let name = |on: &Option<wayland_client::backend::ObjectId>| match on {
                    None => "none",
                    Some(_) if *on == main => "main",
                    Some(_) if *on == menu => "popup",
                    Some(_) if *on == sub => "submenu",
                    Some(i) => dialogs.windows.iter().find(|(_, d)| d.win.surface.id() == *i).map_or("other", |(n, _)| n),
                };
                if a[0] == "kfocus" {
                    format!("kfocus {}", name(&cx.state.kb_on))
                } else if a[0] == "pfocus" {
                    format!("pfocus {}", name(&cx.state.pointer_on))
                } else if a[0] == "kevents" {
                    let on: Vec<String> =
                        std::mem::take(&mut cx.state.kb_events).iter().map(|(enter, s)| format!("{}:{}", if *enter { "enter" } else { "leave" }, name(s))).collect();
                    format!("kevents {}", if on.is_empty() { "-".to_string() } else { on.join(",") })
                } else {
                    let on: Vec<&str> = std::mem::take(&mut cx.state.keys_on).iter().map(name).collect();
                    format!("keys-on {}", if on.is_empty() { "-".to_string() } else { on.join(",") })
                }
            }
            // `drag copy`: one that a window taking it can be dropped on.
            ["drag", with @ ..] => {
                // wl_data_device.start_drag from the window, with the last
                // press's serial (the press still held), or the one given.
                let m: WlDataDeviceManager = cx.globals.bind(&cx.qh, 1..=3, ()).expect("data device manager");
                let source: WlDataSource = m.create_data_source(&cx.qh, ());
                if with.contains(&"files") {
                    source.offer("text/uri-list".into());
                    (cx.state.copied, cx.state.picture) = ("file:///dragged".into(), 0);
                }
                source.offer("text/plain".into());
                cx.more_types(&source);
                // `say=WORD`: what it answers each read with; `picture=N`: an image/png of N bytes.
                for word in with {
                    if let Some(said) = word.strip_prefix("say=") {
                        cx.state.copied = said.to_string();
                    }
                    if let Some(bytes) = word.strip_prefix("long=") {
                        cx.state.copied = "a".repeat(bytes.parse().expect("a size"));
                        source.offer("text/plain;charset=utf-8".into());
                    }
                    if let Some(bytes) = word.strip_prefix("picture=") {
                        source.offer("image/png".into());
                        cx.state.picture = bytes.parse().expect("a size");
                    }
                }
                if with.contains(&"copy") {
                    source.set_actions(wayland_client::protocol::wl_data_device_manager::DndAction::Copy);
                }
                if with.contains(&"move-only") {
                    source.set_actions(wayland_client::protocol::wl_data_device_manager::DndAction::Move);
                }
                if with.contains(&"move") {
                    use wayland_client::protocol::wl_data_device_manager::DndAction;
                    source.set_actions(DndAction::Copy | DndAction::Move);
                }
                let dev: WlDataDevice = m.get_data_device(cx.state.seat.as_ref().unwrap(), &cx.qh, ());
                let last = cx.last_press();
                let serial = with.iter().find_map(|n| n.parse().ok()).unwrap_or(last);
                let origin = if with.contains(&"popup") { &popup.as_ref().expect("a popup first").surface } else { &win.as_ref().unwrap().surface };
                dev.start_drag((!with.contains(&"nosource")).then_some(&source), origin, None, serial);
                cx.roundtrip();
                drags.push((source, dev));
                "ok".into()
            }
            // The clipboard (T609): what is copied is given to it at each
            // focus from now on, as to a toolkit.
            ["clipboard", version @ ..] => {
                if let Some(v) = version.first() {
                    let v = v.parse().unwrap();
                    let mgr: WlDataDeviceManager = cx.globals.bind(&cx.qh, v..=v, ()).expect("wl_data_device_manager");
                    let dev = mgr.get_data_device(cx.state.seat.as_ref().unwrap(), &cx.qh, ());
                    cx.state.clipboard = Some((mgr, dev));
                    cx.roundtrip();
                }
                cx.clipboard();
                "ok".into()
            }
            ["copy", words @ ..] => {
                let (mgr, dev) = cx.clipboard();
                let source: WlDataSource = mgr.create_data_source(&cx.qh, ());
                source.offer("text/plain".into());
                cx.more_types(&source);
                (cx.state.copied, cx.state.picture) = (words.join(" "), 0);
                dev.set_selection(Some(&source), cx.state.input_serial);
                cx.state.copy_source = Some(source);
                cx.roundtrip();
                "ok".into()
            }
            ["copy-files", words @ ..] => {
                let (mgr, dev) = cx.clipboard();
                let source: WlDataSource = mgr.create_data_source(&cx.qh, ());
                source.offer("text/uri-list".into());
                source.offer("text/plain".into());
                (cx.state.copied, cx.state.picture) = (words.join(" "), 0);
                dev.set_selection(Some(&source), cx.state.input_serial);
                cx.state.copy_source = Some(source);
                cx.roundtrip();
                "ok".into()
            }
            ["asks", n, mime, rest @ ..] => {
                cx.roundtrip();
                let offer = if rest == ["copy"] { &cx.state.selection } else { &cx.state.drag_offer };
                match offer.clone() {
                    None => "nothing".into(),
                    Some(offer) => {
                        for _ in 0..n.parse().unwrap() {
                            let (read, write) = std::io::pipe().expect("a pipe");
                            offer.receive(mime.to_string(), write.as_fd());
                            drop(write);
                            cx.roundtrip();
                            cx.state.pastings.push(read);
                        }
                        "asked".into()
                    }
                }
            }
            ["answers"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let (mut waiting, mut empty, mut given) = (Vec::new(), 0, 0);
                for pipe in std::mem::take(&mut cx.state.pastings) {
                    let mut ask = libc::pollfd { fd: std::os::fd::AsRawFd::as_raw_fd(&pipe), events: libc::POLLIN, revents: 0 };
                    // SAFETY: one pollfd of ours, and no wait.
                    unsafe { libc::poll(&mut ask, 1, 0) };
                    match ask.revents {
                        0 => waiting.push(pipe),
                        r if r & libc::POLLIN != 0 => given += 1,
                        _ => empty += 1,
                    }
                }
                let n = waiting.len();
                cx.state.pastings = waiting;
                format!("waiting {n} empty {empty} given {given}")
            }
            ["finish", which @ ..] => {
                let offer = if which == ["left"] { &cx.state.left_offer } else { &cx.state.drag_offer };
                offer.as_ref().expect("a drag over it").finish();
                cx.roundtrip();
                "ok".into()
            }
            // What it accepts, or its action, taken back: "ok".
            [word @ ("reject" | "set-none")] => {
                let offer = cx.state.drag_offer.as_ref().expect("a drag over it");
                if *word == "reject" {
                    offer.accept(0, None);
                } else {
                    use wayland_client::protocol::wl_data_device_manager::DndAction;
                    offer.set_actions(DndAction::empty(), DndAction::empty());
                }
                cx.roundtrip();
                "ok".into()
            }
            ["drag-performed"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("performed {}", cx.state.drag_performed)
            }
            ["decline"] => {
                cx.state.drag_offer.as_ref().expect("a drag over it").destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["finished"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("finished {}", cx.state.finished)
            }
            ["drag-destroy"] => {
                drags.last().expect("a drag").0.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["forget"] => {
                cx.state.pastings.clear();
                "ok".into()
            }
            ["sent"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("sent {}", cx.state.sends)
            }
            ["actions"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("actions {}", cx.state.source_actions)
            }
            ["copy-own", words @ ..] => {
                let (mgr, dev) = cx.clipboard();
                let source: WlDataSource = mgr.create_data_source(&cx.qh, ());
                source.offer("text/plain".into());
                cx.state.copied_own.insert(source.id(), words.join(" "));
                dev.set_selection(Some(&source), cx.state.input_serial);
                cx.roundtrip();
                "ok".into()
            }
            ["copy-drop"] => {
                cx.state.copy_source.take().expect("a copy").destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["copy-none"] => {
                cx.clipboard().1.set_selection(None, cx.state.input_serial);
                cx.roundtrip();
                "ok".into()
            }
            ["keep-offers", devices, n] => {
                let (mgr, dev) = cx.clipboard();
                let seat = cx.state.seat.clone().unwrap();
                let _more: Vec<WlDataDevice> = (0..devices.parse().unwrap()).map(|_| mgr.get_data_device(&seat, &cx.qh, ())).collect();
                let mut r = Ok(0);
                for _ in 0..n.parse().unwrap() {
                    let source: WlDataSource = mgr.create_data_source(&cx.qh, ());
                    source.offer("text/plain".into());
                    cx.state.more_types = (255, 63);
                    cx.more_types(&source);
                    dev.set_selection(Some(&source), cx.state.input_serial);
                    r = cx.queue.roundtrip(&mut cx.state);
                    if r.is_err() {
                        break;
                    }
                }
                r.map_or_else(|e| format!("dead {e}"), |_| "ok".into())
            }
            ["copy-picture", n] => {
                let (mgr, dev) = cx.clipboard();
                let source: WlDataSource = mgr.create_data_source(&cx.qh, ());
                source.offer("image/png".into());
                cx.state.picture = n.parse().unwrap();
                dev.set_selection(Some(&source), cx.state.input_serial);
                cx.roundtrip();
                "ok".into()
            }
            ["types", n, len] => {
                cx.state.more_types = (n.parse().unwrap(), len.parse().unwrap());
                "ok".into()
            }
            ["told-types"] => {
                cx.roundtrip();
                let t = &cx.state.told_types;
                let mut r = format!("{} types {} bytes", t.len(), t.iter().map(String::len).sum::<usize>());
                if let Some(first) = t.first() {
                    r += &format!(" first {first}");
                }
                if let [_, .., last] = &t[..] {
                    r += &format!(" last {}", last.trim_end_matches('-'));
                }
                let is_ours = t.get(1).is_some_and(|t| t.starts_with("x/"));
                if is_ours && t[1..].iter().enumerate().any(|(i, t)| t.trim_end_matches('-') != format!("x/{i}")) {
                    r += " out of order";
                }
                r
            }
            // Asks for what is copied; `pasted` reads it, once its owner had
            // the time to send it.
            ["paste", rest @ ..] => {
                cx.roundtrip();
                let offer = match rest {
                    ["dragged"] => &cx.state.drag_offer,
                    ["older"] => &cx.state.older,
                    _ => &cx.state.selection,
                };
                match offer {
                    None => "nothing".into(),
                    Some(offer) => {
                        let (read, write) = std::io::pipe().expect("a pipe");
                        offer.receive(if rest == ["picture"] { "image/png" } else { "text/plain" }.into(), write.as_fd());
                        cx.state.pasting = Some(read);
                        cx.roundtrip();
                        "asked".into()
                    }
                }
            }
            ["pasted"] => match cx.state.pasting.take() {
                None => "nothing".into(),
                Some(mut read) => {
                    let mut got = Vec::new();
                    std::io::Read::read_to_end(&mut read, &mut got).expect("what is pasted");
                    match std::str::from_utf8(&got) {
                        Ok(text) => format!("text {text}"),
                        Err(_) => format!("bytes {} sum {}", got.len(), got.iter().map(|b| u64::from(*b)).sum::<u64>()),
                    }
                }
            },
            ["offers"] => {
                cx.roundtrip();
                format!("offers {} after {}", cx.state.offers.0, cx.state.offers.1)
            }
            ["pastes", n] => {
                cx.roundtrip();
                let offer = cx.state.selection.clone().expect("something is copied");
                for _ in 0..n.parse().unwrap() {
                    let (read, write) = std::io::pipe().expect("a pipe");
                    offer.receive("text/plain".into(), write.as_fd());
                    drop(write);
                    cx.roundtrip();
                    cx.state.pastings.push(read);
                }
                let is_empty = |p: &&std::io::PipeReader| {
                    let mut ask = libc::pollfd { fd: std::os::fd::AsRawFd::as_raw_fd(*p), events: libc::POLLIN, revents: 0 };
                    // SAFETY: one pollfd of ours, and no wait.
                    unsafe { libc::poll(&mut ask, 1, 0) == 1 && ask.revents & libc::POLLIN == 0 }
                };
                format!("empty {}", cx.state.pastings.iter().filter(is_empty).count())
            }
            // As Chromium reads a drag: all that was asked, to its end, before it looks at what else
            // it was told. "bytes N sum S words W dropped D": D drops had been told by the end.
            ["read-all"] => {
                let mut pipes = std::mem::take(&mut cx.state.pastings);
                let (mut all, mut some) = (Vec::new(), [0u8; 4096]);
                let until = std::time::Instant::now() + Duration::from_secs(20);
                while !pipes.is_empty() && std::time::Instant::now() < until {
                    cx.dispatch_for(Duration::from_millis(1));
                    pipes.retain_mut(|pipe| {
                        let mut ask = libc::pollfd { fd: std::os::fd::AsRawFd::as_raw_fd(pipe), events: libc::POLLIN, revents: 0 };
                        // SAFETY: one pollfd of ours, and no wait.
                        while unsafe { libc::poll(&mut ask, 1, 0) } > 0 {
                            match std::io::Read::read(pipe, &mut some) {
                                Ok(0) | Err(_) => return false,
                                Ok(n) => all.extend_from_slice(&some[..n]),
                            }
                        }
                        true
                    });
                }
                let dropped = cx.state.dragged.1;
                let sum = all.iter().fold(0u64, |s, b| s.wrapping_mul(31).wrapping_add(u64::from(*b)));
                let words = String::from_utf8(all.iter().take(40).copied().collect()).unwrap_or_else(|_| "-".into());
                format!("bytes {} open {} sum {} dropped {dropped} words {}", all.len(), pipes.len(), sum % 1_000_000, words.replace('\n', " "))
            }
            // A read whose writing end is kept, and `flags`: whether any of those has been made one
            // that does not wait.
            ["asks-kept", mime] => {
                cx.roundtrip();
                match cx.state.drag_offer.clone() {
                    None => "nothing".into(),
                    Some(offer) => {
                        let (read, write) = std::io::pipe().expect("a pipe");
                        offer.receive(mime.to_string(), write.as_fd());
                        cx.roundtrip();
                        cx.state.kept.push((read, write));
                        "asked".into()
                    }
                }
            }
            ["flags"] => {
                let set = |(_, w): &(std::io::PipeReader, std::io::PipeWriter)| {
                    // SAFETY: flags of a descriptor of ours.
                    (unsafe { libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(w), libc::F_GETFL) }) & libc::O_NONBLOCK != 0
                };
                format!("kept {} nonblocking {}", cx.state.kept.len(), cx.state.kept.iter().filter(|p| set(p)).count())
            }
            ["pasted-all"] => {
                let given = std::mem::take(&mut cx.state.pastings).into_iter().filter(|read| {
                    let mut text = String::new();
                    std::io::Read::read_to_string(&mut &*read, &mut text).expect("what is pasted");
                    !text.is_empty()
                });
                format!("given {}", given.count())
            }
            ["drag-cancelled"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("cancelled {}", cx.state.drag_cancelled)
            }
            ["drop-main"] => {
                // The window and the xdg_wm_base it was made on, destroyed
                // (its popup first, if any).
                if let Some(pp) = popup.take() {
                    pp.popup.destroy();
                    pp.xdg.destroy();
                    pp.surface.destroy();
                }
                let wn = win.take().unwrap();
                wn.toplevel.destroy();
                wn.xdg.destroy();
                wn.surface.destroy();
                cx.wm.destroy();
                cx.roundtrip();
                "ok".into()
            }
            ["keys"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("keys {} enter {} releases {}", cx.state.keys, cx.state.kb_enters, cx.state.key_releases)
            }
            // The keys the last keyboard enter listed as held, as evdev codes.
            ["typed"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let st = &mut cx.state;
                let name = st.xkb.as_ref().map_or_else(String::new, |x| x.get_keymap().layout_get_name(x.serialize_layout(xkb::STATE_LAYOUT_EFFECTIVE)).to_string());
                let typed = std::mem::take(&mut st.typed);
                format!("keymaps {} locked {} typed {} name {name}", st.keymaps, st.locked, if typed.is_empty() { "-" } else { &typed })
            }
            ["groups"] => {
                cx.dispatch_for(Duration::from_millis(100));
                cx.state.xkb.as_ref().map_or_else(|| "groups".into(), |x| {
                    let names: Vec<_> = x.get_keymap().layouts().map(str::to_owned).collect();
                    format!("groups {} on {}", names.join("|"), x.serialize_layout(xkb::STATE_LAYOUT_EFFECTIVE))
                })
            }
            ["mods"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("mods {}", cx.state.mods_held)
            }
            ["syms"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("syms {}", std::mem::take(&mut cx.state.syms).join(" "))
            }
            ["keylog"] => {
                cx.dispatch_for(Duration::from_millis(100));
                format!("keylog {}", std::mem::take(&mut cx.state.keylog).join(" "))
            }
            ["enter-keys"] => {
                cx.dispatch_for(Duration::from_millis(100));
                let held: Vec<String> = cx.state.enter_held.iter().map(u32::to_string).collect();
                format!("held {}", held.join(","))
            }
            ["pid"] => format!("pid {}", std::process::id()),
            // The probe log (T478): every pointer event from now, written to
            // FILE as it is read; `log-stop` reads what is still queued and
            // closes it. Both start with a roundtrip: the compositor writes a
            // client's events in order, so once the answer to our sync has
            // come, every event it sent before it (a move the check made
            // before asking for the log, the replay's last events) has been
            // read and dispatched. So a log starts after everything sent
            // before `log`, and holds everything sent before `log-stop`,
            // whatever the timing of the compositor's flushes.
            ["log", file, more @ ..] => match std::fs::File::create(file) {
                Ok(mut f) => {
                    cx.roundtrip();
                    let head = serde_json::json!({"k": "probe", "v": 1, "writer": "probe-client", "level": "protocol", "clock": "monotonic", "times": "ms", "wl_pointer": cx.state.pointer.as_ref().map(|p| p.version())});
                    let _ = writeln!(f, "{head}");
                    (cx.state.log, cx.state.is_log_full) = (Some(f), more == ["all"]);
                    cx.state.log_axis = LogAxis::default();
                    "ok".into()
                }
                Err(e) => format!("error {e}"),
            },
            ["log-stop"] => {
                cx.roundtrip();
                cx.state.log = None;
                "ok".into()
            }
            ["feed"] => match &feed {
                None => "feed none".into(),
                Some(f) => {
                    use std::io::Read as _;
                    let mut f: &std::fs::File = f;
                    let mut chunk = [0u8; 65536];
                    loop {
                        match f.read(&mut chunk) {
                            Ok(0) => {
                                feed_eof = true;
                                break;
                            }
                            Ok(n) => feed_buf.extend_from_slice(&chunk[..n]),
                            Err(_) => break,
                        }
                    }
                    while let Some(p) = feed_buf.iter().position(|b| *b == b'\n') {
                        let line: Vec<u8> = feed_buf.drain(..=p).collect();
                        feed_lines.push(String::from_utf8_lossy(&line[..line.len() - 1]).into_owned());
                    }
                    serde_json::json!({"lines": feed_lines, "partial": feed_buf.len(), "eof": feed_eof}).to_string()
                }
            },
            // The piece closes its end of the feed and lives on (T555).
            ["feed-close"] => match feed.take() {
                None => "feed none".into(),
                Some(f) => {
                    drop(f);
                    "closed".into()
                }
            },
            ["feed-write", hex @ ..] => match &feed {
                None => "feed none".into(),
                Some(f) => {
                    let mut f: &std::fs::File = f;
                    let hex = hex.first().copied().unwrap_or("780a").as_bytes();
                    let digit = |b: u8| (b as char).to_digit(16).unwrap() as u8;
                    let bytes: Vec<u8> = hex.chunks(2).map(|b| digit(b[0]) << 4 | digit(b[1])).collect();
                    match f.write_all(&bytes) {
                        Ok(_) => "wrote".into(),
                        Err(e) => format!("refused {}", e.kind()),
                    }
                }
            },
            ["title", rest @ ..] => match &win {
                Some(wn) => {
                    wn.toplevel.set_title(rest.join(" "));
                    cx.roundtrip();
                    "ok".into()
                }
                None => "no window".into(),
            },
            ["title-hex", hex] => match &win {
                Some(wn) => {
                    let bytes: Option<Vec<u8>> = (0..hex.len()).step_by(2).map(|k| hex.get(k..k + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect();
                    match bytes.and_then(|b| String::from_utf8(b).ok()) {
                        Some(t) => {
                            wn.toplevel.set_title(t);
                            cx.roundtrip();
                            "ok".into()
                        }
                        None => "bad hex".into(),
                    }
                }
                None => "no window".into(),
            },
            ["title-each", n, len] => match &win {
                Some(wn) => {
                    let (n, len): (usize, usize) = (n.parse().unwrap(), len.parse().unwrap());
                    for k in 0..n {
                        wn.toplevel.set_title(format!("{k:06}{}", "t".repeat(len.saturating_sub(6))));
                        cx.roundtrip();
                    }
                    "ok".into()
                }
                None => "no window".into(),
            },
            ["title-for", ms, len] => match &win {
                Some(wn) => {
                    let (ms, len): (u64, usize) = (ms.parse().unwrap(), len.parse().unwrap());
                    let until = std::time::Instant::now() + Duration::from_millis(ms);
                    let mut k = 0;
                    while std::time::Instant::now() < until {
                        wn.toplevel.set_title(format!("{k:06}{}", "\u{1d54f}".repeat(len.saturating_sub(6))));
                        cx.roundtrip();
                        k += 1;
                    }
                    format!("ok {k}")
                }
                None => "no window".into(),
            },
            ["title-flood", n, len] => match &win {
                Some(wn) => {
                    let (n, len): (usize, usize) = (n.parse().unwrap(), len.parse().unwrap());
                    for k in 0..n {
                        wn.toplevel.set_title(format!("{k:06}{}", "t".repeat(len.saturating_sub(6))));
                        if k % 64 == 63 {
                            cx.roundtrip();
                        }
                    }
                    cx.roundtrip();
                    "ok".into()
                }
                None => "no window".into(),
            },
            ["pings"] => format!("pings {} closes {}", cx.state.pings, cx.state.closes),
            ["words"] => format!("words {} before {}", cx.state.words, cx.state.worded),
            ["freeze"] => {
                frozen = true;
                "frozen".into()
            }
            ["thaw"] => {
                frozen = false;
                cx.dispatch_for(Duration::from_millis(50));
                "thawed".into()
            }
            // T253: what a shell piece is given.
            ["env", name] => format!("env {name} {}", std::env::var(name).unwrap_or_else(|_| "-".into())),
            ["stdin"] => format!("stdin {}", std::fs::read_link("/proc/self/fd/0").map_or("-".into(), |p| p.display().to_string())),
            ["spew", n] => {
                // One line of N bytes to standard error.
                let line = format!("{}\n", "Q".repeat(n.parse().unwrap()));
                match std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes()) {
                    Ok(()) => "spewed".into(),
                    Err(e) => format!("spewed ({e})"),
                }
            }
            ["exit", code, reason @ ..] => {
                eprintln!("{}", reason.join(" "));
                std::process::exit(code.parse().unwrap());
            }
            // All that the compositor had sent is taken and answered, and the answers are with
            // the compositor: what a check waits for where no one thing tells it (T2128). The
            // first round trip brings the events, the second is behind what they were answered with.
            ["sync"] => match cx.queue.roundtrip(&mut cx.state).and_then(|_| cx.queue.roundtrip(&mut cx.state)) {
                Ok(_) => "synced".into(),
                Err(e) => format!("dead {e}"),
            },
            ["quit"] => break,
            _ => format!("unknown command: {line}"),
        };
        if writeln!(output, "{answer}").and_then(|_| output.flush()).is_err() {
            break;
        }
    }
}

impl Ctx {
    /// The seat's data device, made once and kept.
    fn clipboard(&mut self) -> (WlDataDeviceManager, WlDataDevice) {
        if self.state.clipboard.is_none() {
            let mgr: WlDataDeviceManager = self.globals.bind(&self.qh, 1..=3, ()).expect("wl_data_device_manager");
            let dev = mgr.get_data_device(self.state.seat.as_ref().unwrap(), &self.qh, ());
            self.state.clipboard = Some((mgr, dev));
            self.roundtrip();
        }
        self.state.clipboard.clone().unwrap()
    }

    /// The types `types` asked for: `x/0---`, `x/1---`, each of that length.
    fn more_types(&mut self, source: &WlDataSource) {
        let (n, len) = std::mem::take(&mut self.state.more_types);
        for i in 0..n {
            source.offer(format!("{:-<len$}", format!("x/{i}")));
        }
    }

    fn roundtrip(&mut self) {
        self.queue.roundtrip(&mut self.state).expect("roundtrip");
    }

    /// The last press's serial, with all heard that was sent before now: a check's command can
    /// be read before the press it follows, and the serial was then an older press's.
    fn last_press(&mut self) -> u32 {
        self.roundtrip();
        self.state.input_serial
    }

    /// Read and dispatch the Wayland connection until the commands' input
    /// has something to read (so a ping is answered between commands).
    /// A connection the compositor ended is left to the next command to say (a command that
    /// expects the end says it as such; any other fails on it).
    fn wait_input(&mut self, input: i32) {
        loop {
            if self.queue.dispatch_pending(&mut self.state).is_err() {
                return;
            }
            self.conn.flush().ok();
            let Some(guard) = self.conn.prepare_read() else { continue };
            let mut pfds = [
                libc::pollfd { fd: input, events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 },
            ];
            // SAFETY: two pollfds on the stack.
            let n = unsafe { libc::poll(pfds.as_mut_ptr(), 2, -1) };
            if n > 0 && pfds[1].revents != 0 {
                // (Nothing for an object of ours, an id that is free again: the
                // library says that it would block. Taken as the end, the
                // probe answered no ping until its next command.)
                match guard.read() {
                    Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(_) => return,
                    Ok(_) => {}
                }
            } else {
                drop(guard);
            }
            if pfds[0].revents != 0 {
                let _ = self.queue.dispatch_pending(&mut self.state);
                self.conn.flush().ok();
                return;
            }
        }
    }

    /// Dispatch whatever arrives for a while.
    fn dispatch_for(&mut self, d: Duration) {
        self.dispatch_until(Instant::now() + d, |_| false);
    }

    fn dispatch_until(&mut self, end: Instant, enough: impl Fn(&State) -> bool) {
        loop {
            self.queue.dispatch_pending(&mut self.state).expect("dispatch");
            self.conn.flush().ok();
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() || enough(&self.state) {
                return;
            }
            let Some(guard) = self.conn.prepare_read() else { continue };
            let mut pfd = libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one pollfd on the stack.
            let n = unsafe { libc::poll(&mut pfd, 1, left.as_millis() as i32) };
            if n > 0 {
                guard.read().ok();
            }
        }
    }

    /// What the compositor has told by now, a new scale or size, is in: a
    /// moment for what is on its way, then its answer to a request of ours,
    /// which comes after all it sent before, however late that is.
    fn told(&mut self) {
        self.dispatch_for(Duration::from_millis(50));
        self.roundtrip();
    }

    /// An ARGB8888 buffer of these pixels (premultiplied, as wl_shm holds
    /// them).
    fn buffer_of(&self, w: i32, h: i32, px: &[u8]) -> WlBuffer {
        self.buffer_as(w, h, px, wl_shm::Format::Argb8888)
    }

    /// A buffer of these pixels in a format of four bytes a pixel.
    fn buffer_as(&self, w: i32, h: i32, px: &[u8], format: wl_shm::Format) -> WlBuffer {
        // SAFETY: memfd_create with a static name.
        let fd = unsafe { libc::memfd_create(c"rouge-probe".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0, "memfd_create");
        // SAFETY: a fresh fd we own.
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        std::io::Write::write_all(&mut &file, px).expect("fill");
        let pool = self.shm.create_pool(file.as_fd(), px.len() as i32, &self.qh, ());
        pool.create_buffer(0, w, h, w * 4, format, &self.qh, ())
    }

    /// As `buffer_of`, its pool's file then cut to nothing: the pool is
    /// mapped at its first size, so a read of it faults (SIGBUS).
    fn buffer_cut(&self, w: i32, h: i32, px: &[u8]) -> WlBuffer {
        // SAFETY: memfd_create with a static name.
        let fd = unsafe { libc::memfd_create(c"rouge-probe".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0, "memfd_create");
        // SAFETY: a fresh fd we own.
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        std::io::Write::write_all(&mut &file, px).expect("fill");
        let pool = self.shm.create_pool(file.as_fd(), px.len() as i32, &self.qh, ());
        let buf = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, &self.qh, ());
        self.conn.flush().expect("flush");
        file.set_len(0).expect("cut");
        buf
    }

    /// A layer surface's picture: of one color, with an alpha channel (all opaque) for `argb`.
    fn layer_buffer(&self, w: i32, h: i32, rgb: u32, opts: &[&str]) -> WlBuffer {
        if opts.contains(&"argb") {
            self.buffer_of(w, h, &(rgb | 0xff00_0000).to_le_bytes().repeat((w * h) as usize))
        } else {
            self.buffer(w, h, rgb)
        }
    }

    /// Whether it says that nothing is seen through it (`opaque`), with its next commit.
    fn layer_opaque(&self, s: &WlSurface, opts: &[&str]) {
        let all = opts.contains(&"opaque").then(|| self.compositor.create_region(&self.qh, ()));
        if let Some(all) = &all {
            all.add(0, 0, i32::MAX, i32::MAX);
        }
        s.set_opaque_region(all.as_ref());
        if let Some(all) = all {
            all.destroy();
        }
    }

    fn buffer(&self, w: i32, h: i32, rgb: u32) -> WlBuffer {
        let stride = w * 4;
        let len = (stride * h) as usize;
        // SAFETY: memfd_create with a static name.
        let fd = unsafe { libc::memfd_create(c"rouge-probe".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0, "memfd_create");
        // SAFETY: a fresh fd we own.
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        // RRGGBB: opaque (XRGB); AARRGGBB with AA set: translucent ARGB,
        // premultiplied.
        let a = rgb >> 24;
        let px = if a <= 2 {
            rgb | 0xff00_0000
        } else {
            let pm = |shift: u32| (((rgb >> shift) & 0xff) * a / 255) << shift;
            (a << 24) | pm(16) | pm(8) | pm(0)
        };
        // 03RRGGBB: nothing painted at all (a material's fill left to the compositor).
        let px = if a == 3 { 0 } else { px };
        let mut data = Vec::with_capacity(len);
        if a == 2 {
            for y in 0..h {
                for x in 0..w {
                    data.extend_from_slice(&blocks(x, y).to_le_bytes());
                }
            }
        } else if a == 4 {
            // 04RRGGBB: d6RRGGBB painted at a strength from none, at the first corner, to whole.
            for y in 0..h {
                for x in 0..w {
                    let at = 0xd6 * (x + y) as u32 / (w + h - 2).max(1) as u32;
                    let pm = |shift: u32| (((rgb >> shift) & 0xff) * at / 255) << shift;
                    data.extend_from_slice(&((at << 24) | pm(16) | pm(8) | pm(0)).to_le_bytes());
                }
            }
        } else if a == 1 {
            // 01RRGGBB: a busy opaque picture around that color (what a
            // blur behind is judged over): bands of hue, checks, thin lines.
            for y in 0..h {
                for x in 0..w {
                    data.extend_from_slice(&busy(x, y, rgb).to_le_bytes());
                }
            }
        } else {
            for _ in 0..(w * h) {
                data.extend_from_slice(&px.to_le_bytes());
            }
        }
        std::io::Write::write_all(&mut &file, &data).expect("fill");
        let pool = self.shm.create_pool(file.as_fd(), len as i32, &self.qh, ());
        *LAST_POOL.lock().unwrap() = file.try_clone().ok();
        let format = if a <= 2 { wl_shm::Format::Xrgb8888 } else { wl_shm::Format::Argb8888 };
        pool.create_buffer(0, w, h, stride, format, &self.qh, ())
    }

    /// The window's buffer attached, as it draws (`Draw`), at its size and
    /// the scale told now; not committed.
    fn draw(&mut self, wn: &mut Win) {
        let (w, h) = (wn.w, wn.h);
        let (buf, bw, bh) = match wn.draw {
            Draw::One => {
                wn.surface.set_buffer_scale(1);
                (self.buffer(w, h, wn.rgb), w, h)
            }
            Draw::OnePattern => {
                wn.surface.set_buffer_scale(1);
                (self.pattern(w, h, wn.rgb), w, h)
            }
            Draw::Whole => {
                let s = self.state.told_buffer.max(1);
                wn.surface.set_buffer_scale(s);
                (self.pattern(w * s, h * s, wn.rgb), w * s, h * s)
            }
            Draw::Fractional => {
                let f = if self.state.told_fractional == 0 { 120 } else { self.state.told_fractional } as f64 / 120.0;
                let (bw, bh) = ((w as f64 * f).round() as i32, (h as f64 * f).round() as i32);
                if let Some((_, vp)) = &wn.fractional {
                    vp.set_destination(w, h);
                }
                (self.pattern(bw, bh, wn.rgb), bw, bh)
            }
        };
        wn.surface.attach(Some(&buf), 0, 0);
        wn.surface.damage_buffer(0, 0, bw, bh);
    }

    /// A buffer whose pixel at (x, y) is (x & 255, y & 255, the color's
    /// red as blue).
    fn pattern(&self, w: i32, h: i32, rgb: u32) -> WlBuffer {
        let stride = w * 4;
        let len = (stride * h) as usize;
        // SAFETY: memfd_create with a static name.
        let fd = unsafe { libc::memfd_create(c"rouge-probe".as_ptr(), libc::MFD_CLOEXEC) };
        assert!(fd >= 0, "memfd_create");
        // SAFETY: a fresh fd we own.
        let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        let mut data = Vec::with_capacity(len);
        for y in 0..h {
            for x in 0..w {
                let px = 0xff00_0000 | ((x as u32 & 0xff) << 16) | ((y as u32 & 0xff) << 8) | (rgb >> 16 & 0xff);
                data.extend_from_slice(&px.to_le_bytes());
            }
        }
        std::io::Write::write_all(&mut &file, &data).expect("fill");
        let pool = self.shm.create_pool(file.as_fd(), len as i32, &self.qh, ());
        pool.create_buffer(0, w, h, stride, wl_shm::Format::Xrgb8888, &self.qh, ())
    }

    /// The window about to appear is one the person asked for, if the check
    /// says so (PROBE_CONTROL): it has the token of a press.
    fn asked_for(&mut self, surface: &WlSurface) {
        if let Some(token) = self.state.show_token.take() {
            let act: XdgActivationV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("xdg_activation_v1");
            act.activate(token, surface);
            act.destroy();
            return;
        }
        let Some(path) = std::env::var_os("PROBE_CONTROL").filter(|_| !UNASKED.load(std::sync::atomic::Ordering::Relaxed)) else { return };
        let token = || {
            let mut s = std::os::unix::net::UnixStream::connect(path).ok()?;
            s.write_all(b"{\"cmd\":\"test_token\"}\n").ok()?;
            let mut line = String::new();
            std::io::BufRead::read_line(&mut std::io::BufReader::new(s), &mut line).ok()?;
            let answer: serde_json::Value = serde_json::from_str(&line).ok()?;
            Some(answer["token"].as_str()?.to_string())
        };
        // No answer: the compositor is gone, or takes no more connections.
        let Some(token) = token() else { return };
        let act: XdgActivationV1 = self.globals.bind(&self.qh, 1..=1, ()).expect("xdg_activation_v1");
        act.activate(token, surface);
        act.destroy();
    }

    /// The initial commit, its configure, then a buffer of the configured
    /// size (or the window's own).
    fn map(&mut self, wn: &mut Win, feedback: bool) {
        self.state.configured = false;
        self.state.configured_at = None;
        wn.surface.commit();
        let asked = Instant::now();
        while !self.state.configured {
            self.dispatch_for(Duration::from_millis(50));
        }
        self.state.first_configure = self.state.configured_at.map_or(Duration::ZERO, |at| at.saturating_duration_since(asked));
        let (cw, ch) = self.state.size;
        if cw > 0 && ch > 0 {
            (wn.w, wn.h) = (cw, ch);
        } else if self.state.use_bounds
            && let Some((bw, bh)) = self.state.bounds.filter(|(w, h)| *w > 0 && *h > 0)
        {
            // As a toolkit does: its own size, within the bounds.
            let min = self.state.min;
            (wn.w, wn.h) = (wn.w.min(bw).max(min.0), wn.h.min(bh).max(min.1));
        }
        self.draw(wn);
        self.asked_for(&wn.surface);
        if feedback {
            let p: WpPresentation = self.globals.bind(&self.qh, 1..=1, ()).expect("wp_presentation");
            p.feedback(&wn.surface, &self.qh, ());
        }
        wn.surface.commit();
        self.roundtrip();
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(State: WlCompositor);
delegate_noop!(State: RougeCaptureManagerV1);
delegate_noop!(State: RougeCaptureV1);
delegate_noop!(State: XdgActivationV1);
delegate_noop!(State: XdgWmDialogV1);
delegate_noop!(State: XdgSessionManagerV1);
delegate_noop!(State: RougeRestoreManagerV1);
delegate_noop!(State: XdgDialogV1);
delegate_noop!(State: ZxdgExporterV2);
delegate_noop!(State: ZxdgImporterV2);

impl Dispatch<ZxdgExportedV2, ()> for State {
    fn event(st: &mut Self, _: &ZxdgExportedV2, ev: zxdg_exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_exported_v2::Event::Handle { handle } = ev {
            st.handles.push(handle);
        }
    }
}

impl Dispatch<ZxdgImportedV2, ()> for State {
    fn event(st: &mut Self, o: &ZxdgImportedV2, ev: zxdg_imported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_imported_v2::Event::Destroyed = ev {
            st.ended.insert(o.id());
        }
    }
}

impl Dispatch<XdgActivationTokenV1, ()> for State {
    fn event(st: &mut Self, _: &XdgActivationTokenV1, ev: xdg_activation_token_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_activation_token_v1::Event::Done { token } = ev {
            st.tokens.push(token);
        }
    }
}
delegate_noop!(State: ZwpPointerGesturesV1);

impl Dispatch<ZwpPointerGestureHoldV1, ()> for State {
    fn event(st: &mut Self, _: &ZwpPointerGestureHoldV1, ev: zwp_pointer_gesture_hold_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            zwp_pointer_gesture_hold_v1::Event::Begin { time, fingers, .. } => {
                st.log("hold", time, serde_json::json!({"phase": "begin", "fingers": fingers}));
                st.holds.0 += 1;
                st.holds.3 = fingers;
                st.hold_wrong += u32::from(st.hold_open);
                st.hold_open = true;
            }
            zwp_pointer_gesture_hold_v1::Event::End { time, cancelled, .. } => {
                st.log("hold", time, serde_json::json!({"phase": "end", "cancelled": cancelled != 0}));
                st.holds.1 += 1;
                st.holds.2 += u32::from(cancelled != 0);
                st.hold_wrong += u32::from(!st.hold_open);
                st.hold_open = false;
            }
            _ => {}
        }
    }
}

/// What `pinched` answers.
#[derive(Default)]
struct Pinches {
    begins: u32,
    changes: u32,
    ends: u32,
    cancelled: u32,
    fingers: u32,
    scale: f64,
    turn: f64,
    travel: [f64; 2],
    open: bool,
    wrong: u32,
}

impl Dispatch<ZwpPointerGesturePinchV1, ()> for State {
    fn event(st: &mut Self, _: &ZwpPointerGesturePinchV1, ev: zwp_pointer_gesture_pinch_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            zwp_pointer_gesture_pinch_v1::Event::Begin { time, fingers, .. } => {
                st.log("pinch", time, serde_json::json!({"phase": "begin", "fingers": fingers}));
                let p = &mut st.pinches;
                p.begins += 1;
                p.fingers = fingers;
                p.wrong += u32::from(p.open);
                p.open = true;
                (p.scale, p.turn, p.travel) = (1.0, 0.0, [0.0; 2]);
            }
            zwp_pointer_gesture_pinch_v1::Event::Update { time, dx, dy, scale, rotation } => {
                st.log("pinch", time, serde_json::json!({"phase": "change", "scale": scale, "angle": rotation, "dx": dx, "dy": dy}));
                let p = &mut st.pinches;
                p.changes += 1;
                p.wrong += u32::from(!p.open);
                p.scale = scale;
                p.turn += rotation;
                p.travel = [p.travel[0] + dx, p.travel[1] + dy];
            }
            zwp_pointer_gesture_pinch_v1::Event::End { time, cancelled, .. } => {
                st.log("pinch", time, serde_json::json!({"phase": "end", "cancelled": cancelled != 0}));
                let p = &mut st.pinches;
                p.ends += 1;
                p.cancelled += u32::from(cancelled != 0);
                p.wrong += u32::from(!p.open);
                p.open = false;
            }
            _ => {}
        }
    }
}
delegate_noop!(State: WpCursorShapeManagerV1);
delegate_noop!(State: WpCursorShapeDeviceV1);
delegate_noop!(State: wayland_client::protocol::wl_subcompositor::WlSubcompositor);
delegate_noop!(State: wayland_client::protocol::wl_subsurface::WlSubsurface);
delegate_noop!(State: WpFractionalScaleManagerV1);
delegate_noop!(State: WpViewporter);
delegate_noop!(State: WpViewport);

impl Dispatch<WlSurface, ()> for State {
    fn event(st: &mut Self, s: &WlSurface, ev: wayland_client::protocol::wl_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wayland_client::protocol::wl_surface::Event::PreferredBufferScale { factor } = ev {
            st.told_buffer = factor;
            st.told_each.insert(s.id(), factor);
            st.events.push("scale");
        }
        match ev {
            wayland_client::protocol::wl_surface::Event::Enter { .. } => st.on_output.0 += 1,
            wayland_client::protocol::wl_surface::Event::Leave { .. } => st.on_output.1 += 1,
            _ => {}
        }
    }
}

impl Dispatch<WpFractionalScaleV1, ()> for State {
    fn event(st: &mut Self, f: &WpFractionalScaleV1, ev: wp_fractional_scale_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = ev {
            st.told_fractional_each.insert(f.id(), scale);
            if st.popup_fractional.as_ref() == Some(&f.id()) {
                return;
            }
            st.told_fractional = scale;
            st.events.push("scale");
        }
    }
}
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlOutput);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: RougeWindowPicturesManagerV1);
delegate_noop!(State: RougeWindowPicturesV1);
impl Dispatch<WlBuffer, ()> for State {
    fn event(st: &mut Self, _: &WlBuffer, ev: wayland_client::protocol::wl_buffer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wayland_client::protocol::wl_buffer::Event::Release = ev {
            st.released += 1;
        }
    }
}
delegate_noop!(State: XdgPositioner);
delegate_noop!(State: wayland_client::protocol::wl_data_device_manager::WlDataDeviceManager);

impl Dispatch<wayland_client::protocol::wl_data_offer::WlDataOffer, ()> for State {
    fn event(st: &mut Self, _: &wayland_client::protocol::wl_data_offer::WlDataOffer, ev: wayland_client::protocol::wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wayland_client::protocol::wl_data_offer::Event::Offer { mime_type } => st.told_types.push(mime_type),
            wayland_client::protocol::wl_data_offer::Event::SourceActions { source_actions } => st.source_actions = source_actions.into(),
            _ => {}
        }
    }
}

impl Dispatch<wayland_client::protocol::wl_data_device::WlDataDevice, ()> for State {
    fn event(st: &mut Self, _: &wayland_client::protocol::wl_data_device::WlDataDevice, ev: wayland_client::protocol::wl_data_device::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            // A new list begins.
            wayland_client::protocol::wl_data_device::Event::DataOffer { .. } => st.told_types.clear(),
            wayland_client::protocol::wl_data_device::Event::Selection { id } => {
                st.log_more("copy", serde_json::json!({"is_some": id.is_some()}));
                st.offers = (st.offers.0 + 1, st.input_serial);
                st.older = std::mem::replace(&mut st.selection, id);
            }
            wayland_client::protocol::wl_data_device::Event::Enter { serial, x, y, id, .. } => {
                st.left_offer = std::mem::replace(&mut st.drag_offer, id.clone());
                st.dragged.0 += 1;
                st.drag_at = (x, y);
                if let Some(offer) = id.filter(|_| st.accepts) {
                    offer.accept(serial, Some("text/plain".into()));
                    let copy = wayland_client::protocol::wl_data_device_manager::DndAction::Copy;
                    if wayland_client::Proxy::version(&offer) >= 3 {
                        offer.set_actions(copy, copy);
                    }
                }
            }
            wayland_client::protocol::wl_data_device::Event::Motion { x, y, .. } => st.drag_at = (x, y),
            wayland_client::protocol::wl_data_device::Event::Leave => st.drag_left += 1,
            wayland_client::protocol::wl_data_device::Event::Drop => {
                st.dragged.1 += 1;
                st.drop_at = st.drag_at;
            }
            _ => {}
        }
    }

    wayland_client::event_created_child!(State, wayland_client::protocol::wl_data_device::WlDataDevice, [
        wayland_client::protocol::wl_data_device::EVT_DATA_OFFER_OPCODE => (wayland_client::protocol::wl_data_offer::WlDataOffer, ()),
    ]);
}

impl Dispatch<wayland_client::protocol::wl_data_source::WlDataSource, ()> for State {
    fn event(st: &mut Self, source: &wayland_client::protocol::wl_data_source::WlDataSource, ev: wayland_client::protocol::wl_data_source::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wayland_client::protocol::wl_data_source::Event::Cancelled => st.drag_cancelled += 1,
            wayland_client::protocol::wl_data_source::Event::DndFinished => st.finished += 1,
            wayland_client::protocol::wl_data_source::Event::DndDropPerformed => st.drag_performed += 1,
            wayland_client::protocol::wl_data_source::Event::Send { fd, .. } => {
                st.sends += 1;
                // (No byte of the picture is text's.)
                let picture: Vec<u8> = (0..st.picture).map(|i| 0x80 | (i % 127) as u8).collect();
                let text = st.copied_own.get(&wayland_client::Proxy::id(source)).unwrap_or(&st.copied);
                let what = if picture.is_empty() { text.as_bytes() } else { &picture };
                // (One that went away before it had read all: nothing to us.)
                if let Err(e) = std::io::Write::write_all(&mut std::fs::File::from(fd), what) {
                    assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "what is copied");
                }
            }
            _ => {}
        }
    }
}
delegate_noop!(State: ignore WpPresentation);
delegate_noop!(State: ZxdgDecorationManagerV1);
delegate_noop!(State: ZwlrLayerShellV1);
delegate_noop!(State: ExtIdleNotifierV1);
delegate_noop!(State: ZwpIdleInhibitManagerV1);
delegate_noop!(State: ZwpIdleInhibitorV1);

impl Dispatch<ExtIdleNotificationV1, ()> for State {
    fn event(st: &mut Self, n: &ExtIdleNotificationV1, ev: ext_idle_notification_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let word = match ev {
            ext_idle_notification_v1::Event::Idled => "idled",
            ext_idle_notification_v1::Event::Resumed => "resumed",
            _ => return,
        };
        if let Some((asked, told)) = st.idle.get_mut(&n.id()) {
            told.push(format!("{word} {}", asked.elapsed().as_millis()));
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(st: &mut Self, ls: &ZwlrLayerSurfaceV1, ev: zwlr_layer_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            zwlr_layer_surface_v1::Event::Configure { serial, width, height } => {
                ls.ack_configure(serial);
                st.layer_size = Some((width, height));
                st.layers_told += 1;
            }
            zwlr_layer_surface_v1::Event::Closed => st.layers_closed += 1,
            _ => {}
        }
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(st: &mut Self, seat: &WlSeat, ev: wl_seat::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(c) } = ev
            && c.contains(wl_seat::Capability::Pointer)
            && st.pointer.is_none()
        {
            st.pointer = Some(seat.get_pointer(qh, ()));
        }
        if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(c) } = ev
            && c.contains(wl_seat::Capability::Keyboard)
            && st.keyboard.is_none()
        {
            st.keyboard = Some(seat.get_keyboard(qh, ()));
        }
    }
}

impl Dispatch<WlKeyboard, ()> for State {
    fn event(st: &mut Self, _: &WlKeyboard, ev: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wl_keyboard::Event::Keymap { fd, size, .. } => {
                // A text with a zero at its end.
                let mut text = vec![0; size as usize - 1];
                std::fs::File::from(fd).read_exact_at(&mut text, 0).expect("the keymap");
                let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
                let text = String::from_utf8(text).expect("a keymap in text");
                let keymap = xkb::Keymap::new_from_string(&context, text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS).expect("a keymap that compiles");
                st.xkb = Some(xkb::State::new(&keymap));
                st.keymaps += 1;
                st.locked = 0;
            }
            wl_keyboard::Event::Key { serial, state, key, .. } => {
                let is_press = state == WEnum::Value(wl_keyboard::KeyState::Pressed);
                let sign = if is_press { '+' } else { '-' };
                st.log_more("key", serde_json::json!({"key": format!("{sign}{key}")}));
                st.keylog.push(format!("{key}{sign}{}", st.mods_held));
                st.heard.push(text::Heard::Other(format!("{sign}{key}")));
                if is_press {
                    if let Some(x) = &st.xkb {
                        let sym = xkb::keysym_get_name(x.key_get_one_sym((key + 8).into()));
                        st.syms.push(format!("{sym}@{}", x.serialize_layout(xkb::STATE_LAYOUT_EFFECTIVE)));
                    }
                    if let Some(x) = &st.xkb {
                        st.typed.extend(x.key_get_utf8((key + 8).into()).chars().filter(|c| !c.is_control() && *c != ' '));
                    }
                    st.keys += 1;
                    let on = st.kb_on.clone();
                    st.keys_on.push(on);
                    st.input_serial = serial;
                } else {
                    st.key_releases += 1;
                    st.release_serial = serial;
                }
            }
            wl_keyboard::Event::Enter { surface, keys, .. } => {
                st.kb_enters += 1;
                // An array of u32 evdev codes, in the host's byte order.
                st.enter_held = keys.as_chunks::<4>().0.iter().map(|c| u32::from_ne_bytes(*c)).collect();
                st.note("kenter");
                st.log_more("here", serde_json::json!({}));
                st.heard.push(text::Heard::Other("here".into()));
                st.kb_on = Some(wayland_client::Proxy::id(&surface));
                st.kb_events.push((true, st.kb_on.clone()));
            }
            wl_keyboard::Event::Leave { surface, .. } => {
                st.kb_events.push((false, Some(wayland_client::Proxy::id(&surface))));
                st.kb_on = None;
                st.note("kleave");
                st.log_more("gone", serde_json::json!({}));
                st.heard.push(text::Heard::Other("gone".into()));
            }
            wl_keyboard::Event::Modifiers { mods_depressed, mods_latched, mods_locked, group, .. } => {
                st.mods_held = mods_depressed;
                st.locked = mods_locked;
                if let Some(x) = &mut st.xkb {
                    x.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(st: &mut Self, _: &WlPointer, ev: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            wl_pointer::Event::Enter { serial, surface_x, surface_y, surface } => {
                st.pointer_on = Some(surface.id());
                st.enters += 1;
                st.enter_serial = serial;
                st.pointer_at = (surface_x, surface_y);
                if let (Some(c), Some(p)) = (&st.cursor, &st.pointer) {
                    p.set_cursor(serial, Some(c), 0, 0);
                }
                if let Some((d, shape)) = &st.cursor_shape {
                    d.set_shape(serial, *shape);
                }
            }
            wl_pointer::Event::Button { serial, time, button, state } => {
                let pressed = state == WEnum::Value(wl_pointer::ButtonState::Pressed);
                st.heard.push(text::Heard::Other(if pressed { "press" } else { "release" }.into()));
                st.log("button", time, serde_json::json!({"button": button, "state": if pressed { "press" } else { "release" }}));
                st.buttons += 1;
                if pressed {
                    (st.presses, st.press_at) = (st.presses + 1, st.pointer_at);
                }
                if state == WEnum::Value(wl_pointer::ButtonState::Pressed) {
                    st.input_serial = serial;
                    st.note("press");
                } else {
                    st.note("release");
                    st.release_serial = serial;
                }
            }
            wl_pointer::Event::Leave { .. } => {
                st.log_more("leave", serde_json::json!({}));
                st.pointer_on = None;
                st.leaves += 1;
            }
            wl_pointer::Event::Motion { time, surface_x, surface_y } => {
                st.pointer_at = (surface_x, surface_y);
                st.moves += 1;
                st.log("move", time, serde_json::json!({"x": surface_x, "y": surface_y}));
            }
            wl_pointer::Event::Axis { time, axis: WEnum::Value(a), value } => {
                let i = usize::from(a == wl_pointer::Axis::VerticalScroll);
                st.axis[i] += value;
                st.axis_units[i] += (120.0 * (value / 10.0)) as i32;
                st.log_axis.time = Some(time);
                st.log_axis.value[i] = Some(st.log_axis.value[i].unwrap_or(0.0) + value);
            }
            wl_pointer::Event::AxisStop { time, axis } => {
                st.axis_stops += 1;
                st.log_axis.time = Some(time);
                if let WEnum::Value(a) = axis {
                    st.log_axis.stop[usize::from(a == wl_pointer::Axis::VerticalScroll)] = true;
                }
            }
            wl_pointer::Event::AxisDiscrete { axis: WEnum::Value(a), discrete } => {
                let i = usize::from(a == wl_pointer::Axis::VerticalScroll);
                st.axis_discrete[i] += discrete;
                st.log_axis.discrete[i] = Some(st.log_axis.discrete[i].unwrap_or(0) + discrete);
            }
            wl_pointer::Event::AxisValue120 { axis: WEnum::Value(a), value120 } => {
                st.axis_v120[usize::from(a == wl_pointer::Axis::VerticalScroll)] += value120;
            }
            wl_pointer::Event::AxisSource { axis_source: WEnum::Value(src) } => {
                let name = format!("{src:?}").to_lowercase();
                st.log_axis.source = Some(match name.as_str() {
                    "wheeltilt" => "wheel_tilt".into(),
                    _ => name.clone(),
                });
                if st.axis_sources.last() != Some(&name) {
                    st.axis_sources.push(name);
                }
            }
            wl_pointer::Event::Frame => st.log_frame(),
            _ => {}
        }
    }
}

impl Dispatch<WlCallback, ()> for State {
    fn event(st: &mut Self, _: &WlCallback, ev: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_callback::Event::Done { .. } = ev {
            st.done += 1;
            st.done_at = Some(Instant::now());
        }
    }
}

impl Dispatch<WpPresentationFeedback, ()> for State {
    fn event(st: &mut Self, _: &WpPresentationFeedback, ev: wp_presentation_feedback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.feedback_at = Some(Instant::now());
        match ev {
            wp_presentation_feedback::Event::Presented { tv_sec_hi, tv_sec_lo, tv_nsec, .. } => {
                st.presented += 1;
                st.shown.push(((u64::from(tv_sec_hi) << 32) + u64::from(tv_sec_lo)) as f64 * 1000.0 + f64::from(tv_nsec) / 1e6);
            }
            wp_presentation_feedback::Event::Discarded => st.discarded += 1,
            _ => {}
        }
    }
}

impl Dispatch<WpPresentationFeedback, usize> for State {
    fn event(st: &mut Self, _: &WpPresentationFeedback, ev: wp_presentation_feedback::Event, frame: &usize, _: &Connection, _: &QueueHandle<Self>) {
        if let wp_presentation_feedback::Event::Presented { tv_sec_hi, tv_sec_lo, tv_nsec, .. } = ev
            && let Some(at) = st.shown_of.get_mut(*frame)
        {
            *at = Some(((u64::from(tv_sec_hi) << 32) + u64::from(tv_sec_lo)) as f64 * 1000.0 + f64::from(tv_nsec) / 1e6);
        }
    }
}

impl Dispatch<XdgWmBase, ()> for State {
    fn event(st: &mut Self, wm: &XdgWmBase, ev: xdg_wm_base::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_wm_base::Event::Ping { serial } = ev {
            st.pings += 1;
            if !st.nopong {
                std::thread::sleep(st.pong_delay);
                wm.pong(serial);
            }
        }
    }
}

impl Dispatch<XdgSurface, ()> for State {
    fn event(st: &mut Self, s: &XdgSurface, ev: xdg_surface::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_surface::Event::Configure { serial } = ev {
            if !st.noack {
                s.ack_configure(serial);
            }
            st.last_configure = Some((s.clone(), serial));
            // Which surface: the popup's configure is told by its own event
            // first (xdg_popup.configure), so count only when it was not.
            if st.popup_configured_pending() {
                st.popup_configured = true;
                st.popup_configures += 1;
            } else {
                st.configured = true;
                st.configured_at.get_or_insert_with(Instant::now);
                st.configures += 1;
                st.events.push("configure");
            }
        }
    }
}

impl State {
    fn popup_configured_pending(&mut self) -> bool {
        std::mem::take(&mut self.popup_pending)
    }
}

impl Dispatch<XdgSessionV1, ()> for State {
    fn event(st: &mut Self, _: &XdgSessionV1, ev: xdg_session_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.sessions_told.push(match ev {
            xdg_session_v1::Event::Created { session_id } => format!("created {session_id}"),
            xdg_session_v1::Event::Restored => "restored".into(),
            xdg_session_v1::Event::Replaced => "replaced".into(),
        });
    }
}

impl Dispatch<RougeRestoreWaitingV1, ()> for State {
    fn event(st: &mut Self, _: &RougeRestoreWaitingV1, ev: rouge_restore_waiting_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.sessions_told.push(match ev {
            rouge_restore_waiting_v1::Event::Window { name } => name,
            rouge_restore_waiting_v1::Event::Done => "done".into(),
        });
    }
}

impl Dispatch<RougeRestoreHeldV1, ()> for State {
    fn event(st: &mut Self, _: &RougeRestoreHeldV1, ev: rouge_restore_held_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.sessions_told.push(match ev {
            rouge_restore_held_v1::Event::Window { name } => name,
            rouge_restore_held_v1::Event::Done => "done".into(),
            rouge_restore_held_v1::Event::Unknown => "unknown".into(),
        });
    }
}

impl Dispatch<XdgToplevelSessionV1, ()> for State {
    fn event(st: &mut Self, _: &XdgToplevelSessionV1, _: xdg_toplevel_session_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.sessions_told.push(if st.configured { "restored-late" } else { "window-restored" }.into());
    }
}

impl Dispatch<XdgToplevel, ()> for State {
    fn event(st: &mut Self, _: &XdgToplevel, ev: xdg_toplevel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            xdg_toplevel::Event::Configure { width, height, states } => {
                st.size = (width, height);
                let has = |v: u32| states.as_chunks::<4>().0.iter().any(|c| u32::from_ne_bytes(*c) == v);
                // xdg_toplevel.state: maximized 1, fullscreen 2, activated 4, suspended 9.
                st.last_states = (has(1), has(2));
                st.is_resizing = has(3);
                st.is_suspended = has(9);
                if has(4) != st.activated {
                    st.activated = has(4);
                    st.note(if has(4) { "active" } else { "inactive" });
                }
            }
            xdg_toplevel::Event::Close => {
                st.closes += 1;
                st.worded += u32::from(std::mem::take(&mut st.is_worded));
            }
            xdg_toplevel::Event::ConfigureBounds { width, height } => st.bounds = Some((width, height)),
            // xdg_toplevel.wm_capabilities: minimize 4.
            xdg_toplevel::Event::WmCapabilities { capabilities } => st.can_minimize = capabilities.as_chunks::<4>().0.iter().any(|c| u32::from_ne_bytes(*c) == 4),
            _ => {}
        }
    }
}

impl Dispatch<XdgPopup, ()> for State {
    fn event(st: &mut Self, _: &XdgPopup, ev: xdg_popup::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            xdg_popup::Event::Configure { x, y, .. } => {
                st.popup_pending = true;
                st.popup_xy = (x, y);
            }
            xdg_popup::Event::PopupDone => st.popup_done += 1,
            _ => {}
        }
    }
}

delegate_noop!(State: RougeWindowShapeManagerV1);
delegate_noop!(State: RougeMaterialV1);
delegate_noop!(State: RougePopupExitManagerV1);
delegate_noop!(State: RougeAwakeManagerV1);
delegate_noop!(State: RougeAwakeAskV1);
delegate_noop!(State: RougeParentManagerV1);

impl Dispatch<RougeParentV1, ()> for State {
    fn event(st: &mut Self, _: &RougeParentV1, ev: rouge_parent_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.parent_answer = Some(match ev {
            rouge_parent_v1::Event::Parent { handle } => format!("parent {handle}"),
            rouge_parent_v1::Event::None => "none".into(),
        });
    }
}

delegate_noop!(State: RougePressManagerV1);

impl Dispatch<RougePressV1, ()> for State {
    fn event(st: &mut Self, _: &RougePressV1, ev: rouge_press_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        st.press_answer = Some(match ev {
            rouge_press_v1::Event::Pressed { token } => format!("pressed {token}"),
            rouge_press_v1::Event::NotPressed => "not".into(),
        });
    }
}
delegate_noop!(State: OrgKdeKwinAppmenuManager);
delegate_noop!(State: OrgKdeKwinAppmenu);
impl Dispatch<RougeMaterialManagerV1, ()> for State {
    fn event(st: &mut Self, _: &RougeMaterialManagerV1, ev: rouge_material_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let rouge_material_manager_v1::Event::State { drawn } = ev;
        st.material_drawn = Some(drawn);
    }
}
impl Dispatch<RougeWindowShapeV1, ()> for State {
    fn event(st: &mut Self, _: &RougeWindowShapeV1, ev: shape_proto::rouge_window_shape_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let shape_proto::rouge_window_shape_v1::Event::ClosesForQuit = ev;
        st.words += 1;
        st.is_worded = true;
    }
}
delegate_noop!(State: wayland_client::protocol::wl_region::WlRegion);
delegate_noop!(State: ignore wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration_manager::OrgKdeKwinServerDecorationManager);

impl Dispatch<wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration::OrgKdeKwinServerDecoration, ()> for State {
    fn event(
        st: &mut Self,
        _: &wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration::OrgKdeKwinServerDecoration,
        _: wayland_protocols_misc::server_decoration::client::org_kde_kwin_server_decoration::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        st.kde_modes += 1;
    }
}

impl Dispatch<ZxdgToplevelDecorationV1, ()> for State {
    fn event(st: &mut Self, _: &ZxdgToplevelDecorationV1, ev: zxdg_toplevel_decoration_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_toplevel_decoration_v1::Event::Configure { .. } = ev {
            st.decorations += 1;
        }
    }
}

/// One line from a descriptor, read a byte at a time so that nothing is
/// buffered beyond it (the next poll must see what is left).
fn read_line(fd: i32) -> Option<String> {
    let mut line = Vec::new();
    loop {
        let mut b = 0u8;
        // SAFETY: one byte into a stack variable.
        let n = unsafe { libc::read(fd, (&mut b as *mut u8).cast(), 1) };
        if n == 1 {
            if b == b'\n' {
                return Some(String::from_utf8_lossy(&line).into_owned());
            }
            line.push(b);
        } else if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
            continue;
        } else {
            return if line.is_empty() { None } else { Some(String::from_utf8_lossy(&line).into_owned()) };
        }
    }
}

/// The colors of `blocks`, as kit/apps/prototypes/materials/compositorMatch.canvas.tsx has them.
const BLOCKS: [u32; 6] = [0xd94a3a, 0xe8a33d, 0x4fa35a, 0x3a7bd5, 0x8a4fd0, 0x2b2f3a];

/// A flat block's pixel (`02000000`): 80 pixels a side, its color by the
/// block's column and row.
fn blocks(x: i32, y: i32) -> u32 {
    let (cx, cy) = ((x / 80) as usize, (y / 80) as usize);
    0xff00_0000 | BLOCKS[(cx + 2 * cy) % BLOCKS.len()]
}

/// A busy opaque pixel around `rgb` (`01RRGGBB`): hue bands across, checks
/// of 32 pixels, a thin white line every 64, so that a blur over it shows.
fn busy(x: i32, y: i32, rgb: u32) -> u32 {
    let band = ((x + y / 2) / 48).rem_euclid(6) as u32;
    let hue = [0xe6_3946, 0xf4_a261, 0xe9_c46a, 0x2a_9d8f, 0x26_4653, 0x8e_44ad][band as usize];
    let check = ((x / 32) + (y / 32)) % 2 == 0;
    let line = x % 64 == 0 || y % 64 == 0;
    let mix = |a: u32, b: u32, k: u32| -> u32 {
        let c = |s: u32| ((((a >> s) & 0xff) * (8 - k) + ((b >> s) & 0xff) * k) / 8) << s;
        c(16) | c(8) | c(0)
    };
    let base = mix(hue, rgb & 0xff_ffff, if check { 3 } else { 6 });
    0xff00_0000 | if line { 0xf0_f0f0 } else { base }
}
