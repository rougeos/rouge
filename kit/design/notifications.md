# Notifications and the notification center: research and candidates

Status: **decided** (2026-12-26). The design as the owner approved it is **section 15**: read that one to build on it. Banners at the top end under the status items; the notifications and the Control Center in one column on black beside the cropped desktop, opened by the clock; a notice's controls in its corners, under the pointer and with the keyboard; the standard motion, with a blur.

The sections before it are the research, the candidates and the steps of the round, as they were written (task T203, from 2026-12-18); where they differ from section 15, section 15 holds. How other systems show a notification when it arrives (the banner) and where they keep the ones not yet acted on (the center); what each gets right and wrong; the candidates built in the canvas under Prototypes / Desktop; a recommendation and the questions proposed for the owner.

The canvas entries (file `kit/apps/prototypes/desktop/notifications.canvas.tsx`):

- **Desktop: notifications (compare)**, live over the desktop prototype. Knobs choose the banner's place (A, B, C), the center (A, B, C), the close control (under the pointer, or always) and the time (4, 6 or 10 s). Buttons post each kind of notice. "Super+N" stands in for the desktop key that reaches a banner. The clock opens and closes the center.
- **Desktop: notification banners, every kind (compare)**: each kind of banner side by side.
- **Desktop: notification banners, three at once in A, B and C (compare)**.
- **Desktop: notification center A, every case (compare)**: a few notices with groups closed, a group open, many (the list scrolls), and empty with Do Not Disturb on.
- **Desktop: notification center B and C (compare)**: B on the desktop's wallpaper, and C beside it on the canvas's own ground. (The picture checks read a slider's track against the entry's background, so C's sliders cannot be measured on the wallpaper.)

The approved design's entries (`notificationsOnBlack.canvas.tsx`, `controlCenter.canvas.tsx`): **Desktop: notifications and controls on black**, live, and its cases in stills; **Desktop: Control Center**, live, with its tiles' states and its menus open.

The components are `notificationCard.tsx` (one notice, as a banner or as a row of the center) and `notificationCenter.tsx`, with the made-up notices in `notifications.ts`. The behaviour check is `notification_checks` in `kit/apps/prototypes/test/behaviour.py`.

## 1. Principles this design is held to

Two principles of this desktop decide more here than anywhere else:

1. **An app never runs or listens unseen** (D85, D173). A notification is an app speaking. So the desktop always shows which app sent it: the app's name and icon are drawn by the desktop, not by the app, on every banner and every row. An app cannot draw its own banner. An app with no window that wants to notify must hold its status icon (D173 answer 5), so a notice never comes from nowhere.
2. **The desktop's own pieces take priority over an app.** A notification can never cover or imitate the system's own indicators, and an app cannot keep a banner on screen forever. In practice:
   - Banners are placed so that they never cover the menu bar, its status items or its capture indicator (D87). They sit 8 pt under the bar.
   - A banner is drawn under the system change overlay (T194) and under any system dialog. When the two would meet, the overlay wins (section 6).
   - Only the desktop's own notices may be **critical** (a battery about to run out, a full disk, a failed update). An app that asks for critical urgency (the freedesktop interface lets it) is shown as normal. Only critical notices stay until answered and show through Do Not Disturb. Whether an alarm or a call app may earn that right is an open question (section 8).
   - An app's banner leaves after its time. An app may ask for a longer time; the desktop caps it at the user's setting. "Resident" or "never expires" requests are honored only in the center, not on screen.
   - A banner's look is fixed by the desktop: an app sets the text, a picture and up to three actions, never the colors or the shape. So no banner can pass for a system dialog, a permission prompt or the capture indicator.

The owner's rules that apply:

- **An entrance and an exit on the standard motion** (D229): Appear, with a blur (section 15). The first candidates had none (D70), and those entries still have none.
- **Hover is a general principle, not an absolute rule** (owner, 2026-12-18, a refinement of D62 recorded in T203: "No-hover is not a 100% rule. More of a general design principle. Notifications are not "normal" UI anyway."). So hover is used where it is the better design, and named each time (section 5). Whatever hover reveals is also reachable by the keyboard and without a pointer.
- A pressed state is not animated. Focus rings show only from the keyboard. Every control is the library's (`Button`, `IconButton`, `Switch`, `Slider`, `TextInput`, `SegmentedControl`).

What a notification shows on the lock screen is a question for the list, not designed here.

## 2. What the others do

Sources are listed at the end. A "measured" number was read from code or documentation. "About" means read from descriptions and not checked on a machine. The project's macOS test machine was not opened for this.

### 2.1 macOS

- **Where:** at the top end of the screen, under the menu bar and the status items. Banners have been there since Mountain Lion (2012). Banners are about as wide as a widget (about 340 to 360 pt; not measured).
- **What it holds:** the app's icon large at the start, or the sender's picture badged with the app's icon for communication. A title (the app's name when none is given), a subtitle, and the body cut to a few lines. A picture as an attachment.
- **How long:** two styles, chosen per app by the user. A **banner** leaves after about five seconds (no setting in current versions; older versions read a hidden setting). An **alert** stays until answered.
- **Actions:** up to four buttons in the detail view (Apple's guidelines). On a banner, the actions and the close control show **under the pointer**: a close "x" at the corner, and "Options" when there are several actions. Communication apps can offer inline reply. A press on the banner opens the app.
- **Several at once:** banners arrive one after another, newest on top. In the center, notifications from one app are **stacked** into a pile that fans out on a press.
- **Swipe:** a two-finger swipe toward the screen's end sends a banner to the center.
- **Critical:** Time Sensitive and Critical interruption levels (iOS-derived). Time Sensitive breaks through Focus; Critical (special permission from Apple) breaks through even silent mode.
- **The center:** opened by a press on the date and time in the menu bar, or a two-finger swipe from the trackpad's right edge. A floating column at the screen's end, notifications above widgets. Each group or notification has a clear "x" under the pointer, and "Clear All" sits on the group's header.
- **Do not disturb:** Focus modes (Do Not Disturb, Sleep, Work and custom ones), each with allowed apps and people, schedules and "for 1 hour" or "until this evening". The bar shows the Focus glyph. Notices held by Focus are delivered silently to the center, and a summary can be scheduled.
- **Right:** a quiet place that never covers the app's own content in the middle; grouping by app; inline reply.
- **Wrong:** the close control and the actions are hidden until the pointer finds them. The duration cannot be set. The stacks hide all but one notice and need a press to read the rest. The center mixes notifications with widgets.

### 2.2 GNOME (gnome-shell 40 and later)

- **Where:** centered at the top of the primary monitor, under the panel (measured in `js/ui/messageTray.js`: the banner is placed at the top of the work area, aligned to the center).
- **What it holds:** the app's icon, the title and body, actions as buttons, and inline reply for apps that support it. A press opens the app.
- **How long:** **4 s** (`NOTIFICATION_TIMEOUT = 4000`, measured). The banner waits while the pointer is over it and leaves 200 ms after the pointer goes (600 ms if the banner appeared under the pointer). The duration cannot be set.
- **Several at once:** **one banner at a time**. The others wait in a queue of at most three; when the queue is full, a normal notice goes to the center with no banner (`MAX_NOTIFICATIONS_IN_QUEUE = 3`). At most ten are kept per app.
- **Critical:** never times out, shows in full screen and when the user is busy, jumps the queue and is shown expanded. It still respects the session's "no notifications" state.
- **The center:** a press on the clock (in the middle of the top bar) opens a panel under it: the notification list on one side and a month calendar with the day's events and world clocks on the other. "Do Not Disturb" switch and "Clear" at the bottom of the list. Super+V opens it; Super+N focuses the current banner.
- **Do not disturb:** a switch; banners are not shown (critical ones are) and notices go to the list.
- **Right:** one predictable place in the middle, under the clock that opens the list. A clear critical rule. A key to reach the banner.
- **Wrong:** 4 s is short for two lines and a decision. One banner at a time, so a burst queues up and arrives late. The middle of the screen is where the user's work is.

### 2.3 Windows 11

- **Where:** a "toast" at the **bottom end** of the screen, above the taskbar's clock, about 360 to 400 px wide (from descriptions; not measured).
- **What it holds:** the app's icon and name, a title, body, an optional hero or inline image, and up to five buttons, inputs and selection boxes (the toast schema). A press opens the app.
- **How long:** **5 s by default**, settable from 5 s to 5 minutes in Settings > Accessibility > Visual effects ("Dismiss notifications after this amount of time"). The "reminder", "alarm" and "incoming call" scenarios stay until answered. The close "x" shows under the pointer, and a swipe to the end dismisses.
- **Several at once:** up to three toasts, **listed**, each whole, the newest at the bottom.
- **Critical:** "Important" and "urgent" priorities break through Do Not Disturb if the user allowed it per app.
- **The center:** a press on the clock (or Win+N) opens a panel at the bottom end, the height of the screen: the notifications grouped by app above a month calendar with a focus timer. Quick Settings (network, sound, battery) is a separate panel.
- **Do not disturb:** a bell in the center, with schedules and priority rules.
- **Right:** the time can be set for accessibility. Toasts are listed, not stacked. The center is reached by a key.
- **Wrong:** the bottom end is far from the eye on a large screen and fights the taskbar. Rich layouts make every app's toast look different. Toasts slide in.

### 2.4 KDE Plasma 6

- **Where:** by default near the system tray (bottom end, as the panel is at the bottom); the user can choose any corner or a place near the tray icon.
- **How long:** **5 s** by default (the source's default for a notice without a time), settable from 1 to 120 s. A progress bar along the popup shows the time left. Critical notices stay until the app withdraws them.
- **Several at once:** popups listed one above another.
- **The center:** the bell in the tray opens a panel with the history grouped by app, job progress (copies, downloads) and Do Not Disturb with durations.
- **Do not disturb:** hides popups; "Show critical notifications" lets critical ones through, and full screen apps can trigger it automatically.
- **Right:** everything can be set; job progress in the same place; the time left is visible.
- **Wrong:** the many settings and the timer bar are noise; a popup's place depends on the panel's.

### 2.5 iOS and iPadOS

- **Where:** a banner at the top of the screen, over the status bar's area.
- **How long:** "temporary" (about 5 s) or "persistent" (stays until swiped), per app.
- **The lock screen:** notifications in a stack at the bottom, grouped by app. A **scheduled summary** delivers non-urgent notices a few times a day.
- **Focus modes:** as on macOS, shared across devices; Time Sensitive and Critical levels break through.
- **Swipe:** up to dismiss; down to expand and reach the actions; a long press shows the actions.
- **Right:** the user decides per app between temporary and persistent. Summaries cut noise without losing anything.
- **Wrong:** stacks hide most notices. Settings are spread across Focus, Notifications and each app.

### 2.6 Android

- **Where:** a heads-up notification floats at the top for about **5 s** (the system's default decay is 5000 ms in builds read; vendors change it). The notice also stays in the shade.
- **What it holds:** small icon, app name, time, title, text, big picture or big text styles, up to three actions, **inline reply** with suggested replies, and a progress bar.
- **Channels:** each app declares channels (for example "Messages" and "Promotions"), and the user sets each channel's importance (urgent with sound and heads-up, high, medium silent, low minimized). Only urgent channels get heads-up.
- **Grouping:** notices of an app are bundled into a group with a summary, expanded with a press. Conversations are ranked above alerts, then silent notices.
- **The shade:** pulled down from the top. Each notice is swiped away; "Clear all" at the end. Snooze is a swipe partway.
- **Do not disturb:** priority people and apps, schedules; alarms always through.
- **Right:** channels give the user control by kind, not only by app. Inline reply. The order of the shade.
- **Wrong:** the shade grows long; heads-up appear over what the user is doing; many gestures to learn.

### 2.7 Others worth a line

- **elementary OS:** banners at the top end, the center opened from an indicator, Do Not Disturb with a schedule; very close to macOS's model, simpler.
- **ChromeOS:** pop-ups at the bottom end above the shelf; the center is part of Quick Settings, one panel with the controls on top and notifications under them (the model of our candidate C).
- **The freedesktop notification interface** (`org.freedesktop.Notifications`, the one our shell will serve, as spec 03 and T193's section 4.7 say): `Notify` with an app name, an icon, a summary, a body (a small markup subset), actions as pairs of key and label (the key `default` for a press on the notice), hints (urgency low, normal or critical; category; an image; `resident`; `transient`) and a time (-1 for the server's choice, 0 for never). `CloseNotification`, and the signals `ActionInvoked`, `NotificationClosed` (with the reason) and `ActivationToken`. Some servers add inline reply as an extension. (This paragraph is from knowledge of the specification, not read again for this document.) The portal's interface (`org.freedesktop.portal.Notification`) adds buttons and a priority (low, normal, high, urgent), and is how sandboxed apps notify.

### 2.8 The numbers side by side

| | Banner place | Time | At once | Close | Critical |
| --- | --- | --- | --- | --- | --- |
| macOS | top end | about 5 s, no setting; or alert, stays | one after another | under the pointer | Time Sensitive, Critical (permission) |
| GNOME | top middle | 4 s, waits under the pointer | one, queue of 3 | in the banner | never times out |
| Windows 11 | bottom end | 5 s, 5 s to 5 min setting | 3, listed | under the pointer | important, urgent (allowed per app) |
| KDE Plasma | near the tray (any corner) | 5 s, 1 to 120 s | listed | always | stays until withdrawn |
| iOS | top | about 5 s, or persistent | one | swipe | Time Sensitive, Critical |
| Android | top | 5 s (default decay) | one heads-up | swipe | urgent channel; alarms |

## 3. The candidates

### 3.1 The card, in every candidate

One card for every banner and every row of the center:

- **Size and material:** 360 pt wide (macOS's and Windows's width, which fits two lines of 13 pt text at about 45 characters, enough for a message), radius 16, on the material (`bg-material` over `backdrop-material`, a line-1 hairline, the menu shadow). In the center, a row is the panel's width on fill-1 with a line-0 hairline and no shadow.
- **Contents, from the top:** a 32 pt tile with the app's icon at the start (the app's color, drawn by the desktop; a red tile and a battery for a critical notice); the app's name and the time on one line (13 pt secondary and tertiary); the title (13 pt semibold, one line); the body (13 pt, **two lines in a banner, four in the center**, cut with an ellipsis; the whole text is in the app); a 48 pt picture at the end when there is one; and the actions as small buttons under the text, aligned with it.
- **Actions:** at most three, always visible as buttons (macOS hides them under the pointer; a button that cannot be seen cannot be considered). A press on the card's text opens the notice in its app. **Reply** opens a field in the card (Return sends, Escape cancels); this is the one case where the focus moves into a banner, because the user asked for it.
- **Critical:** a red tile, the title in the danger ink, the card's edge in the danger color; no time limit; shown through Do Not Disturb; an assertive alert for assistive technology. Only the desktop's own notices.
- **The close control:** a small round "x" at the top end of the card. Two choices are built (the "Close" knob): shown **only under the pointer and while the keyboard is in the card** (proposed, as macOS and Windows: the card stays quiet, and the control is there when the pointer reaches for it), or **always**. In a banner it closes the banner and the notice stays in the center. In the center it clears the notice.

### 3.2 Banners: A, B and C

- **A, top end, as macOS (recommended).** 8 pt under the menu bar and from the screen's end, under the status items and the clock that open the center. Up to three, the newest on top.
- **B, top middle, as GNOME.** Centered under the menu bar. Up to three, the newest on top. It fits a bar with the clock in the middle; ours has it at the end, so B places the banner away from the place the center opens from (unless the center is B as well).
- **C, bottom end, as Windows and KDE's default.** 8 pt above the screen's bottom edge, at the end, clear of the dock (which is centered). Up to three, the newest at the bottom, growing upward. It is shown because two of the six systems use it, and because it keeps the top of the screen, where an app's toolbar and tabs are, free. On a large screen it is far from the eye, and it lies on the windows' bottom edges and status bars.

**Several at once: listed, not stacked.** Three banners are drawn one under another, each whole, each with its own time. A fourth sends the oldest to the center at once. A pile, as macOS's center or iOS's lock screen, hides all but one and needs a press (or the pointer) to fan it out: a banner is meant to be read at a glance. GNOME's single banner with a queue makes a burst arrive late; Windows lists three, as here.

**How long: 6 s, then the center.** The others use 4 to 5 s (section 2.8). 6 s is proposed: the card holds two lines and up to three actions, and the user may need to finish a word before looking. The banner **waits while the pointer is over it**, as GNOME and KDE do, and its 6 s start again when the pointer leaves. A setting from 6 s to 2 minutes is proposed for accessibility, as Windows's. A critical banner stays until answered. The knob shows 4, 6 and 10 s.

**No banner while the center is open:** a notice that arrives then goes straight into the list (macOS does the same). **Full screen:** banners are shown over a full screen app unless it is a video or a game the user has marked (later; as KDE's automatic Do Not Disturb).

### 3.3 The center: A, B and C

All three open from the **clock** in the menu bar (T193 puts notifications under the clock, as macOS, Windows and GNOME all do), close by a second press on the clock, by Escape or by a press outside, and appear and go in one frame. In all three:

- **Notices are grouped by app, newest group first.** A group of two or more shows its newest notice, and its header shows the app's name, a "2 more" button and a clear control ("x" for the group). "2 more" opens the group (all its notices, newest first) and becomes "Show Less". A single notice from an app has no header. Groups are listed, not stacked, for the same reason as banners.
- **Clearing:** one notice by its close control (or Delete when its text has the focus); a group by its header's "x"; everything by **Clear All** at the top. Clearing has no undo in this prototype; an undo for Clear All is in the questions of section 8.
- **Do Not Disturb** is a switch at the bottom (in C, among the controls), with "Notification Settings…" beside it. While it is on, the bar shows `bellOff` before the clock, banners are not shown (critical ones are), notices go to the list.
- **Empty:** "No Notifications" in the middle of the list; Clear All is not shown.
- **Many:** the list scrolls under the heading, with the theme's overlay scroll bar; the heading and the footer stay.

The three:

- **A, side panel, as macOS, Windows and KDE (recommended).** 384 pt wide, 8 pt under the bar and from the screen's end, down to 8 pt above the screen's bottom edge, floating (radius 18) on the popup material. The list alone.
- **B, middle panel with the month, as GNOME.** 744 pt wide, 560 tall, centered under the bar: the list (420 pt) beside the full date, a month grid with today marked, arrows for the month, and today's events from the Calendar app (D92). It is the content T193 lists for the clock's panel (section 4.7 there). Under our clock at the end, the same content would sit at the end instead of the middle.
- **C, side panel with the quick controls.** A, with T193's gathered controls above the list: Wi-Fi, Bluetooth, Do Not Disturb (switches), sound and display (sliders). Worth considering only if the owner picks a gathered panel in T193's question (its options 2 or 3), so that one panel holds both, as ChromeOS does.

## 4. Assistive technology and the keyboard

- **A banner is announced when it appears:** a polite live region (`role="status"`) named by its app and title ("Messages: Ana Lima"); a critical one an assertive one (`role="alert"`, "System: Battery low"). Its body is read as its content.
- **It never takes the focus when it arrives.** The focus stays where the user is typing (checked: `notify.arrives-without-focus`).
- **Reaching a banner from the keyboard: one desktop key, proposed Super+N.** It moves the focus to the newest banner's text (a button named "Open Messages: Ana Lima"). From there, Tab walks the banner's actions and its close control (shown while the keyboard is in the card), Return or Space opens it, Escape or Delete closes it, and Tab goes on to the next banner. When no banner is shown, the same key opens the center. GNOME uses Super+N for the banner and Super+V for the list; Windows uses Win+N for the center; macOS has no key by default. On leaving, the focus goes back to the window that had it. In the canvas, the "Super+N" button stands in for the key (a canvas entry cannot hold a desktop key).
- **The center from the keyboard:** the clock is an item of the menu bar like any other (T193's rule 6: a key to the bar, then the arrows). Return or Space opens the center with the focus on its first control. Tab and Shift-Tab walk it and stay inside. Escape closes it and gives the focus back to the clock. It is a dialog named "Notification Center" holding a **list** named "Notifications", each notice a list item named by its app and title, each group a group named "Messages, 3 notifications".
- **Every action is a button with its label as its name;** the close control is named "Close Ana Lima" in a banner and "Clear Design review" in the center; the group's "Clear Messages notifications".

## 5. Each use of hover, and why

1. **The close control shows under the pointer** (the default of the "Close" knob). Why: a control on every card, always shown, is noise on something meant to be read at a glance; the pointer that reaches for a card is the moment it is wanted, as on macOS and Windows. Without a pointer: it shows while the keyboard is in the card, and Escape or Delete does the same. The knob shows "Always" for comparison.
2. **A banner waits while the pointer is over it**, and its time starts again when the pointer leaves. Why: a banner must not vanish from under the pointer while the user is reading or about to press it (GNOME and KDE do the same). Without a pointer: the keyboard's focus in a banner holds it the same way (proposed; the prototype holds it for the pointer only), and the time can be set longer.

Nothing else changes on hover: no highlight of the card, no actions revealed, no growth.

## 6. Where banners sit beside the system change overlay (T194) and the status items (T193)

The overlay's candidates in T194: **A**, the pill at the top end under the menu bar; **B**, the pill centered above the dock; **C**, the classic square, centered low; **D**, a capsule in the menu bar.

| | Banner A, top end | Banner B, top middle | Banner C, bottom end |
| --- | --- | --- | --- |
| Overlay A (top end pill) | **Same place.** The overlay wins: banners move down by the pill's height and its gap (52 pt) while it shows, then back. Better avoided. | Apart | Apart |
| Overlay B (pill above the dock) | Apart (recommended pair) | Apart | Apart (the pill is centered, C is at the end) |
| Overlay C (square, center low) | Apart | Apart | Apart |
| Overlay D (in the menu bar) | Apart | Apart | Apart |

The rule in every case: **the overlay is the desktop's own and is drawn above banners and the center**, so a banner never covers it. With banner A, the overlay A position is the only clash; T194's recommendation (B) keeps them apart.

With **T193's status items**: in its recommended model (one menu per item, the clock's panel holding the calendar, notifications and Do Not Disturb), the center opens from the clock. Candidate A is that panel with the list only; the month and today's events of B would go at its top (not built) or stay in B's middle panel. In the gathered models (T193's options 2 and 3), candidate C joins the controls and the list in one panel. In every model, banner A sits under the status items, which tell what the banner is about to change (a new network, a sound device), and the center opens from the clock right above it.

## 7. Recommendation

**Banner A and center A, as macOS, with Windows's list of three and GNOME's pause under the pointer:** banners at the top end under the menu bar, 360 pt, up to three listed, 6 s (settable), waiting under the pointer; the close control under the pointer and with the keyboard; actions always visible; the center a side panel the height of the screen from the clock, grouped by app, with Clear for one, a group and all, and Do Not Disturb. Reasons:

- It follows the classic macOS interface (D63) where macOS is right: one quiet corner, near the clock that opens the list, never over the user's work in the middle.
- Banner and center are in the same place, so a banner that leaves visibly goes where it is kept.
- It sits apart from the overlay's recommended place (T194's B) and keeps the desktop's indicators uncovered.
- It needs only the library's controls plus the two components built here; the center fits T193's recommended model and its gathered alternative (C).

The month and today's events, which T193 puts under the clock, would join A at its top. That is the one change from what is built, and the second question asks it.

## 8. Questions for the owner (proposed; the kit coordinator sends them)

> **1. Where should notifications appear, and where are they kept?** The canvas entry is "Desktop: notifications (compare)"; the research is kit/design/notifications.md. In every option a banner never takes the keyboard focus, never covers the menu bar's indicators, and leaves after its time unless it is the system's own critical notice (low battery).
>
> 1. **Top end, as macOS (recommended):** banners under the status items, up to three listed; the clock opens a side panel with the notifications grouped by app and Do Not Disturb.
> 2. **Top end, and the clock's panel also holds the calendar:** as 1, with the month and today's events at the top of the side panel.
> 3. **Middle, as GNOME:** banners under the middle of the menu bar; the clock opens a panel under the middle with the notifications beside the month and today's events.
> 4. **Bottom end, as Windows:** banners at the bottom end, growing upward; the center as in 1.

> **2. The banner's close control and its time.**
>
> 1. **Close shows under the pointer and with the keyboard; the banner waits while the pointer is over it; 6 s otherwise, settable (recommended).**
> 2. **Close always visible**, the banner waits under the pointer, 6 s.
> 3. **Close always visible, nothing on hover**, 8 s and settable.

Smaller questions, for the list rather than the inbox:

- May an alarm or a call app (not the desktop) earn critical urgency, with a permission the user grants?
- An undo for Clear All (a "Cleared, Undo" line for a few seconds), or none, as macOS?
- Per-app "channels", as Android, or per-app settings only, as macOS?
- Do Not Disturb's durations and named Focus modes (T193 proposes Do Not Disturb alone first).
- What a notification shows on the lock screen.

## 9. What is missing from kit, and from the base system

- **Kit:** M6 of T193 (notifications) is now prototyped in `apps/prototypes/desktop`; moving it to the library waits for the owner's choice. A month grid (T193's M5) is drawn as plain text in candidate B. A **swipe to dismiss** (macOS, Windows, iOS, Android) is not built: it needs a horizontal drag on the card that ends in a dismissal (the drag primitive exists; to do with the choice). **There is no image element** (the renderer has none yet), so a notice's picture is drawn as one of the Materials posters.
- **Icons:** our set has no "battery critical" glyph distinct from `batteryLow` (used), and no app icons: each app's tile is a color with a generic glyph (`messageCircle`, `calendar`, `download`, `image`, `mail`, `refreshCw`). Real app icons come with the apps.
- **The desktop key:** Super+N must reach the shell from any app, as the volume keys of T194 do.
- **Base system (for the OS coordinator):** nothing new beyond T193's section 4.7. The shell serves `org.freedesktop.Notifications` and the portal's notification backend; notification settings live in `~/config` with the app's other settings (spec 04, section 7); the battery and disk notices need UPower and the disk's levels (T193's sections 4.3 and 4.14).

## 10. Not checked

- macOS's banner width and its exact time were not measured (the macOS test machine was not opened for this). Windows's toast width is from descriptions. Android's 5 s is a default read in builds that vendors change.
- In the prototype, an app's Tab can reach a banner's buttons, because the whole desktop is one window. In the shell, a banner is a surface of its own that an app's Tab never reaches; only the desktop key moves the focus there.
- The keyboard's focus in a banner does not hold its time in the prototype (only the pointer does).

## 11. A second direction: notifications and controls on black (T225)

Status: **chosen by the owner on 2026-12-21** (section 13 says what changed after the answer; this section is the direction as first built, task T225, written 2026-12-18). After seeing the candidates above, the owner asked to try another direction: "If we look at the desktop option where the space UNDER the menu bar is rounded, with the menu bar itself black, we can try something in the same direction: The control center + notification center would be to the right, and would open by having the rounded area be cropped to the left. It wouldn't move the windows, it would crop instead. And the notification center/control center would be on the back space to the right." "Back space" is read as "black space".

### What it is

The starting point is T133's desktop with the black menu bar: a black band edge to edge at the top, and the desktop under it in an area of its own with rounded corners (`screen-corners.ts`, bar fit `black`). Opening the panel makes that rounded area narrower from its end: the end edge, with its two rounded corners, moves in by the panel's width. Nothing inside the area moves: the wallpaper, the windows and the dock stay exactly where they were and are clipped by the new edge. The black that appears at the end is one with the bar (an L of black), and on it, under the bar's status items and clock, sits one column: the quick controls (T193's) and the notifications (T203's), each a card. Closing gives the area its full width back.

The canvas entries (file `kit/apps/prototypes/desktop/notificationsOnBlack.canvas.tsx`), all at 1440 by 900 unless said, with Messages in front, reaching under the crop, so a window is seen cropped, not moved (on the 1280 screen, Files alone):

- **Desktop: notifications and controls on black (compare)**, live, with a switch for each open choice and buttons that post notices.
- **…, closed, a banner in the area (compare)**: the full rounded area and one banner (T203's A).
- **…, open with a few (compare)**: 360 pt, controls first.
- **…, open with many (compare)**: groups open; the controls stay, the notices scroll in their own card.
- **…, notifications first, Do Not Disturb (compare)**.
- **…, a 1280 by 800 screen (compare)**: with a 400 pt column, nearly a third of the width.
- **…, square screen corners (compare)**.
- **…, banners in a bay (compare)**: the alternative place for banners described below.

How it is built: the desktop takes an optional `crop` (`desktop.tsx`; without it nothing changes, and every earlier entry's pictures were compared before and after and are identical). The rounded area gets an end margin of the crop's width and its two end corners their own radius; its contents are held at the screen's full width, so the margin clips them instead of moving them. The column is `NotificationCenter` with the design `column`: no material, two cards on black. The slide, when chosen, is the renderer's own spring on the area's layout, not a script that steps a value; the contents keep their width during it, so the windows do not move while the edge does.

### How it differs from the side panel over the desktop (A, section 3)

- **Nothing is covered.** The side panel floats over the wallpaper and the windows at the screen's end and hides what is under it. Here what would be under it is clipped, and the edge says plainly that the desktop is still there, just narrower.
- **No material.** The side panel is the popup material (a blur of what is behind it, a hairline, a shadow). Here the column is on black, so it has no blur and no shadow, and the cards need no edge to stand out. This also costs nothing to draw.
- **The bar and the column are one piece.** The black of the bar continues down the side, so the clock and the status items are visibly the top of the column they open.
- **It is not an overlay.** The side panel is modal: a press outside it closes it and goes nowhere. Here a press on a window's visible part goes to the window and leaves the column open; a press on the desktop's background closes it; Escape inside it closes it. The column is a place on the screen, like the bar, while it is open.

### What the others do that is close

From memory, not rechecked for this section: OS X 10.8 and 10.9 opened Notification Center by sliding the whole desktop, menu bar and windows included, to the start, uncovering the list on a textured ground underneath. That is the closest: a panel under the desktop rather than over it. It moved everything; this moves nothing but an edge. iPadOS's Stage Manager and Android's split screen shrink windows to make room; that is resizing, which the owner ruled out. We know of no system that crops the desktop in place.

### Built, and what is the owner's to judge

Each is a switch in the live entry.

- **Order: controls first (proposed) or notifications first.** Controls first: the controls keep a fixed place under the status items that open them, whatever the notices do; the notices fill the rest and scroll in their own card. Notifications first puts the newest notice nearest the bar, as T203's banners, but moves the controls down as the list grows, unless the list has a fixed height.
- **What scrolls with many notices:** the notices' card alone (built). Scrolling the whole column would send the controls away with the list.
- **Motion: none (our rule, D70) or a slide of 0.22 s.** The owner's words ("open by having the rounded area be cropped") read as motion, and here motion carries meaning: it shows that the desktop did not go anywhere, it was cropped. Proposed: the slide, short and without bounce, as the one exception, with none when the user asks for reduced motion. The live entry shows both; the still pictures show none.
- **Width: 320, 360 (proposed) or 400 pt.** 360 is T203's banner width, so a card in the column and a banner are the same width.
- **The cropped edge's corners:** as the other corners (proposed: 16 pt, so the area keeps one shape), larger (32 pt), or square.
- **The dock: stays (proposed, and what the owner's words imply for the windows), clipped if it reaches; or centers itself in what remains.** At 1440 with 360 the dock does not reach the crop; on a narrow screen with many apps it would.
- **Screen corners:** rounded or square, as T133.

### Appearance and contrast

The black (the bar and the column's ground) is the same in the light and the dark appearance. The two cards follow the appearance: white (surface-1) in light, dark gray (surface-2) in dark, each with a hairline, and every text and control in them is the library's on its usual ground, so their contrast is that of every other panel. Nothing in the column draws text straight on the black except the bar's items, which T133 already measured. In the dark appearance the cards stand off the black by their gray and the hairline; this is the weaker of the two and is a thing to look at in the pictures.

### Banners in this design

The owner did not say. Built:

- **A, in the area (default):** T203's banner at the area's top end, over the wallpaper. It does not crop anything: a banner is brief and should not move an edge for six seconds.
- **On black, a bay from the bar:** the black at the bar's end grows down into a small bay with a rounded inner corner that holds the banners on black, as if the column had begun to open. It ties the banner to where it will be kept, but it covers the area's top end corner and part of what is under it, which a banner over the wallpaper also does, with less weight. Proposed: A.

### Questions for the owner (proposed; the kit coordinator sends them)

> **Notifications and controls on black: which details?** The canvas entry is "Desktop: notifications and controls on black (compare)"; section 11 of kit/design/notifications.md has the reasons.
>
> 1. **As built (recommended):** controls first, the notices scrolling in their own card; 360 pt; the edge's corners as the screen's; the dock stays; the edge slides in 0.22 s (none with reduced motion); banners in the area (A).
> 2. **As 1, without motion:** the edge jumps.
> 3. **As 1, notifications first.**
> 4. **As 1, banners in a bay on black.**

And against T203: **this direction or the side panel over the desktop (A)?** If this one, T203's center candidates are set aside; the cards and the banners carry over.

### Not checked

- The slide was not watched running: the canvas pictures are still, and no frame-by-frame capture was made. That the windows do not move during it follows from how it is built (the contents hold the screen's width), not from a recording.
- On a 1280 screen the column keeps its width, so the area keeps 880 pt (with 400) and a window placed for 1440 is partly hidden (the entry shows Files alone: Messages, placed for 1440, would reach past a 1280 screen); whether the column should be narrower there is open.
- The desktop key (Super+N) is a button in the live entry, as in T203.

## 12. The overlay that comes out of the black bar (T226)

The owner, 2026-12-18, after the desktop with a black menu bar and the desktop in a rounded area under it (T133): "could we try the sound overlay be a rounded pill that is centered on screen and 'comes out' of the black area with a sort of fluid animation (a little like what Apple does with liquid glass, but black instead) where it looks like the two shapes start merged, but then separate in a way that reminds of a liquid."

In the canvas: "Desktop: overlay from the black bar (compare)" (live, with knobs and a hold slider) and "Desktop: overlay from the black bar, the motion in stills (compare)".

**What it is.** T194's pill (232 by 44, an 18 pt icon and a 170 by 4 pt level), black, centered across the screen, its top 8 pt under the 28 pt bar, its ends the continuous curve of a full rounding (`corner-continuous`, a superellipse). The pill and the bar are one material, the bar's own black. It comes out in 0.4 s on a quartic ease-out, whose speed and acceleration both fade to nothing at the end, so it slows into its place with no settle, overshoot or step: at first it is a bulge of the bar; as it comes down a neck forms at the middle, its middle thinning slowly and then faster and faster (as the time left to the break to the power 2/3, the way a liquid neck pinches under surface tension), and it breaks at 60% of the time, pinched like an hourglass; the two cones left by the break are drawn back before the end. It goes back in 0.32 s on an ease-in-out: the content fades (0.1 s) as the pill rises, the two reach for each other at the middle and join, the bridge widening fast (as two drops that meet), and the pill is drawn in; the bar's edge swells a little where it went in and eases flat.

The first version (2026-12-19) came out in 0.72 s, the pill carried 14 pt past its place by the neck and springing back beyond it, the bar's edge ringing; the content appeared in place when the neck broke. The owner, 2026-12-21: "Animation needs to be faster, with less bounce, and a smooth end. We also need the content to move with the pill (it can start appearing earlier). Also: the pill shape should use curvature continuity." The durations, the stretch (none) and when the content appears are proposals, each on a knob of the live entry.

**How it is drawn.** The pill is an ordinary element: black, `rounded-full corner-continuous`, clipping its content. The framework's `liquid` scene (`kit/docs/scenes.md`) moves it, publishing its offset each frame as a shared value the pill follows with a `bind`, and draws by our own GPU code what lies around it: a distance field of the bar's edge, the pill (where the frame draws it, with the same superellipse ends) and the neck, the neck flared into each by a smooth minimum, the bar and the pill meeting each other only through a narrow fillet; antialiased from the distance. Once the neck is gone the outline is the pill's own, so its ends are continuous-curvature at rest and in motion, with no change of curve as it settles. The motion is worked out from the time alone, so the interface does no work per frame and any moment can be drawn on its own. Only what lies below the bar's edge is drawn; the bar and its items are the interface's.

**The content.** The icon and the level are ordinary elements, white on the black, inside the pill: they travel with it and are clipped by its shape and by the bar's edge, so nothing of them shows outside the black. They start to fade in (100 ms) at 15% of the way out, while the pill is still leaving the bar, and on the way back fade out as the pill rises, gone before it meets the bar. They never stretch: the pill's shape does not.

**What does not change from T194.** It stays 1.5 s after the last change (and at least 1 s once at rest); a change while it is out updates it in place, with no new motion; it is a status named with the whole change ("Volume, 56%"); it never takes the focus or a press; nothing in it changes on hover. With reduced motion, or without a GPU, it is simply there, a plain black pill in the same place.

**A named exception.** The motion is an exception to "no entrance animation by default" (README), because the owner asked for it and because it says that the bar and the overlay are one thing outside the desktop.

**Questions for the owner (proposed).**

1. The motion: (a) as drawn, with the stretch and the springing back; (b) the same without the stretch, the pill going straight to its place as the neck breaks; (c) a shorter one (0.45 s out), for an overlay that is seen many times a day.
2. Where the pill rests: (a) 8 pt under the bar (as T194's A); (b) further down (16 to 20 pt), for a longer neck and a clearer separation; (c) touching the bar, never quite separating (the neck stays as a thin waist).
3. Whether other transient things leave the bar the same way: (a) the overlay only; (b) also notification banners (T203, T225), coming out of the bar at the top end; (c) also the bar's menus and the clock's panel.
4. The way back: (a) as drawn, back into the bar; (b) a plain fade, keeping the liquid for the entrance only.
5. Its size on the black: (a) T194's 232 by 44; (b) a little smaller (200 by 36), nearer the bar's own scale.

## 13. The owner's choice, and what changed (2026-12-21)

### The decision

The owner answered T203's question with its first option, "Top end, as macOS: banners under the status items, a side panel from the clock", and went on: "I like the "on black" option. All controls show only on hover, but without dropdown like the macos notifications (too much clicks)." So:

- **Banners appear at the top end, under the status items** (T203's A, section 3.2). It is the default of every entry; the other places stay reachable by their switches, for comparison.
- **Notifications are kept in the column on black** (section 11), opened from the clock, not in a panel over the desktop. The column is the default; the earlier centers stay in T203's entries.
- **A notice's controls show only under the pointer and with the keyboard**, and as buttons, never behind a menu (below).

On the column, the owner added (T225, the same day): "Escape and click anywhere on desktop closes: yes (doesn't give the click to an app)." And asked for four changes: "The zone to the right should have an actual black background. No need to keep the controls and notifications in grey boxes. That will let us use more of the space." "Also, let's design better quick controls for action center. Let's maybe take some inspiration from Android for that." "Also: the open/exit animation doesn't feel good. I want a softer end for the curve of the movement, and I want the control under to be revealed with a zoom + fade in."

The decision record is `decisions/D207-notifications-top-end-and-a-column-on-black.md`.

### Controls on hover: an exception, named

The design's general principle is that nothing changes on hover (D62). The owner said on 2026-12-18 that it is a principle and not an absolute rule ("No-hover is not a 100% rule. More of a general design principle. Notifications are not "normal" UI anyway."), and on 2026-12-21 chose hover for a notice's controls. So, as a named exception:

- **What:** a notice's close control and its own actions (Reply, Mark as Read, Snooze, Join, Show in Files…) are absent at rest. They appear while the pointer is over the notice, and while the keyboard's focus is in it, on a banner and in the column alike. At rest a notice is its tile (or its app's name), its title, its body and its time.
- **No menu, one press:** the actions are buttons on the notice, under its text. macOS shows "Options" and a menu when a banner has more than one action; here every action is its own button and one press does it. Reply opens its field in place, as before.
- **How many:** at most three, the desktop's limit for an app (section 1). At the banner's and the column's width there is about 290 pt for them: two or three short labels fit on one line ("Reply", "Mark as Read", "Archive"); longer ones wrap to a second line, never to a menu. An app that asks for more gets the first three; the rest are in the app, opened by a press on the notice.
- **Without a pointer:** the desktop key (Super+N) moves the focus to the newest banner, and the clock opens the column with the focus in it; with the focus in a notice, its controls show, Tab walks them, and they stay while the focus moves among them. Delete clears a notice, Escape closes a banner. The framework could not tell a part of a window that the focus had entered or left it (only the focused element heard it); a host prop `onFocusWithin` was added for it (`docs/protocol.md`, "Events": true when the focus enters the element or a descendant, false when it leaves, nothing between descendants; also false when the focused descendant is removed; nothing when the window loses the keyboard, where the focus stays; checked by `focuswithin.*`).
- **What it costs:** a notice grows by one line of buttons when its actions appear, which pushes the notices under it down by about 30 pt while the pointer is on it. The pointer stays on the notice it is reading (it grows downward, away from the pointer's place). A banner also waits while the pointer is over it (section 5).
- **Not on hover:** a group's header ("2 more", its clear control) stays visible; it is the list's own control, not a notice's.

Checked by `notification_checks`: the controls absent at rest, present under the pointer and with the keyboard's focus (and still there after Tab), and an action done by one press.

### The column on black, without boxes

- **Black:** the column's ground is the bar's own black (`bg-black`), in the light and the dark appearance, continuous with the bar. Checked on the pixels in both appearances (`onblack.column-is-the-bar-black`).
- **Always the dark treatment:** everything in the column is drawn in the dark appearance whatever the window's, as the bar is: the library's text, switches, sliders and buttons on the black with their dark values. The framework had no way to draw a part of a window in the other appearance; a host prop `appearance` (`"dark"` or `"light"`, absent for the window's) was added for it, beside `inactive` (`docs/protocol.md`, "Props"; the components' README, "A part of a window in the other appearance"). Popovers and menus opened from inside take it too. Checked: the heading's ink is light on the black in both appearances (`onblack.dark-treatment`); a dark box in a light window is drawn as the same box in a dark window, and a select's menu from inside it is dark (`appearance.*`). The bar's status items still set their light inks by hand; moving them to the prop is a follow-up, not done here.
- **No boxes:** the two cards are gone. The quick controls and the notices sit straight on the black, 16 pt from the screen's edge and 4 pt from the cropped edge, plus a 12 pt gutter before every line for the unread mark: about 340 pt of the 360 for content, where the cards left about 300.
- **How a notice reads without a card:** by space and type. 16 pt between one notice (or one app's group) and the next; the title semibold in the primary ink, the body in the secondary ink, four lines at most; the time in the tertiary ink. **Not yet seen:** a 6 pt dot in the accent color in the start gutter, level with the first line (a notice that arrived while the column was closed). Two ways, a switch in the live entry:
  - **Under the app's name (proposed):** each app's notices under a line with its mark (an 18 pt tile) and its name, with "2 more" and the group's clear control when it has several; each notice without a tile, its time at the end of its title's line. It uses the most width and repeats nothing.
  - **Each with its tile:** each notice keeps its 32 pt tile and its app's name and time on a line above the title, as a banner does, so a banner and its place in the column look the same; a group of one app's notices under a line with its name.
- **Controls first** stays proposed; the notices scroll in their own region under the controls.

### Closing: Escape, or a press anywhere on the desktop

While the column is open, the cropped desktop is covered by a layer that takes every press: a press on the wallpaper, on a window's visible part or on the dock closes the column and **reaches nothing under it** (a window is not focused or brought to the front, and gets no click). A press inside the column acts as usual; the bar's items work as before. Escape inside the column closes it and gives the focus back to the clock. This replaces section 11's "a press on a window's visible part goes to the window". Checked: `onblack.press-on-window-closes` (the column closes, Messages keeps its cover and Files the focus).

### The motion (proposed values)

*Replaced on 2026-12-23 and 2026-12-26 by the standard motion with a blur: section 15.*

- **The edge:** a critically damped spring (no bounce) of 0.45 s, the renderer's own on the area's layout, where it was 0.22 s. A critically damped spring leaves at once and approaches rest exponentially, so it has no last step to see: 95% of the way at 0.34 s, within half a point of rest at 0.68 s, and its steps shrink frame by frame to nothing. The framework turns any CSS curve that settles inside 0..1 into a spring of its duration, so a spring is the curve; a longer duration is what makes the end soft. **Provisional:** the system's standard curves are being worked out (T291); this one is one constant, `CROP_MOTION` in `desktop.tsx`, to replace by the standard curve when there is one.
- **The content:** revealed by a zoom from 96% to 100%, about its top, and a fade from 0 to 1, starting 60 ms after the edge, on the same spring. Closing, the reverse: the content zooms back to 96% and fades at once while the edge returns, and is removed when the edge has covered it. The framework has no delay in a curve (`delay-*` is an error), so the 60 ms is a timer in the desktop prototype that sets the content's state.
- **Sliders** in the live entry: the duration (0.2 to 1 s), the zoom's start (90 to 100%), the fade's delay (0 to 200 ms); **Motion: None** lands everything at once, and is what reduced motion would give.
- **Checked frame by frame** (`onblack.edge-eases-into-rest`): the area's width in every drawn frame while it opens; its speed falls from its peak to under a tenth of it, never rising by more than a quarter from one frame to the next, the last step under a point, and the width ends exactly 360 pt in. And `onblack.content-zooms-and-fades-in`: the content first seen after the edge has started, from under 97.5% to 100%, ending fully opaque.

The feel is the owner's to judge: the checks say the end is smooth, not that it is pleasant.

### Still open

- The Control Center's layout and first set of tiles (section 14).
- The width (320, 360 or 400), controls or notifications first, the cut edge's corners, the dock, banners in the area or in a bay: as in section 11, unanswered.
- Under the app's name or each with its tile.
- The values of the motion, until T291 sets the standard curves.

## 14. The Control Center: the quick controls on the black (T203, stage two)

The owner, 2026-12-21: "let's design better quick controls for action center. Let's maybe take some inspiration from Android for that." The same day, on the menu bar's status items (T193), they chose option 2, "Classic plus a Control Center: the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.", and added: "Some icons that need quick access are directly in the menu bar, but they'll also get larger controls in the control center (another task tracks the control center I believe)." So the quick controls at the top of the column are that Control Center. Built in `desktop/quickControls.tsx`, `quickTile.tsx` and `levelBar.tsx`; the entries "Desktop: Control Center (compare)", "…, a tile's states (compare)" and "…, a detail open (compare)", and the Controls switch in "Desktop: notifications and controls on black (compare)".

### What Android's quick settings do well (read for this; nothing of ours sent anywhere)

- **A tile is a setting in one press.** A tile has three states: active, inactive and unavailable, the active one drawn the strongest; a tap toggles it, or, for a tile that is not a toggle, opens a small dialog. Each tile has an icon, a short label (Android asks for under about 18 characters) and a subtitle that says the state ("Home", "2 devices"), and its state description is read by assistive technology.
- **More is one step away, without leaving.** The Internet and Bluetooth tiles open their list (networks, devices) in a panel over the shade, with the switch at the top and a link to the full settings at the bottom; a long press goes to the setting's page.
- **Levels are bars.** The brightness is a bar the shade's width, thick, filled from the start, its icon inside the fill; a drag anywhere on it sets the level.
- **Editable.** A pencil opens a grid where tiles are added, removed and moved; recent versions let a tile be wide or small.
- **What we do not take:** the long press as the only way to the detail (a pointer user does not find it; D63 prefers a visible control), the pages of tiles swiped sideways, and Material's look and artwork.

### Ours

- **The set** (made-up values, none reaching the system): Wi-Fi (its network on the state line; detail: the networks), Bluetooth (its devices; detail: the devices), Do Not Disturb, Night Light ("Until 7:00 AM"), Accessibility (the aids that are on; its press opens its detail: Zoom, Increase Contrast, Reduce Motion, Screen Reader, each one press), Low Power (the battery's charge and time left on its state line; detail: Automatic or Low Power), Dark Mode (the dark appearance), Airplane Mode (turns Wi-Fi and Bluetooth off), Record Screen, Keep Awake ("For 1 hour"). Under them the brightness and the volume as bars, and beside the volume a round button showing the output device, which opens the list of outputs. Wi-Fi, the sound and the battery are the bar's own items as well (T193); here they get their larger controls.
- **A tile:** 56 pt tall, rounded 18 pt with continuous corners; the icon in a 36 pt circle at its start, the name (12 pt semibold) and the state line (11 pt, 70% ink) beside it. **On:** filled with the accent, its ink the accent's ink. **Off:** the black's lightest fill (`fill-2`), primary ink. **Busy** (turning Wi-Fi or Bluetooth on, connecting): off, with a 1.5 pt accent edge, and the state line says what is happening ("Turning On…"); no spinner, no motion. **Unavailable** (no adapter, a policy): off and faded to the disabled opacity, and it takes no press. A press darkens the fill (the accent's pressed value on an on tile); nothing changes on hover.
- **The detail, in the column:** a tile with more to it has a chevron at its end, a button of its own (32 pt wide, a hairline before it). It replaces the tiles by the detail, in the column: a way back with the title, the setting's switch (Wi-Fi, Bluetooth), the choices (the one in use filled with the accent and checked; a lock for a network with a password), and the setting's page in Settings. The bars and the notices stay where they are.
- **The bars:** 36 pt tall, full width, the level in the accent from the start with a rounded end, the icon inside the fill so the fill is never shorter than its circle; a press or a drag anywhere sets the level there, the arrows move it by 5%, Home and End to its ends.
- **The keyboard:** Tab enters the tiles once and the arrows move among the tiles and their chevrons (a focus group); Space toggles a tile; Space or Return on a chevron opens the detail and the focus goes to its way back; Escape in a detail returns to the tiles with the focus on the chevron that opened it (the column stays open); Escape elsewhere closes the column. For assistive technology each tile is a toggle button named with its state line ("Wi-Fi, Home") that reports pressed when on; a chevron is "Wi-Fi Details"; a bar is a slider named "Brightness" or "Volume".
- **Two ways in:** the clock opens the column on its notifications (the focus on the column, as before); the Control Center's item, a sliders icon before the clock, opens the same column with the focus on the first tile. The item that opened it shows pressed; a press on it again closes the column, a press on the other moves the focus there and keeps it open, and closing gives the focus back to the item that opened it. This is the coordinator's proposal and is the owner's to confirm.

### Three layouts (the owner's to choose)

*A was built and approved (section 15); B and C are gone from the canvas.*

- **A. Two columns of wide tiles (proposed).** Every tile reads its name and state at a glance, and a chevron is always in the same place. Ten tiles take five rows (312 pt with the gaps): the most room, which leaves the notices less on a short screen.
- **B. Wide tiles over round toggles.** The four with a state worth reading (Wi-Fi, Bluetooth, Low Power, Accessibility) wide; the six plain switches as 48 pt circles named under them. 264 pt; a round toggle says only on or off.
- **C. Tiles of two sizes.** A grid of four: wide tiles for what has a state line or a detail, 56 pt squares with the icon alone for the rest (named for assistive technology). 256 pt, the densest; a square must be learned by its icon.

I would pick **A**: it is the one where every control says what it is and what state it is in without learning icons, which is what the classic guidelines ask of a control (D63), and the column has the height for it at 900 pt. If the notices need more room, C is the fallback, not B.

### Still open

- The layout (A proposed), the tiles shown by default and their order.
- An edit mode, as Android's: proposed in Settings first (add, remove, order), not in the column; not built.
- Whether a press and hold on a tile also opens its detail, as on Android, besides the chevron.
- The battery's power modes need a power-profiles service, which the image does not have (T193's inventory); Low Power is a placeholder for it.

## 15. The design as approved (2026-12-26)

The design round of T203 ran from 2026-12-21 to 2026-12-26 in ten iterations. The owner closed it on 2026-12-26 at 08:30Z:

> Yes, let's add the blur to the notices and banners too. And let's actually expand the standard animation library to have entrance/exit standard animations with and without blur so that other apps can benefit. Rest of design is good. Let's ship that for not. We'll iterate for details later.

The standard entrance and exit with and without a blur, for every app, is a task of its own (T1596).

### The column

- **One way in: the clock.** The bar has no Control Center icon (the owner, 2026-12-21: "Let's have a combined center + clock button."; 2026-12-23: "Let's try with just the time at the top, without the control center icon."). For assistive technology the clock is named with what it opens, "Controls and Notifications", and says when it is open.
- **Width: 392 pt, fixed.** A notice is 360 pt wide, as a banner is, with 16 pt on either side. It cannot be resized (the owner, 2026-12-21: "The goal is that the notification layout is 100% the same in notification center and when showed standalone. Which is why we won't allow resizing this panel.").
- **One scroll, the panel's whole height**: the controls first, then the notices. Its content fades at the edges, and it bounces even when everything fits.
- **No box around a section, a box around each notice** (the owner, 2026-12-21: "The notifications themselves should have their background and box around, not directly the black background. It's the sections that I didn't want to have their own box.").
- **No header for an app's group** (the owner, 2026-12-23: "I don't understand the categories headers for notifications."). The newest notice of an app is shown, and a button under it shows the others ("2 more from Messages").
- **The cropped desktop** keeps its place and size. The two corners at the crop have the radius of the others, and the dock stays where it is.
- **The focus** goes to the first tile when the column opens, and back to the clock when it closes. A press on the desktop closes the column and reaches nothing under it.

### A notice, in the column and as a banner

One component, one layout; only the material differs: a surface on the black, the popup material over the desktop.

- 12 pt of padding, a 32 pt tile with the app's icon, 12 pt to the text.
- Three texts: the app's name and the time at 11 pt; 4 pt under them the title at 13 pt, semibold; 2 pt under it the body at 13 pt, two lines at most, the second fading out when there is more.
- A notice not yet seen has a 6 pt dot in the accent before its time, in the column.
- **The controls lie in the corners, 10 pt from the border** (the owner, 2026-12-23: "Buttons on hover should be placed relative to the notifications border."): the close control at the top end, in place of the time and the dot; the actions at the bottom end, over the last two lines of the text. They show under the pointer and while the keyboard's focus is in the notice, and nothing moves when they do.
- **The text fades out under the actions over 72 pt** (the owner, 2026-12-23: "Can we have a softer blur for the notification hover state."), and under the close control over 48 pt.

This replaces section 13's line of buttons that made the notice grow, and its two ways to show the app.

### Banners

At the top end, in the desktop's rounded area: 8 pt under the bar, 8 pt from the end, 8 pt between two, the newest first. Their place is as wide as a banner even when it is empty: a place that grew from nothing would carry the first banner in from the side.

### The Control Center

- **Layout A**: wide tiles in two columns, each with its icon, its name and its state, 56 pt tall. Every state has the same 1.5 pt edge, seen only while the tile is busy, so that nothing moves (the owner, 2026-12-22: "Adding the "in progress" ring above the control center items shifts their content. That shouldn't be the case.").
- **A tile's chevron opens a menu under it**, the one its status item in the bar opens (the owner, 2026-12-21: "we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI."). There is no detail in the column any more.
- **The bars are the system overlay turned over**: a 36 pt pill in the accent, the icon and a 4 pt line in black (the owner, 2026-12-21: "The inverted overlays work.").
- The Wi-Fi and the battery tiles take the bar's own glyphs.

### The motion

The standard's (D229, [motion.md](../docs/motion.md)), with a blur on everything that fades.

| What moves | Motion | In | Out |
| --- | --- | --- | --- |
| The desktop's edge | Move | 0.4 s | 0.3 s |
| The column's content, 40 ms behind the edge | Appear: a fade, from 96% about its top, with a blur | 0.25 s | 0.2 s |
| A banner | Appear, from its top end corner, with a blur | 0.25 s | 0.2 s |
| A notice cleared from the column | Appear, with a blur | | 0.2 s |
| What a notice or a banner pushes | Resize | 0.3 s | 0.3 s |

- **The blur** is the set's: an eighth of the smaller side, from 2 to 12 pt, so 12 pt for the column's content.
- **The 40 ms** are the owner's (2026-12-23: "Let's move the delay to 40ms."). They run on the renderer's clock (`enter-delay-40`), and closing has none.
- **The blur stays with the standard motion.** On 2026-12-23 the owner's "The enter exit animations in the black panel are not the standard animations." was read as a word against the blur too, and it was taken out. That was a mistake; the owner, 2026-12-26: "In terms of standard animation I was talking about the motion. I do want the blur."

### Checked

`on_black_checks` and `control_center_checks` in `kit/apps/prototypes/test/behaviour.py`, on every drawn frame where it is about motion: the edge, the column's content and the 40 ms between them, the notices coming with the column as a whole, a notice cleared and what follows it, and a banner both ways in its place. Also the controls under the pointer and with the keyboard moving nothing, the focus, the black, the crop, the tiles and a menu from its chevron.

A desktop that appears with its column already open shows it at once, with no entrance; `first-frame.entries` in `kit/tests/conformance/first_frame.py` reads that in the canvas.

### Still open

- **A banner's glass while it blurs**: its material keeps a fairly sharp edge at its end side for about 0.2 s, seen with software rendering (T1598).
- The first set of tiles and their order, an edit mode, and whether a press and hold on a tile opens its menu too.
- The older candidates' entries ("Desktop: notifications (compare)" and its cases) are kept as they were.

## Sources

Read 2026-12-18; nothing of this project was sent in any query.

- Read 2026-12-21 for section 14: Android Developers, "Create custom Quick Settings tiles for your app" (developer.android.com/develop/ui/views/quicksettings-tiles): the tile's states, label, subtitle and state description, a tap and a long press, toggleable tiles, the edit mode. From knowledge, not read again: the Internet and Bluetooth tiles' panels, the brightness bar, the resizable tiles of recent versions.

- Apple, Human Interface Guidelines, "Notifications" (developer.apple.com/design/human-interface-guidelines/notifications).
- GNOME Shell, `js/ui/messageTray.js` on the main branch (github.com/GNOME/gnome-shell mirror): `NOTIFICATION_TIMEOUT`, `HIDE_TIMEOUT`, `LONGER_HIDE_TIMEOUT`, `MAX_NOTIFICATIONS_IN_QUEUE`, `MAX_NOTIFICATIONS_PER_SOURCE`, critical urgency.
- Windows 11: Microsoft Learn, `UISettingsController.SetMessageDuration` and "Message duration"; guides to Settings > Accessibility > Visual effects (elevenforum.com, windowsloop.com).
- KDE: "System Notification Settings" (docs.kde.org), plasma-workspace `libnotificationmanager/settings.h`, bug reports on popup timeouts and critical notices.
- Android: Android Open Source Project, automotive notification and heads-up documentation (source.android.com); SystemUI `config.xml` values in public forks.
- macOS banner time: user guides (osxdaily.com, appleinsider.com).
- Not read again, from knowledge: the freedesktop Desktop Notifications Specification and the XDG portal's Notification interface; GNOME's Super+N and Super+V; iOS's and Android's gestures, channels and summaries; elementary OS and ChromeOS.
