# The first click on a window that is not active

Research for task T275. The owner asked: "whether windows that are unfocused accept the first click
right away, or is the first click only to focus, and doesn't actually perform an action. I have a
feeling macOS is a little all over the place for this." This document lays out what other systems
do, what ours does today, what each way of doing it would cost, and the choice. Section 8 holds the
recommendation and section 9 the question for the owner. Before choosing, the owner asked for
macOS to be tried in the macOS test VM; section 10 holds that trial (macOS 27.0.1, 2026-12-21), and
the sentences it confirms or contradicts are marked below.

**Status: decided, 2026-12-21 ([D213](../../../../decisions/D213-the-first-click-acts-as-macos-does-today.md)).**
The owner chose "as macOS does today": in our apps the first click acts, except placing the caret
in text, web content, terminals and destructive buttons, which only bring the window forward. The
side answers of section 7 come with it, as proposed. Section 11 is the build plan. Sections 1 to 9
are kept as they were written before the choice, with the trial's corrections.

Two words used throughout. **Click-through** (Apple's term; also "first mouse"): the click on an
inactive window brings it forward *and* acts on what is under the pointer. **Swallowing**: the click
only brings the window forward; the app never sees it, or sees it and ignores it.

Sources were read in December 2026. Each claim is marked:
**(P)** primary: the vendor's own documentation, guidelines or source code;
**(S)** secondary: a reputable blog, bug report or code review by others;
**(U)** not verified: from memory, or a source we could not open;
**(T)** tried on macOS 27.0.1 in the macOS test VM on 2026-12-21 (section 10). Until that trial,
nothing was tried on a Mac or on any other system for this document; nothing was tried on the other
systems since.

## 1. In short

- **Every major system except macOS passes the first click.** Windows, GNOME, KDE Plasma (by
  default), Xfce, sway and ChromeOS all bring the window forward and deliver the click to the app.
  Only KDE offers swallowing as a setting.
- **macOS has no single rule, by design.** Since OS X, each view decides
  (`acceptsFirstMouse`). The default is to swallow, AppKit's buttons and sliders opt in, and Apple's
  2002 guidelines say to decide control by control: act for harmless things (window buttons,
  toolbar buttons, pop-up menus), do nothing for harmful ones or ones that change what the window
  shows (Mail's Delete and Send, a Finder column's selection). Apple's own apps then disagreed with
  each other, and cross-platform toolkits pick their own defaults. The owner's feeling is right.
- **What macOS 27 does today (T)** is more regular than the old reports suggest, but it is not the
  guidelines' rule either. In Apple's native apps almost every first click acts: toolbars, tabs,
  sidebars, list rows and icons (a new selection), checkboxes, push buttons, a sheet's Cancel and
  Done. It does not act in three places: a click in text does not move the caret, web content and
  the terminal get nothing, and a destructive button (Delete in TextEdit's save sheet) only brings
  the window forward. Close and minimize act without bringing the window forward. With Command held
  nearly everything acts and the window stays behind. Section 10 has the table.
- **Classic Mac OS swallowed** the first click everywhere except the Finder.
- **Our compositor passes the first click today**, like Windows and GNOME. Our framework does not
  know which press brought its window forward, on Linux or on macOS.
- **Recommendation (before the trial): option C**: for our own apps, the window's buttons, title bar
  and toolbar act on the first click; a click in the content only brings the window forward, except
  that a drag can start from it. Apps of other toolkits keep getting every click, as on any Linux
  desktop.
- **Chosen (D213):** not C, but what macOS does today. Everything acts, except placing the caret in
  text, web content, terminals and destructive buttons. Apps of other toolkits get every click.

## 2. What other systems do

### macOS today

**The mechanism.**
- Each view answers `acceptsFirstMouse(for:)`. The default is no: "Most view objects refuse a
  click-through attempt, so the event simply activates the window"; `NSButton` and `NSSlider` say
  yes; a view may also decide by where the click landed **(P)**
  [NSView docs](https://developer.apple.com/documentation/appkit/nsview/acceptsfirstmouse(for:)).
- When the view refuses, "the window becomes the key window and discards the mouse-down event" **(P)**
  [Event Architecture](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/EventArchitecture/EventArchitecture.html).
- Apple's guide gives the reasoning in two examples: keep the default "in, for example, a control
  that affects the selected object in a window"; "the title-bar buttons of a window" click through
  **(P)** [Handling Mouse Events](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/HandlingMouseEvents/HandlingMouseEvents.html).
- SwiftUI has the same switch, `allowsWindowActivationEvents(_:)`, since macOS 15 (and iPadOS 18)
  **(P)** [SwiftUI docs](https://developer.apple.com/documentation/swiftui/view/allowswindowactivationevents(_:)).
  Before macOS 15, a SwiftUI button clicked through only with the bordered style; plain and custom
  styles did not **(S)** [Tietze, 2024](https://christiantietze.de/posts/2024/04/enable-swiftui-button-click-through-inactive-windows).
- No primary source says which other AppKit classes (table, outline, text view, toolbar item)
  accept the first click. A developer reports that overriding it on an outline view did not give
  click-through **(S)** [Apple forums](https://developer.apple.com/forums/thread/104462).
  Tried in Apple's apps **(T)**: tables, outlines and icon views (Finder's list and icons, Notes'
  note list, System Settings' sidebar) and toolbar items act on the first click; a text view does
  not, except on its selection. What a third-party subclass gets by default was not tried.

**The guidelines (Aqua, 2002, "Click-Through", pp. 82 to 85)** **(P)**
[archived PDF](https://dn721903.ca.archive.org/0/items/apple-hig/MacOSX_HIG_2002_06_01.pdf):
- "Click-through is not a property of a class of controls": the same control may act in one place
  and not in another.
- May act: pop-up menus, text fields, the close, minimize and zoom buttons, title bars with their
  proxy icons, toolbar buttons whose action is harmless, scroll bars.
- Should not act: anything harmful (Mail's Delete), hard to undo (Mail's Send), that dismisses a
  dialog (Save), or that changes the window's context (a new selection in a Finder column). There
  the window only comes forward.
- An action that asks for confirmation may act.
- Controls that click through are drawn normally in the inactive window; those that do not are
  drawn as disabled.
- Command held while dragging an inactive window "moves the window but does not make it active"
  (p. 80). The same rule is in the 1996 Macintosh guidelines **(P)**
  [Moving a Window](https://discmaster.textfiles.com/file/31918/Apple%20Developer%20Reference%20Library%20(December%201999)%20(Disk%202).iso/pc/technical%20publications/mac/higuidelines/higuidelines-119.html?html=true).
- The same edition contradicts itself: scroll bars are on the click-through list, yet p. 85 says
  "Only the active window can be scrolled".
- Against today's apps **(T)**: harmful buttons still wait (TextEdit's Delete in its save sheet);
  a sheet's Cancel and Done act, as the guidelines allow; a new selection now acts (Finder's list
  and icon views; its column view was not tried), against the guidelines; Command-drag of the title
  bar moves an inactive window without activating it, as written. Whether controls that wait are
  drawn as disabled was not checked.
- The 2004 and 2005 editions were not read (the file was too large to fetch). A search summary says
  they made click-through off by default in Carbon and on by default in Cocoa **(U)**.

**The current guidelines** no longer have a click-through section. What is left **(P)**:
- [Drag and drop](https://developer.apple.com/design/human-interface-guidelines/drag-and-drop): let
  people drag selected content from an inactive window without making it active first; an
  unselected file can be dragged from an inactive Finder window without changing its selection.
  Tried **(T)**: a file out of Finder and selected text out of TextEdit can be dragged from an
  inactive window, which stays behind while the drag lasts; but at the release (the drop done) the
  source app comes forward and becomes active, and in Finder the dragged file is then selected.
  With Command held, nothing comes forward.
- [Windows](https://developer.apple.com/design/human-interface-guidelines/windows): main, key and
  inactive states; the window buttons are grey in an inactive window.

**Scrolling.** "Beginning with OS X v10.5, NSScrollWheel events are sent to the window under the
mouse, whether the window is active or inactive." Before, only the key window scrolled **(P)**
[Event Objects and Types](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/EventObjectsTypes/EventObjectsTypes.html).
Tried **(T)**: Safari's page, TextEdit's text and Finder's sidebar scroll under the pointer in an
inactive window, and nothing comes forward.

**Command-click.** In a background Cocoa window, Command-click works a control without bringing the
window forward, but "doesn't work uniformly", and not on toolbar items, where Command-drag
rearranges them **(S)** [Daring Fireball, 2003](https://daringfireball.net/2003/05/much_ado_about_click-through).
Tried **(T)**: today it works on toolbar items too (Finder's view switch and Back, Safari's Reload
and sidebar button, Notes' sidebar button, System Settings' Back), on sidebars, lists, push buttons,
sheet buttons, checkboxes, Safari's page and Terminal's mouse reporting; the window stays behind
every time. It does nothing on a tab (Finder, Safari) or in text, and where Command already has a
meaning it does that instead: a link or Safari's Back opens a new background tab, a Finder sidebar
item opens in a new tab, a list row is added to the selection.

**Hover.** AppKit makes each view choose whether its pointer tracking works only in the key window,
only in the active app, or always ("You must specify one of the following options") **(P)**
[Tracking-Area Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/TrackingAreaObjects/TrackingAreaObjects.html).
The window buttons show their symbols when the pointer is over them in an inactive window **(T)**:
all three take their colors and symbols when the pointer is over any of them.

**Apple's own apps, and where they disagree.** Most reports are from 2003 to 2010. Current
versions of Safari, Finder, TextEdit, Notes, Reminders, System Settings and Terminal were tried
(section 10); Mail and Address Book (now Contacts) were not.

| App | What the first click does | Source |
|---|---|---|
| Safari | Toolbar and bookmarks bar act; page content does not (a link is not followed). The Downloads window's Clear button acts, though it cannot be undone. Tried: toolbar and tab bar act; the page gets no event at all from the first click (link, button, field, checkbox, text) **(T)**. The bookmarks bar and Downloads were not tried. | **(S)** [Daring Fireball, 2003](https://daringfireball.net/2003/05/the_problems_with_click-through) |
| WebKit (Safari's engine) | Accepts the first click only on the current selection, so a selection can be dragged out of a background window | **(S)** [WebKit test, source](https://chromium.googlesource.com/external/Webkit/+/master/Tools/TestWebKitAPI/Tests/mac/AcceptsFirstMouse.mm) |
| Mail | Compose and Reply act; Delete does not (as the guidelines ask). Not tried (it needs an account). The same split was seen in TextEdit's save sheet: Cancel acts, Delete does not **(T)**. | **(S)** Daring Fireball, 2003 |
| Finder | Toolbar buttons do not act; a click on an icon selects it; icons can be dragged out of a background window. Tried: the toolbar now acts (view switch, Back, tab bar) **(T)**, contradicting the report; an icon or list row is selected and a sidebar item opens **(T)**; a file can be dragged out **(T)**. | **(S)** Daring Fireball, 2003 |
| Address Book | A control drawn as active that only brought the window forward | **(S)** [Daring Fireball follow-up](https://daringfireball.net/2003/05/much_ado_about_click-through) |
| Pages | A click meant to bring the window forward pressed the toolbar's Text Box button | **(S)** [ignorethecode, 2008](https://ignorethecode.net/blog/2008/12/04/the-dreaded-click-through/) |
| Carbon apps (Finder, iTunes) vs Cocoa apps | "Native Carbon applications usually don't allow click-through on anything"; Cocoa apps do on controls | **(S)** [Mozilla bug 392188](https://bugzilla.mozilla.org/show_bug.cgi?id=392188) |
| Lists and trees in native apps | Do not act (a click does not change the selection). Contradicted today: Finder's list, Notes' note list and System Settings' sidebar change their selection on the first click **(T)**. | **(S)** Mozilla bug 392188 |
| Text views (does a click move the caret?) | No: in TextEdit and Notes the caret stays and a selection is kept; but a click on the selected text collapses the selection to a caret there **(T)** | **(T)** |
| Terminal | The first click is not passed to a program that asked for mouse reports; with Command it is **(T)** | **(T)** |

**Terminals.** Apple's Terminal does not pass the first click to a program that asked for mouse
reports, and does pass a Command-click without bringing the window forward **(T)**. iTerm2 does not
pass the first click to the program running in it; Ghostty changed
in 2025 to match, calling the old behavior "atypical for macOS applications" **(S)**
[Ghostty #6998](https://github.com/ghostty-org/ghostty/pull/6998). Alacritty passes it, and has an
open issue because clicking a link to bring the window forward opens the link **(S)**
[Alacritty #7747](https://github.com/alacritty/alacritty/issues/7747). iTerm2's settings have
focus-follows-mouse but nothing about the first click **(P)**
[iTerm2 docs](https://iterm2.com/documentation-preferences-pointer.html).

**Cross-platform toolkits on macOS**, which is where people meet the inconsistency most:

| Toolkit | First click in the content | Source |
|---|---|---|
| Electron | Off by default: "Default is `false` on macOS"; an app may set `acceptFirstMouse` | **(P)** [Electron docs](https://www.electronjs.org/docs/latest/api/structures/base-window-options) |
| Chromium | Web content does not act; tabs and the tab strip do; windows above the normal level (picture in picture) do | **(S)** [source](https://chromium.googlesource.com/chromium/src/+/refs/tags/141.0.7390.65/content/app_shim_remote_cocoa/render_widget_host_view_cocoa.mm), [code review](https://codereview.chromium.org/1815563002) |
| Firefox | Its own toolbars act; web content, tab close buttons and trees do not; click-through for web content was refused | **(S)** [bug 392188](https://bugzilla.mozilla.org/show_bug.cgi?id=392188), [bug 470130](https://bugzilla.mozilla.org/show_bug.cgi?id=470130) |
| Qt | Everything acts (its view says yes unless the window ignores input); the attribute to turn it off was removed and restored more than once and reported to do nothing | **(S)** [Qt source](https://code.qt.io/cgit/qt/qtbase.git/tree/src/plugins/platforms/cocoa/qnsview_mouse.mm?h=6.0), [QTBUG-83713](https://bugreports.qt-project.org/browse/QTBUG-83713) |
| winit (the windowing library under our renderer) | Everything acts by default (`accepts_first_mouse: true`) | **(P)** [winit 0.30.5 source](https://docs.rs/crate/winit/0.30.5/source/src/platform_impl/macos/window_delegate.rs) |
| GTK | Nothing found | **(U)** |

Wine on macOS changed in 2022 so that Windows apps stop acting on the first click, "This mirrors
the expected behavior of Mac apps" **(S)**
[wine-devel](https://www.winehq.org/pipermail/wine-devel/2022-March/211624.html).

**Where macOS disagrees with itself**, in short:
1. Inside one app: Safari's toolbar acts and its page does not, but an irreversible Clear does;
   Mail's Compose acts and Delete does not; the Finder's toolbar does not act but its icons select.
   Tried **(T)**: Safari's split holds; the Finder's toolbar now acts; TextEdit's save sheet splits
   the way Mail did (Cancel acts, Delete waits).
2. Between Apple's frameworks: Carbon swallowed, Cocoa acted on controls and toolbars, SwiftUI
   depended on a button's style until macOS 15.
3. Between guidance and practice: controls that do not act were to look disabled, but Apple shipped
   ones that looked live and did nothing; the 2002 guidelines both list scroll bars as acting and say
   only the active window scrolls.
4. Between toolkits: Qt and winit act everywhere; Chromium, Firefox, WebKit and Electron (by
   default) do not act in their content; terminals split.
5. Command-click acts without bringing forward on most controls, but not on toolbars. Tried
   **(T)**: it now works on toolbars too, but not on tabs, and where Command has a meaning of its
   own (links, list selection, Finder's sidebar) it does that instead.
6. Between Apple's native views and the rest **(T)**: in Finder, Notes, Reminders and System
   Settings nearly every first click acts, a new selection included; in Safari's page and in
   Terminal nothing does; in text only a click on the selection does.

Commentators said so at the time: John Gruber argued for "off by default, on by exception" and
called the result inconsistent **(S)**
[Daring Fireball, 2003](https://daringfireball.net/2003/05/the_problems_with_click-through); in 2008,
users cannot predict which controls act: "there's no consistency" **(S)**
[ignorethecode](https://ignorethecode.net/blog/2008/12/04/the-dreaded-click-through/).

### Classic Mac OS and NeXT

- Classic Mac OS (System 7 to 9) swallowed: "When a user clicks in an application window, the click
  activates the window, but makes no other changes" **(P)**
  [Macintosh HIG, The Active Window](https://discmaster.textfiles.com/file/31918/Apple%20Developer%20Reference%20Library%20(December%201999)%20(Disk%202).iso/pc/technical%20publications/mac/higuidelines/higuidelines-114.html?html=true).
  Inside Macintosh adds: "To make a selection in the window, the user must click again", and names
  the Finder as the exception, which selects on the first click **(P)**
  [Inside Macintosh: Toolbox](https://developer.apple.com/library/archive/documentation/mac/Toolbox/Toolbox-190.html).
- NeXTSTEP and OPENSTEP: `acceptsFirstMouse:` is in the OpenStep specification **(S)**
  [GNUstep reference](https://www.ict.griffith.edu.au/teaching/2501ICT/archive/resources/documentation/Developer/Gui/Reference/NSView.html);
  that the per-view convention began at NeXT, and what NeXT's own apps did, is **(U)**. OS X joined
  the two: classic Mac's swallow as the default, NeXT's per-view switch as the exception.

### Windows 10 and 11

- The window is told `WM_MOUSEACTIVATE` and answers with one of four values: activate and keep the
  click (`MA_ACTIVATE`), activate and drop it (`MA_ACTIVATEANDEAT`, "Activates the window, and
  discards the mouse message"), or the same two without activating **(P)**
  [WM_MOUSEACTIVATE](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-mouseactivate).
  The parent is asked first, so a container decides for its children.
- The default (`DefWindowProc`) activates the window "and then posts the button-down message" **(P)**
  [About Mouse Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-mouse-input).
  So every click acts unless an app says otherwise.
- We found no source naming a well-known Windows app that drops the first click, and no Microsoft
  design guidance on the question **(U)**.
- "Scroll inactive windows when hovering over them" is a setting **(P)**
  [Microsoft support](https://support.microsoft.com/en-us/windows/hardware/input-devices/change-mouse-settings),
  on by default **(S)** [ElevenForum](https://www.elevenforum.com/t/turn-on-or-off-scroll-inactive-windows-in-windows-11.6102/).
- Activation that follows the pointer ("X-Mouse") exists as a system setting
  (`SPI_SETACTIVEWINDOWTRACKING`) **(P)**
  [SystemParametersInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfoa);
  off by default **(U)**.

### GNOME (Mutter)

- Defaults: `focus-mode` is `click` (also `sloppy` and `mouse`), `raise-on-click` is true,
  `auto-raise` false, and the modifier for moving windows is Super **(P)**
  [gsettings schema](https://github.com/GNOME/gsettings-desktop-schemas/blob/master/schemas/org.gnome.desktop.wm.preferences.gschema.xml.in).
- Mutter focuses and raises the window at the press, then lets the press go on to the app
  (`meta_window_handle_ungrabbed_event` in `src/core/window.c`, returning "propagate") **(P)**
  [mutter source](https://github.com/GNOME/mutter). On X11 it replayed the click to the app **(P)**
  [commit mail, 2014](https://lists.gnome.org/archives/commits-list/2014-February/msg09329.html).
- No setting swallows it. A user asked for the macOS behavior in mutter issue 1054 **(S)**
  [issue](https://gitlab.gnome.org/GNOME/mutter/-/issues/1054); its status could not be read **(U)**.

### KDE Plasma (KWin)

The only desktop found with a full set of settings for this (System Settings, Window Management,
Window Behavior, "Window Actions" and "Titlebar Actions"). Defaults from `kwin.kcfg` **(P)**
[kwin.kcfg](https://invent.kde.org/plasma/kwin/-/raw/master/src/kwin.kcfg); the choices from
`options.cpp` **(P)** [source](https://github.com/KDE/kwin/blob/master/src/options.cpp); the
settings described in the [manual](https://docs.kde.org/stable_kf6/en/kwin/kcontrol/windowbehaviour/index.html) **(P)**.

| Where | Default | Other choices |
|---|---|---|
| Inner area of an inactive window, left button | Activate, pass click and raise on release | Activate, raise and pass click; Activate and pass click; **Activate** (swallows); **Activate and raise** (swallows); and others |
| Inner area, middle and right buttons | Activate and pass click | the same |
| Inner area, wheel | Scroll (the inactive window scrolls; nothing else happens) | Activate and scroll; Activate, raise and scroll |
| Title bar of an inactive window | Left: Activate and raise; middle: Nothing; right: Operations menu | many |
| Title bar of the active window | Left: Raise | many |
| With the modifier (Meta) | Left drag: Activate, raise and move; right drag: Activate, raise and resize; middle: Toggle raise and lower | Move (without activating or raising), Resize, and others |
| Focus policy | Click to focus; "Click raises active window" on | Focus follows mouse, Focus under mouse, Focus strictly under mouse (each with variants) |

"Raise on release" became the default in KWin 6.3 so that a drag started in a background window does
not bring it over the place it is dropped **(P)**
[commit](https://invent.kde.org/plasma/kwin/-/commit/5f85280563cc44988c083737acfd7fdc0d607721),
[bug 489806](https://bugs.kde.org/show_bug.cgi?id=489806). Its known cost: a menu opened in a lower
window opens without the window coming forward **(S)**
[bug 503669](https://bugs.kde.org/show_bug.cgi?id=503669).

### Other compositors and X11 window managers

- **X11's choice.** A window manager grabs the press; it then either replays it ("the pointer grab
  is released and that event is completely reprocessed": the app gets it) or keeps it (swallowed)
  **(P)** [XAllowEvents](https://tronche.com/gui/x/xlib/input/XAllowEvents.html).
- **Openbox** binds Focus and Raise to a press in the client area, and "the clicks will be passed
  through to the application" **(P)** [bindings](https://redtide.github.io/openbox-wiki/Help/Bindings),
  [default rc.xml](https://sources.debian.org/data/main/o/openbox/3.6.1-12/data/rc.xml); binding
  them elsewhere swallows **(S)**.
- **xfwm4 (Xfce)** always replays; no setting **(P)** (`src/events.c`,
  [source](https://github.com/xfce-mirror/xfwm4)).
- **IceWM** has `PassFirstClickToClient`, on by default ("Pass focusing click on client area to
  client") **(P)** [man page](https://man.archlinux.org/man/icewm-preferences.5.en).
- **sway** focuses on the press and sends it on; only its own bindings and modifier drags keep it;
  no setting **(P)** (`sway/input/seatop_default.c`, [source](https://github.com/swaywm/sway);
  [sway(5)](https://man.archlinux.org/man/sway.5.en)). i3 behaves the same **(U)**.
- **niri**: focus-follows-mouse exists; no setting about the first click found **(P)**
  [configuration](https://niri-wm.github.io/niri/Configuration:-Input).
- **Hyprland**: has focus-follows-mouse modes (`follow_mouse` 0 to 3); whether any setting swallows
  the click was not confirmed **(U)**.

### ChromeOS and iPadOS

- **ChromeOS**: the window manager's focus controller activates the window at the press and does not
  consume the event, so the click acts **(P)** (`ui/wm/core/focus_controller.cc`,
  [Chromium source](https://github.com/chromium/chromium)).
- **iPadOS** with a pointer and several windows (Stage Manager): no statement found. SwiftUI's
  `allowsWindowActivationEvents` exists on iPadOS 18, which suggests the same idea (a view may
  claim the click that activates its window), but the default was not found **(U)**.

## 3. Where the difficulty is

When the first click acts, it hurts where the person meant only "bring this forward":

| Case | Harm | Who protects against it |
|---|---|---|
| A destructive or final button (Delete, Send, Save in a dialog, Clear) | Done without meaning to | macOS guidelines (by hand, per control; TextEdit's Delete waits, its Cancel acts **(T)**); nobody else |
| Text | The caret moves; a selection is lost | macOS by default (views refuse; a click on the selection still collapses it **(T)**); nobody else |
| A list, table, sidebar or icon view | The selection changes, and with it what the window shows | Classic Mac OS (except the Finder); Firefox and Chromium on macOS. Not Apple's native apps today: Finder, Notes and System Settings change the selection on the first click **(T)** |
| A press that starts a drag | The window jumps forward over the drop target | KWin 6.3 (raise on release); macOS keeps the source behind during the drag, then brings it forward at the drop **(T)** |
| A terminal program reading the mouse | The program gets a click (moves a cursor, selects a pane) | Terminal **(T)**, iTerm2 and Ghostty on macOS; nobody on Linux |
| A link in a reference window | The page changes | Chromium, Firefox and Safari **(T)** on macOS; nobody else |
| A toolbar button next to where the pointer happened to be | A command runs (the Pages case) | Nobody among the Apple apps tried: every toolbar acts, the Finder's included **(T)** |

When the first click is swallowed, it hurts where the intent was obvious:

| Case | Harm | Who acts anyway |
|---|---|---|
| A plain, harmless button (Reply, Play, Next) | Two clicks for one action | macOS (buttons accept; System Settings' push buttons and Reminders' checkbox act **(T)**); everyone but classic Mac OS |
| A toolbar or media control of a window beside the one in use | The person must activate, then click again, then come back | macOS toolbars (every one tried **(T)**); everyone else |
| The window's own close, minimize and zoom buttons | Closing a background window takes two clicks | macOS **(T)**, and every system found |
| A link in a reference window, followed on purpose | Two clicks | Everyone but macOS browsers |
| Dragging a file or text out of a background window | Impossible without activating first | macOS allows it as a stated exception |

Scrolling is not part of the dilemma: every current system sends the wheel to the window under the
pointer without activating it (macOS since 10.5, tried on 27 **(T)**; Windows by default, KWin by
default).

## 4. What we have today

From reading the code; nothing was run for this document.

**The compositor** (`desktop/compositor/`):
- A press on a window's surface: `button_input` in `src/pointer.rs` first calls `focus_window`, which
  raises the window and makes it active (`space.raise_element(window, true)`), gives it the keyboard
  (`wl_keyboard.enter`), and sends the pending configures (the `activated` state). Then, unless one
  of two compositor gestures applies, it sends the press to the app (`pointer.button`). The release
  goes to the app too. **So every first click acts today: option A.** There is no setting and no
  exception by kind of window.
- The two gestures that keep the press: Control and Command held (a move or resize from anywhere,
  `window_drag`), and a press in the app's declared drag region (`in_drag_region`, from our
  `rouge_window_shape_v1` protocol). Both raise and activate the window first, at the press. There
  is no way to move a window without raising it.
- The compositor's own frame (`frame_press` in `src/decorations.rs`): a press on the bar, an edge or
  a button raises and activates the window at the press. The bar then moves or zooms it; a button
  acts at the release if the pointer is still on it (close asks the app to close; zoom toggles;
  minimize does nothing yet). So closing an inactive window brings it forward first, then closes it.
- Scrolling (`PointerAxis` in `src/udev.rs`) goes to the surface under the pointer, active or not,
  and neither raises nor activates it.
- Pointer motion (`pointer_to`) goes to the surface under the pointer whatever its window's state,
  so apps see hover in inactive windows. The compositor's own buttons have no hover look today
  (normal, pressed or inactive only, `bar_prepare`).
- The press that activated a window counts as the app's recent input (`note_input`), so a menu
  opened by that first click is allowed to grab the pointer.

**The framework** (`kit/`):
- The window's active state reaches the renderer as a focus event: `view.rs` sets
  `Host.window_inactive` from `on_window_focus`, and it drives the `inactive:` style variant
  (`crates/core/src/style.rs`; selections turn grey, the window frame's look). It reaches no
  JavaScript: no hook or context tells a component that its window is inactive (`window-context.ts`
  has none; `windowFrame.tsx` takes `isActive` from its caller, for previews).
- On Wayland, the windowing library (winit) reports focus from `wl_keyboard.enter` and `leave`, "The
  keyboard focus is considered as general focus" **(P)**
  [winit source](https://docs.rs/crate/winit/0.30.5/source/src/platform_impl/linux/wayland/seat/keyboard/mod.rs),
  not from the `activated` state. Our compositor sends the keyboard enter before the press, so the
  framework sees the window as active by the time the press arrives, and nothing marks the press as
  the one that activated it. The press then acts as any other: it selects a row, moves the caret,
  presses a button.
- On macOS, winit accepts the first click for the whole window by default **(P)** (source above),
  and nothing in `kit/crates` sets it otherwise. So our apps on macOS most likely act on every
  first click, like Qt apps. Not verified: our renderer is a fork whose windowing code was not read
  here, and nothing was run. The window's three buttons there are AppKit's own (`window.rs`), so
  they behave as AppKit's.
- The framework does not speak our own Wayland protocols yet: `rouge_window_shape_v1` is used only by
  the compositor's probe client (`examples/probe-client.rs`); on Linux the framework's window keeps
  its default frame (`window.rs`). Any option below that needs our apps to talk to the compositor
  needs that channel first, the same work the shape protocol needs.
- Pieces that help: a press already carries its modifiers and its place in a run of quick presses
  (`specs/13-app-framework.md`); a component knows when it sits in a toolbar (`toolbar-context.ts`).

**Unknown without running it:** the exact order in which the framework handles the focus event and
the press on our compositor; whether the renderer's fork changes winit's macOS default; whether the
renderer's hover states draw in an inactive window.

## 5. What the protocols allow on our desktop

On Wayland the compositor alone decides whether a press reaches an app. An app learns that its
window is active from the toplevel's `activated` state, which the protocol says is for drawing only:
"Do not assume this means that the window actually has keyboard or pointer focus" **(P)**
[xdg-shell](https://wayland.app/protocols/xdg-shell). Nothing in the standard protocols tells an app
"this press is the one that brought you forward". The ways open to us:

| Mechanism | Compositor | Our framework | Apps of other toolkits (GTK, Qt, Electron, X11 apps through Xwayland) |
|---|---|---|---|
| **M1. Always deliver** (today) | Nothing to do | Nothing | Every click acts, as on GNOME and KDE |
| **M2. Always swallow** | Keep the press that activates a window, and its release, from the app (a small grab until release); the frame and scrolling unchanged | Nothing on Linux; on macOS, turn winit's first-click acceptance off so both platforms match | The first click only brings forward. They work, but behave unlike on any other Linux desktop |
| **M3. Deliver, and tell our apps which press activated the window** | One event in a protocol of ours, sent just before the press, naming its serial | Learn the protocol (the channel above); carry an "activating" flag on the press into the core; each kind of control applies the rule. On macOS, answer `acceptsFirstMouse` by asking the element under the pointer (a change in the renderer's windowing layer, as WebKit does) | They do not bind the protocol, so they get M1 (or M2 if chosen for them) |
| **M3b. Same, guessed without a protocol** (a focus event just before the press) | Nothing | A heuristic in the framework | Not applicable. Fragile: any compositor, or a keyboard switch just before a click, breaks it. Not recommended |
| **M4. Swallow by region** | Our apps declare where the first click acts (like the drag region of `rouge_window_shape_v1`); elsewhere the press on an inactive window is kept | Compute the regions on each layout change and send them | No regions: deliver or swallow everything, as chosen |
| **M5. Swallow by kind of app** (by app id: terminals, browsers) | A list | Nothing | A guess by name; wrong for any app not on the list. Only as a user's override |

M4 is the cheaper half of M3 for a fixed rule (toolbar yes, content no), but cannot express a rule
that depends on state at the press (a drag of what is already selected). M3 can express any rule
and costs about the same in the compositor. Neither changes anything for other toolkits.

When the window comes forward is a separate choice that any mechanism can take: at the press
(today), or, as KWin 6.3 does, at the release, and not at all when the press became a drag. On
Wayland the compositor sees the drag start (`wl_data_device.start_drag` with that press's serial),
and a menu's grab (`xdg_popup.grab` with that serial), so it can raise for a menu at once and never
for a drag.

## 6. The options

All costs are our own rough estimates, for a first version with its checks.

**A. Every click acts, for every app.** As Windows, GNOME, KDE, sway and ChromeOS. Today's
behavior.
- For: nothing to build; no click is ever wasted; apps of every toolkit behave as on any Linux
  desktop; predictable in one sentence.
- Against: every harm in the first table of section 3, with no way for our own apps to protect a
  Delete button, a selection or a caret; departs from the classic macOS guidelines the desktop
  follows (D63).
- Cost: none.

**B. The first click only brings the window forward, for every app.** As classic Mac OS, KDE's
"Activate and raise", IceWM's `PassFirstClickToClient=0`.
- For: uniform and predictable in one sentence; no harm in section 3's first table; cheap; the
  compositor enforces it, so no app can get it wrong.
- Against: every harm in the second table (two clicks for a harmless button, a background toolbar or
  media control); no drag out of a background window; other toolkits' apps behave unlike anywhere
  else on Linux, and unlike themselves on macOS (Qt and winit apps act there).
- Cost: about a day in the compositor (a grab that keeps the press and its release); on macOS, one
  setting in the renderer's windowing layer.

**C. The window's frame and toolbar act; the content waits (our apps). Other apps: every click
acts.** macOS's intent, reduced to one rule that a person can learn and a developer cannot get wrong
by accident, because the components apply it:
- Acts on the first click: the window's own buttons; the title bar (moves, double click zooms);
  controls in the toolbar and title bar, except one marked destructive; scroll bars.
- Only brings forward: everything in the content: list, table and sidebar selection, text (no caret
  move), links, buttons (including a dialog's or sheet's), sliders, web content.
- Exception: a press on something already selected (or on an item that can be dragged) may start a
  drag without bringing the window forward, as Apple's drag-and-drop guidelines ask.
- An app may opt a specific control in (a Play button in a media window's content), never out of the
  frame's buttons.
- For: none of the content harms; the common "obvious" clicks (toolbar, window buttons) still act;
  matches what the stricter macOS apps do (Safari, Chromium, Firefox: chrome acts, content waits;
  Safari and Terminal tried **(T)**), though not Apple's native apps, which act in their content
  too (section 10);
  the same on our desktop and on macOS; other toolkits unchanged from any Linux desktop.
- Against: a content button (Reply in a message body, a form's Submit) takes two clicks; two
  behaviors on one desktop (our apps and the others); the protocol and the per-control rule are
  real work.
- Cost: compositor about two days (the protocol event, raise on release, checks); framework about a
  week (the protocol channel, the flag on presses, the rule in each kind of component, and the macOS
  hit test in the renderer's windowing layer).

**D. Everything acts except what would change what you are looking at (our apps). Other apps:
every click acts.** Closer to what AppKit's controls do in practice (buttons and sliders accept;
tables and text do not). Tried **(T)**: in Apple's apps today tables do accept, so what they do is
this option without two of its exclusions: a new selection acts, and so do a sheet's Cancel and
Done (section 10):
- Only brings forward: a click that would change a selection, move the caret, follow a link, or
  press a button marked destructive or one that dismisses a dialog.
- Acts: everything else, in the toolbar and in the content.
- For: fewer wasted clicks than C (Reply in a message acts); still protects selections, text, links
  and Delete.
- Against: the rule has more parts, every control in the library and every custom control must be
  classified, and a missed one is the Pages case; the person cannot tell by looking which content
  button will act (the "no consistency" complaint about macOS).
- Cost: as C, plus classifying every component (a few more days), and a destructive marking that
  every app must set correctly.

**E. A setting.** Any of the above as the default, with KDE-like choices in Settings. Not an
alternative: a later addition to any option. Each choice offered is one more behavior to check.

**The hard cases under each option:**

| Case | A | B | C | D |
|---|---|---|---|---|
| Delete or Send in the content | acts | brings forward | brings forward | brings forward (if marked) |
| Delete in the toolbar | acts | brings forward | brings forward (marked destructive) | brings forward (if marked) |
| A click in text | moves the caret | brings forward | brings forward | brings forward |
| A click on a list row | selects | brings forward | brings forward | brings forward |
| A drag of a file or of selected text | drags; window raised at the press today | impossible | drags; window stays | drags; window stays |
| A terminal app (foot, Ghostty, a GTK terminal) | the program gets the click | brings forward | the program gets the click (another toolkit) | the same |
| A link in a reference window | followed | brings forward | brings forward | brings forward |
| A harmless toolbar button (Reply, Play) | acts | brings forward | acts | acts |
| A harmless button in the content | acts | brings forward | brings forward | acts |
| The window's close button | acts (see section 7) | per section 7 | acts | acts |
| A GTK or Qt app's button | acts | brings forward | acts | acts |
| Scrolling | scrolls, no raise | the same | the same | the same |

## 7. The side questions

Each can be answered with any option above.

1. **The window's own buttons on an inactive window.** Every system found makes them act on the
   first click; Apple's guide names them as its example of click-through **(P)**. Today ours act but
   bring the window forward first. **Recommended: always act; close and minimize do not bring the
   window forward first (a window about to go away need not flash to the front); zoom does.** macOS
   does exactly this **(T)**: close and minimize act and nothing comes forward, the app is not
   activated; the green button (a plain click on it means full screen) and Option-click on it
   (zoom) act and bring the window forward.
2. **A modifier that acts without bringing forward, and one that moves without raising.** macOS:
   Command-drag of an inactive window's title bar moves it without activating it **(P)**, a rule
   since classic Mac OS; Command-click works a control in a background window without activating it,
   unevenly **(S)**. Both tried **(T)**: Command-drag of the title bar moves the window, which stays
   behind and inactive; Command-click acts behind on nearly every control (section 2, "Command-click").
   KWin offers "Move" without activation as a choice **(P)**. **Recommended:
   Command held at the press of a move (the title bar, the app's drag region, or the Control-Command
   drag anywhere) moves the window without raising or activating it. Command-click on an inactive
   window's content goes to the app without activating the window, for our apps only, later, since
   apps use Command-click to extend a selection and the use is rare.**
3. **Scrolling the window under the pointer, active or not.** As macOS since 10.5 (tried on 27
   **(T)**), Windows and KWin by default, and ours today. **Recommended: keep: the window under the pointer scrolls, and is
   neither raised nor activated.**
4. **A press that starts a drag from an inactive window: raise at the press or the release?** KWin
   6.3 raises on release so the source window does not cover the drop target **(P)**; Apple asks that
   dragging from an inactive window not activate it **(P)**. macOS keeps the source window behind
   while the drag lasts, but brings it forward and activates it at the drop **(T)**, unless Command
   is held. The title bar raises at the press **(T)**. **Recommended: an inactive window
   comes forward at the release, and not at all if the press became a drag; at once if the press
   opened a menu (avoiding KWin's bug 503669). The title bar and the window buttons are the
   exception: the bar raises at the press (unless Command is held), so a window being moved is in
   front.**
5. **Hover in an inactive window.** The project's design rule is no visual change on hover for
   controls (D62), with the window buttons' symbols on pointer-over kept (Q80). AppKit lets each view
   choose whether hover works in an inactive window **(P)**. **Recommended: in an inactive window,
   nothing changes on hover except the pointer's shape (an I-beam over text, which tells the person
   where they are) and the window buttons' symbols; tooltips only in the active window.** macOS
   does the same with tooltips **(T)**: a toolbar button's tooltip in Safari and in Finder shows
   when the window is active and not when it is inactive; the window buttons show their symbols in
   an inactive window **(T)**.

## 8. Recommendation

**What was chosen (D213, 2026-12-21).** After the macOS trial, the question was put again with a
new first option, "as macOS does today", recommended in place of C (section 9). The owner chose it:
in our apps everything acts, except placing the caret in text, web content, terminals and
destructive buttons, which only bring the window forward. The side answers of section 7 hold as
proposed, items 1 to 4, with the drop kept stricter than macOS. Item 5 (hover) was not asked and
is not decided. The recommendation below is the one written before the trial; it is kept as it was.

**Option C, with the side answers above.** It is the only option that avoids both lists of harms
where it matters most: the content, where a stray click changes a selection, moves a caret, follows a
link or deletes, waits; the frame and toolbar, where the person's aim is usually obvious, act. It is
the rule the better-behaved macOS apps follow (Safari, Chromium and Firefox: chrome acts, content
waits; Safari and Terminal tried **(T)**) and the intent of the classic guidelines the desktop
follows (D63). It is not what Apple's native apps do today: Finder, Notes, Reminders and System
Settings act in their content too, selections included (section 10, which also gives a view on
whether this should change the recommendation). It avoids macOS's flaw:
there, every view decides alone, so apps disagree; here, the rule is stated once and applied by our
components, so our apps cannot disagree with each other or with themselves on macOS. Apps of other
toolkits keep the click, as they get it on every other Linux desktop; swallowing for them would be a
surprise that we cannot make consistent anyway. B is the honest alternative if one rule for every
app matters more than one wasted click on a toolbar.

## 9. The question for the owner

**Asked twice, answered on 2026-12-21.** The draft below was asked first. The owner asked for the
macOS trial before choosing. After the trial (section 10), the question was asked again with these
options: (1) as macOS does today (recommended): everything acts, except placing the caret in text,
web content, terminals and destructive buttons, which only bring the window forward; (2) every
click acts, in every app; (3) only the window's buttons and toolbar act (C); (4) the first click
never acts (B). The owner's answer:

> option 1: As macOS does today (recommended): everything acts, except placing the caret in text,
> web content, terminals and destructive buttons, which only bring the window forward; Ok for this.
> But I guess then that means some of it will be in framework (text and destructive button) and
> some will be up to the apps (terminal/browser).

Recorded as [D213](../../../../decisions/D213-the-first-click-acts-as-macos-does-today.md). The
first draft, with the trial's correction to its macOS sentence:

> When you click in a window that is not the active one, should that click also act?
> Today every click acts, as on Windows and GNOME. Classic Mac OS never acted. macOS 27, tried:
> in Apple's own apps almost every first click acts (toolbars, sidebars, lists, buttons,
> checkboxes), except in text, web pages and the terminal, and on a destructive button.
> Whatever you pick: scrolling works in any window; close and minimize act without bringing the
> window forward; Command-drag moves a window without raising it; a drag out of a background window
> leaves it where it is.
> Details: desktop/compositor/docs/proposals/first-click.md

Options:
1. **C (recommended):** in our apps, the window's buttons and toolbar act; a click in the content only
   brings the window forward. Other apps: every click acts.
2. **A:** every click acts, in every app (as today, Windows and GNOME).
3. **B:** the first click only brings the window forward, in every app (classic Mac OS).
4. **D:** in our apps, everything acts except selecting, placing the caret, links and destructive
   buttons. Other apps: every click acts.

## 10. Tried on macOS 27.0.1, 2026-12-21

**How.** In the macOS test VM: macOS 27.0.1 (build 26A434), one display of 1472 × 920 at scale 1.
Apps: Finder 27.0, Safari 27.0.1, TextEdit 1.21, Notes 4.13, Reminders 7.0, System Settings 1.0,
Terminal 2.15; Calculator 12.0 was the active app while each target window was inactive. Each
click was a real mouse press and release posted at the system's input level, at a point found in
the accessibility tree (not guessed), after checking that the topmost window at that point
belonged to the target app. "Acts" was read from the app's own state after the click: a selection,
a pane, a window's title, a checkbox's value, a page's own log of its mouse events, the bytes a
program in Terminal received. "Comes forward" was read from the frontmost app and the window order.
Where a click that did nothing could also be a failed measurement, the same click was made in the
active window as a control, and it acted. Every case ran three times with the same result unless
the table says otherwise. Only scratch windows, files, notes and a reminder made for the trial were
clicked; the page in Safari came from a local server of the trial's own. The target window did not
overlap the active one at the click point; the partly covered case is at the end.

Command: whether the same click with Command held acts, and whether the window then stays behind.

| App | Control | Acts on first click | Comes forward | With Command held |
|---|---|---|---|---|
| TextEdit | Close button (scratch window) | yes | no, the app is not activated | not tried |
| TextEdit | Minimize button | yes | no | not tried |
| TextEdit | Green button (full screen) | yes | yes | not tried |
| TextEdit | Option-click on the green button (zoom) | yes | yes | not tried |
| TextEdit | Hover over the three window buttons | colors and symbols show | no | |
| Finder | Toolbar view switch (to icon view) | yes | yes | acts, stays behind |
| Finder | Toolbar Back | yes | yes | acts, stays behind |
| Finder | Tab bar (the other tab) | yes | yes | nothing, stays behind |
| Finder | Sidebar item (Applications) | yes, navigates | yes | opens it in a new tab, stays behind |
| Finder | List row | yes, selects | yes | adds it to the selection, stays behind |
| Finder | Icon (icon view) | yes, selects | yes | selects, stays behind |
| Finder | Double click on a folder icon | yes, opens it | yes | not tried |
| Safari | Toolbar Back | yes | yes | opens the previous page in a new background tab, stays behind |
| Safari | Toolbar Reload | yes | yes | reloads, stays behind |
| Safari | Toolbar sidebar button | yes | yes | acts, stays behind |
| Safari | Tab bar (the other tab) | yes | yes | nothing, stays behind |
| Safari | Page: link | no, the page gets no event | yes | the page gets the click; the link opens in a new background tab, stays behind |
| Safari | Page: button | no, no event | yes | acts, stays behind |
| Safari | Page: text field | no, no event, no focus | yes | takes focus, stays behind |
| Safari | Page: checkbox | no, no event | yes | toggles, stays behind |
| Safari | Page: plain text | no, no event | yes | the page gets the click, stays behind |
| TextEdit | Text, away from the selection | no: the caret stays, the selection is kept | yes | nothing, stays behind |
| TextEdit | Text, on the selected words | yes: the selection collapses to a caret there | yes | not tried |
| TextEdit | Save sheet ("keep this new document?"): Cancel | yes | yes | acts, stays behind |
| TextEdit | Same sheet: Delete (destructive) | no: the sheet stays | yes | acts (the scratch document is discarded), stays behind |
| Notes | Note list row | yes, selects | yes | adds it to the selection, stays behind |
| Notes | Toolbar sidebar button | yes | yes | acts, stays behind |
| Notes | Text, away from the selection | no | yes | nothing, stays behind |
| Notes | Text, on the selected words | yes: the selection collapses | yes | not tried |
| Notes | Welcome sheet: Continue (one run; it shows once) | yes | yes | not tried |
| Notes | Alert sheet: Cancel (one run; it shows once) | yes | yes | not tried |
| Reminders | Checkbox of a reminder | yes, toggles | yes | toggles, stays behind |
| Reminders | Welcome screen: Continue (one run) | yes | yes | not tried |
| System Settings | Sidebar item (Appearance) | yes | yes | acts, stays behind |
| System Settings | Toolbar Back | yes | yes | acts, stays behind |
| System Settings | Content row that opens a page (General, About) | yes | yes | acts, stays behind |
| System Settings | Push button that opens a sheet (About, Details…) | yes | yes | acts, stays behind |
| System Settings | That sheet's default button, Done | yes | yes | acts, stays behind |
| Terminal | Click over a program that asked for mouse reports | no, the program gets nothing | yes | the program gets the press and release, stays behind |

The same trial for scrolling, drags, menus and covered windows:

| Case | What happens |
|---|---|
| Scroll wheel over an inactive window (Safari's page, TextEdit's text, Finder's sidebar) | It scrolls; nothing comes forward, no app is activated. |
| Drag an inactive window by its title bar | The window comes forward at the press, before it moves. |
| The same with Command held | The window moves and stays behind; its app is not activated. |
| Drag a file out of an inactive Finder window (icon view) onto another app's window | The drag works (the file's path arrived in the target). Finder stays behind while the drag lasts, then comes forward and is activated at the release, with the dragged file selected. With Command held, the drag works (Terminal, the target, took a Command-drop as "change to that folder") and Finder stays behind; the file still ends up selected. |
| Drag selected text out of an inactive TextEdit window onto another app's window | The drag works (the text arrived). TextEdit stays behind during the drag and comes forward at the release; with Command held it stays behind. |
| Click on an inactive Finder icon while another app's menu is open | The menu closes, and the click also reaches the icon: it is selected and Finder comes forward. |
| Pointer resting three seconds on a toolbar button of an inactive window (Safari's Reload, Finder's view switch) | No tooltip; the same in the active window shows one. |
| Target window partly covered by the active one, click on its visible part (Finder icon, Safari page button, TextEdit text) | The same as uncovered: Finder selects, Safari's page gets nothing, the caret stays; each window comes forward. Command: the Finder icon is selected behind. |

**The pattern that holds.** In Apple's native apps nearly every first click acts and brings the
window forward: toolbars, tabs, sidebars, lists, icons, checkboxes, push buttons, a sheet's Cancel,
Done and Continue. Three places do not act: text (the caret does not move), web content and the
terminal (the content gets no event at all), and a destructive button (TextEdit's Delete). Close and
minimize act without bringing the window forward; full screen and zoom bring it forward. Command
held makes nearly every click act behind, the window staying where it is, except on tabs and where
Command has a meaning of its own. Scrolling never brings anything forward. A drag out of an inactive
window does not raise it while the drag lasts, but the source comes forward at the drop.

**Where Apple's apps disagree, with each other and with the guidelines.**
- Native views and web views split: a button in System Settings acts on the first click, a button
  in a page in Safari does not. A checkbox in Reminders toggles, a checkbox in a page does not.
- A new selection acts in Finder, Notes and System Settings, against the 2002 guidelines (they
  name a Finder column's selection as a click that should not act) and against the old reports
  that native lists do not act.
- Text refuses the first click except on its selection (presumably so that the selection can be
  dragged out), where the click collapses the selection when no drag follows. So the one place
  where a first click in text acts is the place where it loses the most.
- A sheet's Cancel acts and its Delete does not, inside the same sheet: the guidelines' rule for
  harmful buttons is applied per button, as written. The guidelines also list Save as a button that
  should not act; it was not tried (it would write a file).
- Command-click no longer fails on toolbars, as the 2003 report said; it does nothing on tabs.
- Drag and drop: Apple's guidelines ask that a drag from an inactive window not activate it. It
  does not during the drag, but it does at the drop.

**Surprises.** That the Finder's toolbar and lists act (the reports said the reverse); that close
and minimize do not even activate the app; that the click on the selected words collapses them;
that a drag ends with the source app active, the drop target not.

**Not tried, and why.**
- Mail: it needs an account to show a mailbox (no account may be added). So Mail's Delete and Send
  are still the 2003 report.
- A toggle in System Settings: each one changes a system setting. A push button and a sheet's
  default button were tried instead.
- TextEdit's Save in the save sheet: it would write a file outside the scratch folder.
- Notes' Checklist toolbar button (a toolbar button that changes the note): the readings of its
  state disagreed between runs, so it is not recorded.
- Finder's column view, Safari's bookmarks bar and Downloads window, Calendar, Maps, Music:
  not reached in the time.
- Xcode is not installed; no Qt or GTK app is installed. Copies of Electron exist only inside other
  projects' folders on the machine, so none was run.
- Our own framework's app: the only one running on the machine was another agent's canvas, in use
  for its own measurements; it was not touched, and nothing was rebuilt.
- A synthetic drag out of Finder's list view selected every row instead of dragging the file (three
  of three); not understood, so the drag cases above are from the icon view.
- Whether controls that wait are drawn differently in an inactive window (the 2002 guidelines say
  they should look disabled): not compared.

**What this changes in the recommendation and the side answers (the trial agent's view; the choice
stays the owner's).** The side answers hold, and macOS now backs three of them exactly: scrolling
under the pointer without raising; close and minimize acting without bringing the window forward
(and zoom bringing it forward); Command-drag moving a window without raising or activating it. So
does the hover answer of section 7 (no tooltip in an inactive window, the window buttons' symbols
shown). The fourth differs in one point: macOS keeps a dragged-from window behind during the drag
but brings it forward at the drop; our answer (not at all) is stricter, and I would keep it, since
bringing the source forward at the drop leaves the drop target, where the person is looking, behind.
On the main choice, the trial removes one of option C's arguments: C matches Safari and Terminal,
but not the macOS most people know from Finder, Notes and System Settings, where lists select and
content buttons act on the first click. What those apps do is close to option D with two exclusions
dropped: everything acts except placing the caret, web content and the terminal, and a destructive
button. If the aim is "behave like the Mac", that variant of D is the one the trial supports, and it
is simpler than D as written (fewer exclusions, and our components would mark only text, web views
and destructive buttons). If the aim is "never lose a selection or a caret to a stray click", C
stays the better rule and departs from today's macOS on purpose. I would put that variant of D to
the owner next to C, and would no longer describe C as macOS's own behavior.

## 11. The build plan (D213)

The plan follows the owner's split: text and destructive buttons in the framework; web content and
terminals up to the apps, through the framework where it can be; the window's buttons, scrolling,
Command and drags in our compositor. It was written by the trial's agent from the code as read on
2026-12-21. Nothing was run for it, and the sizes are rough.

### How a control knows that its window was not active

One rule: **a press that arrives while the window is inactive is the activating press.** Its
motion and its release belong to it. The next press is an ordinary one. The rule lives in the
framework's core, at the place where a press is dispatched, so that no app writes it.

What reaches the framework today:
- **The window's state reaches the core only as a style flag.** `Host.window_inactive` is set from
  the windowing library's focus event and drives the `inactive:` variant. No press carries it, and
  no JavaScript sees it.
- **On our compositor, the flag is already wrong at the press.** The compositor activates the
  window (keyboard enter, then the `activated` configure) before it sends the press, so the window
  reads as active when the press arrives.
- **On macOS,** the windowing library accepts every first click, and nothing marks the one that
  activated the window.

So the framework cannot apply the rule until each platform gives it the activating press:
- **Our compositor (stage C1):** it sends the press, and its release, before it activates the
  window. A client reads its events in the order they were sent, so the press arrives while the
  window is still inactive. No new protocol is needed for the rule itself. Other compositors send
  the keyboard enter first; there our apps would act on every click. We only ship on ours.
- **macOS, for development builds (stage F1):** AppKit asks a view `acceptsFirstMouse(for:)` for a
  mouse down in a window that is not the key window. The windowing layer of our renderer's fork
  answers yes, as it does today, and marks the mouse down that follows as activating. Whether
  AppKit asks it for a Command-click is to be tried in the macOS test VM.

### Framework (kit)

**F1. The activating press in the core.** About two days.
- A press carries an `activating` mark into the core, from the order above on Linux and from the
  macOS patch.
- JavaScript sees it on press and track events (`isActivating`), for an app's own controls.
- Touches: the backend's view (`kit/crates/backend-rune/src/view.rs`), the core's press, the
  React package's event types, and a patch on the renderer's fork for macOS.
- Check: unit tests in the core (a press while inactive is marked; its motion and release too; the
  next press is not). On Linux the check needs the press to come before the focus event, as from
  our compositor; the behavior checks either run against our compositor, as the painter's check
  already does, or marks a press through a test hook in the backend.
- Waits on: C1 for Linux. Nothing for macOS.

**F2. Text waits.** About a day.
- In a text input, text area or selectable text, the activating press does not move the caret,
  does not change the selection, and does not move keyboard focus to the field. Focus goes back to
  what had it when the window was last active.
- **The odd case:** a press on an existing selection keeps it. macOS collapses it to a caret; we do
  not. If the press becomes a drag, it drags the selection, once the framework can drag text out.
- A double press counts on: the activating press is the first of its run, so a double press
  selects a word (and opens a folder in a list, as the Finder does). What macOS does with a double
  press in an inactive text view was not tried.
- Touches: the core's text editing (Rune's editor for each input, `host.rs`), and the focus move on
  a press.
- Check: a behavior check (a part `first-click` of `behaviour.sh`), with the window made
  inactive: a press in a field leaves the caret, the selection and the focused element as they
  were; a press on the selection keeps it.

**F3. A destructive button waits.** Half a day.
- A pressable control marked destructive (`isDestructive` on the pressable props, which menus'
  items already have) does not arm on the activating press. Every other control is unchanged: it
  acts.
- Touches: `kit/packages/components/src/pressable.ts` and the core's press for an element marked
  this way. T161 is reshaping the pressable props now, so this lands after it.
- Check: in the same part, a press on a plain button runs its `onPress`, a press on a
  destructive one does not, and a press on a list row selects it.

### Up to the apps, through the framework where it can be

**A1. Web content: the web view component.** Half a day.
- The page gets no event for the activating press: not the press, its motion or its release. This
  is in one place, the framework's web view (`kit/crates/web-cef/src/view.rs`, where pointer input
  is passed to the page), for every app that embeds a page.
- Check: a page with its own event log, as in the macOS trial; the activating press logs nothing,
  the next press logs a mousedown.
- Waits on: F1.

**A2. A terminal: its app's own rule.** One line in the app.
- A terminal built on the framework drops the activating press before it writes a mouse report:
  `if (press.isActivating) return`. The helper is F1's mark; nothing more is needed.
- A terminal of another toolkit (foot, Ghostty, a GTK terminal) gets every click; nothing can be
  done there.
- Waits on: F1 and a terminal app of ours.

### Compositor (ours)

**C1. The press first, the window forward at the release.** About two days.
- A press on an inactive window's surface is sent to the app before the window is activated.
- The window comes forward and is activated at the release.
- It comes forward at once if the app grabs a popup with that press's serial (a menu opened by the
  first click).
- It never comes forward if the app starts a drag with that serial: the source stays behind during
  the drag and at the drop. This is stricter than macOS, as decided.
- The title bar, the app's drag region and the Control-Command drag still raise at the press.
- Touches: `button_input` in `src/pointer.rs`, `focus_window` in `src/state.rs`, and the drag and popup-grab
  handlers.
- Check: new steps in `test/headless-check.py`. The probe client logs the press before its keyboard
  enter and its `activated` configure; a popup grab with the press serial is accepted and
  activates; a drag with the press serial leaves the source behind and inactive at the drop.
- Waits on: T263 and T120 landing, since both change `button_input` now.

**C2. Close and minimize act without raising or activating.** Half a day.
- A press on an inactive window's close or minimize button raises nothing. Close asks the app to
  close at the release; minimize minimizes. Zoom still brings the window forward.
- Touches: `frame_press` in `src/decorations.rs`.
- Check: a step that closes an inactive window and finds the stacking order and the focus as they
  were.
- Waits on: T120 (the frames). Minimize does nothing yet, so its half waits for minimize to exist.

**C3. Scrolling under the pointer.** Nothing to build: it is already so.
- Check: a step that scrolls over an inactive window, the window receives it, and nothing is raised
  or activated (if no step checks this today).

**C4. Command makes a click act without raising.** About a day.
- **Command is the logo key** (Super, `logo` in xkb's terms), as on a Mac keyboard.
- **Command alone, without Control,** at a press on an inactive window: the press goes to the app,
  and the window is neither raised nor activated. On the title bar or the app's drag region,
  Command-drag moves the window and leaves it behind.
- **Control and Command together** keep their meaning: the move or resize from anywhere
  (`window_modifiers`), and T263's way out of fullscreen, which starts from that chord and a drag.
  Both raise and activate at the press, as today. So the two do not overlap: one needs Control, the
  other must not have it.
- In an active window, Command-click still goes to the app as before (to extend a selection).
- Touches: `button_input` and `window_drag` in `src/pointer.rs`.
- Check: steps for a Command-press behind (delivered, nothing raised or activated), a Command-drag
  by the drag region (moved, still behind), and T263's existing steps unchanged.
- Waits on: C1.

**C5, later: Command's meaning for our apps behind a window.** About three days, both sides.
- Under C1's rule, our apps take a press while inactive for the activating press, so in our apps a
  Command-click behind waits. Other toolkits act on it.
- On Wayland an app gets the modifier keys only with the keyboard, which a window behind does not
  have. So the app cannot see Command at all (to extend a selection, or to open a link in a
  background tab).
- The fix is one event in a protocol of ours, sent before such a press: "this press is delivered
  behind, with these modifiers". The framework then lets it act, with Command's own meaning.
- Waits on: the framework speaking our compositor's protocols, the same channel that
  `rouge_window_shape_v1` needs (section 4).

### Other toolkits' apps

Every click acts; nothing to build. They see C1's new order (the press before the keyboard enter)
and the window coming forward at the release. One GTK app and one Chromium-based app are to be
checked once C1 is in an image: a button acts on the first click, and a menu opened by it works.

### Order

C1, then F1, F2, F3 and A1, which are what the owner chose. C2 and C4 can go beside them. C5 and
A2 come later. F1 alone, on macOS, does not wait on anything; it could be built and tried in the
macOS test VM first.
