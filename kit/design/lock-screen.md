# The lock screen and animated backgrounds: research

Status: research for a proposal, nothing decided (task T205, written 2026-12-18).

This note describes how the main desktop, tablet and console systems draw the screen shown before anyone is signed in (the sign-in screen) and the screen shown over a locked session (the lock screen), and how animated backgrounds such as the PlayStation 5's are made to stay quiet. It ends with lessons for our own candidates.

How to read the numbers. A value marked "source" was read in that system's own source code or official documentation on the date given. A value marked "reported" comes from press or community reports. A value marked "estimate" is ours, from descriptions and ordinary use of the system, and should be measured before it is relied on. All sources were read on 2026-12-18 unless another date is given. No screenshots or artwork of other systems were kept.

Units. "pt" is a typographic point (1/72 inch; at 96 dpi and scale 1, 1 pt is 1.33 px). "dp" (ChromeOS, Android) is a density-independent pixel, 1 px at scale 1. "Fraction of the screen" is measured from the top edge unless stated.

## 1. How the main systems do it

### 1.1 macOS, classic (about 10.7 to 13, before the 2023 redesign)

- Before anything is pressed: the user's desktop picture, heavily blurred, or a system picture at the sign-in screen after start-up. A row of round avatars sits slightly below the middle of the screen (estimate: their centers at about 0.55 of the height), each with the full name under it. There is no large clock; the time is in the small menu bar at the top right, with the battery, Wi-Fi and the input menu (keyboard layout).
- Users: a horizontal row of avatars (estimate: about 100 to 128 pt across in the row on recent versions). With many accounts the row gives way to a scrolling list; the commonly cited point is about ten accounts (reported, not found in an Apple document). "Other..." appears when network accounts are allowed or when the administrator chooses "Name and password" instead of a list (Login Options). Apple's own security benchmarks note that the list of users is shown by default and that hiding it is a hardening step (DISA STIG for macOS 14, via tenable.com).
- The field: clicking an avatar, or pressing Return when there is one user, moves the chosen avatar to the middle, hides the others, and shows one rounded password field under it, with an arrow button inside its right end. Typing shows bullets. A refused password shakes the field left and right (estimate: three to four shakes in about half a second) and clears it. After three refusals the hint, if one was set, appears under the field, with an offer to reset the password with the Apple account or the recovery key. Caps Lock shows an up-arrow symbol inside the field's right end.
- Delays: from the fourth refused attempt, the Secure Enclave imposes waits: 4 attempts, 1 minute; 5, 5 minutes; 6, 15 minutes; 7, 1 hour; 8, 3 hours; 9 or more, 8 hours. At start-up no more than 10 attempts are allowed at the login window before recovery is needed (source: Apple Platform Security guide, "Passcodes and passwords", https://support.apple.com/guide/security/sec20230a10d/web).
- Other controls: Sleep, Restart and Shut Down as round icon buttons with labels in a row near the bottom of the sign-in screen (not on the lock screen of a running session, where only "Cancel"/"Switch User" sit under the field). The input menu and accessibility options are in the menu bar.
- The session behind: nothing on the classic lock screen (no notifications), except a "Switch User" button that leads to the full list.
- How the field is brought: the field is already there; no step before it.

### 1.2 macOS, current (14 Sonoma to 26 Tahoe)

- Before anything is pressed: the time and date at the top center in large type, as on iPhone and iPad; the wallpaper or an aerial video fills the screen; a small avatar with the name and a short field sit at the bottom center (reported: MacStories review of macOS Sonoma; Apple's "macOS Sonoma All New Features" PDF says a "condensed login experience makes space to celebrate your screen saver or wallpaper, complete with the time and date").
- Clock: estimate, from the iPhone reference and appearance on a 14-inch laptop: the time is about 1/8 to 1/6 of the screen's height, in a heavy weight of Apple's system face (a variable font whose weight and style the user can choose in Wallpaper settings since macOS 26, as on iPhone); its baseline at about 0.15 to 0.2 of the height. The date sits above the time in a medium weight at about a quarter of its size (estimate).
- Users: one small avatar (estimate: 48 to 64 pt) at about 0.85 to 0.9 of the height. With several users, a single icon stands for all of them; hovering or clicking it expands the others in a short row (reported, MacRumors threads). "Other..." disappeared from some managed setups (reported, Apple developer forums thread 743145). An accessibility complaint on the same forums says the bottom placement is hard to find for people with low vision (thread 738412).
- The field: under the avatar, "Enter Password" as the placeholder; Touch ID and Apple Watch unlock are offered as text under the field. States, delays and hint are as in the classic version.
- Other controls: battery, Wi-Fi and the input menu in the top right; Sleep, Restart, Shut Down at the sign-in screen after start-up only.
- The session behind: none by default. Widgets on the desktop are not shown on the lock screen.
- Background: the chosen aerial plays in slow motion while the screen is locked and comes to rest on a still frame, which becomes the desktop picture after unlocking (Apple support "Wallpaper settings on Mac", https://support.apple.com/guide/mac-help/mchlp1103/mac).

### 1.3 Windows 11

Windows splits the screen in two: a lock screen ("curtain") with only the time, and a sign-in screen under it.

- Lock screen, before anything is pressed: the time at the top center in a bold weight with the date under it in a regular weight (reported, Windows Central "What's new with the lock screen on Windows 11"; in Windows 10 it was at the bottom left). Estimate: the time's cap height is about 1/10 of the screen's height, in Segoe UI Variable (Display, semibold), its center at about 0.2 of the height. Widgets (weather by default; add, remove and order since 2025) and, while something plays, media controls at the bottom center (reported, Neowin on KB5043185 and later builds). Network and battery icons at the bottom right.
- Background: a picture chosen by the user, a slideshow, or Windows Spotlight (a picture downloaded each day, with a "learn more about this picture" link). On the sign-in screen the same picture is shown with an acrylic blur (Settings: "Show the lock screen background picture on the sign-in screen").
- How the field is brought: any key, a click, or a swipe up raises the curtain (estimate: about 300 ms slide). A key typed while the curtain is down is not passed to the field.
- Users: the last user's avatar (estimate: about 192 px across at scale 1) and name centered at about 0.4 of the height, the field under it. Other accounts in a vertical list at the bottom left, one line each with a small avatar (estimate: 40 to 48 px) (reported, Microsoft support "User account access in Windows"). "Other user" appears there when allowed by policy.
- The field: "PIN" or "Password" placeholder, an eye button to show what was typed, a submit arrow. Refused: "The password is incorrect. Try again." with an OK button that returns to the empty field. Caps Lock: "Caps Lock is on" under the field. Hint: "Reset password" and "I forgot my PIN" links under the field. Lockout: on new installs since build 22528 the policy is 10 failures, then a 10-minute lockout, the counter reset after 10 minutes (reported, SecurityWeek and Specops; Microsoft Learn "Account lockout threshold" lists the default as 0, so the value depends on build and policy). For a PIN, the TPM's anti-hammering adds growing waits and asks the user to type a phrase ("A1B2C3") before trying again (Microsoft documentation of Windows Hello).
- Other controls: bottom right, a row of icons: network, accessibility, power (Sleep, Shut down, Restart). The power button is shown at the sign-in screen but can be hidden by policy.
- The session behind: the lock screen can show notification counts per app and, per app, toasts with or without content (Settings: "Show notifications on the lock screen", with "Show reminders and incoming VoIP calls"), media controls, and widgets. The names of other signed-in users are in the bottom left list.

### 1.4 GNOME (45 to 48 era; source read on the main branch of gnome-shell, its GitHub mirror)

The lock screen and the login screen are the same code (`js/ui/unlockDialog.js`, `js/gdm/loginDialog.js`, theme in `data/theme/gnome-shell-sass/widgets/_login-lock.scss`).

- Before anything is pressed: a clock stack in the middle of the screen: the time (`.unlock-dialog-clock-time`: 72 pt, weight 800, tabular figures), the date under it (the "title 1" text style, weight 400, format "%A %B %-d", for example "Thursday December 18"), and, 4 seconds after the last input (`HINT_TIMEOUT = 4`), a hint fades in under it in 300 ms: "Swipe up to unlock" in touch mode, "Click or press a key to unlock" otherwise. The items are 2 em apart. Above it, notifications (see below). The top bar stays, with only the accessibility, keyboard layout, network, sound and battery indicators; its system menu keeps the power button (power off, restart, suspend) while locked (estimate from use; not traced in the source for this note).
- Background: the user's wallpaper blurred with radius 90 px (times the scale factor) and brightness 0.65 (`BLUR_RADIUS = 90`, `BLUR_BRIGHTNESS = 0.65`).
- How the field is brought: any key except Shift and Caps Lock, a click, or a swipe up. The first printable character is kept and put in the field (`startPreemptiveInput`), so the user can type straight away. The clock fades out (300 ms, moving up 200 px and scaling) and the prompt fades in. If nothing is pressed for 2 minutes (`IDLE_TIMEOUT = 2 * 60`) the prompt goes back to the clock. Escape also goes back.
- Users: on the lock screen, the locked user only: a 160 px avatar (`icon-size: $base_icon_size * 10`, 16 px times 10), the name in 20 pt weight 400 under it, the field under that; a "Log in as another user" button when user switching is allowed. On the login screen, a vertical list of users in a column 25 em wide (`$_gdm_dialog_width`), 64 px avatars (`AVATAR_ICON_SIZE = 64`), a signed-in user marked by a border in the accent color, the list fading at the edges (`-st-vfade-offset: 3em`) and scrolling without limit; "Not listed?" under the list asks for a user name. The list can be turned off (`disable-user-list`).
- The field: a single entry 30 em wide (1.2 times the dialog width) with a spinner well at its right; the hint/message line under it is at least 2.75 em tall so the layout does not jump. Refused: "Sorry, that didn't work. Please try again." and the field is cleared; after the PAM module's limit (commonly three tries) the prompt resets to the user. Delays come from PAM (`pam_faillock`, commonly 3 failures within 15 minutes lock for 10 minutes in distribution defaults; the shell shows the module's message). Caps Lock: a "Caps lock is on." warning label under the field.
- Other controls: at the login screen, the top bar has accessibility (a two-column menu), keyboard layout and a system menu with power off and restart; a gear by the field picks the session type.
- The session behind: notifications appear on the lock screen above the clock as one line per app (icon, app name, unread count). Full details only when the app allows details on the lock screen or the notification is a system one (`_shouldShowDetails`: `policy.detailsInLockScreen` or system privacy scope). Media players (MPRIS) are shown with their controls. Users can turn lock screen notifications off per app ("Lock Screen Notifications").
- Fades: going idle dims the screen over 10 s before it locks (`STANDARD_FADE_TIME = 10000`); locking by hand fades in 300 ms.

### 1.5 KDE Plasma 6 (lock screen: kscreenlocker with the Breeze look; sign-in: SDDM's Breeze theme; sources read on the master branches of plasma-workspace, plasma-desktop and kscreenlocker)

- Clock (`lookandfeel/components/Clock.qml`, shared by both): the time at 7.2 times the default font size (about 72 pt with the usual 10 pt default), weight DemiBold (600), tabular figures; the date under it at 2.4 times (about 24 pt). A drop shadow behind both (black at 0.7 opacity, spread 0.2) while the rest of the interface is hidden.
- Lock screen, before anything is pressed: only the clock, centered, over the wallpaper (the lock screen has its own wallpaper setting, an image by default). Moving the mouse or pressing a key brings the prompt; after a few seconds without input it fades out again. The clock can be set to stay visible ("alwaysShowClock").
- Background treatment (`WallpaperFader.qml`): when the prompt shows, the wallpaper is blurred to radius 50, contrast 0.8, saturation 1.5, and its intensity multiplied by 0.7 for dark color schemes or 1.6 for light ones; the change takes twice the "very long" animation duration (estimate: about 1 s).
- Users (`UserDelegate.qml`, `UserList.qml`): avatars 7 grid units across (about 126 px at the usual 18 px grid unit) for the chosen user, one grid unit smaller for the others, which are also at 0.75 opacity; each item is 8 by 9 grid units. On the lock screen, the locked user only.
- SDDM: users in a horizontal row in the middle, the chosen one centered with the field under it; the clock centered halfway between the top of the screen and the row. Beyond SDDM's `DisableAvatarsThreshold` (7 by default in SDDM's configuration) the avatars are dropped and the theme asks for a user name instead ("showUserList: count <= disableAvatarsThreshold" in `sddm-theme/Main.qml`).
- The field: password field with a show-password button and a submit arrow; refused: a line of text above ("Login failed" / "Unlocking failed") and the field cleared; Caps Lock: "Caps Lock is on" in that line. Delays: from PAM (faillock), shown as text.
- Other controls: under the field, a row of round icon buttons with labels: Sleep, Hibernate, Restart, Shut Down, "Other…" or "List Users" at SDDM; Switch User at the lock screen. Bottom corners: virtual keyboard, keyboard layout, session type; the battery level at the top.
- The session behind: the lock screen shows media controls (on by default) and can show a short notification message; no notification list.

### 1.6 iPadOS (16 to 26)

- Before anything is pressed: the time large at the top (on iPhone, reported as about 82 pt bold in iOS 16, UX Planet "The problem of clock font size in Apple iOS 16"; on iPad estimate about the same in points, so a smaller fraction of the screen: about 1/9 of the height), the date and widgets near it, notifications as a stack rising from the bottom, the flashlight and camera on iPhone only.
- Clock style: font and weight chosen by the user; with "depth effect" the subject of the photo overlaps the time. Since iOS 26 the time can stretch to fill the free space above the subject.
- How the field is brought: swipe up from the bottom edge, or the face/fingerprint sensor. There is no user list (a personal device; shared iPad in schools shows a grid of users).
- The field: a numeric keypad of round keys (estimate: about 75 pt across) or a full keyboard for a password; four or six dots fill as digits are typed; a wrong code shakes the dots. Delays: 4 attempts, 1 minute; 5, 5 minutes; 6, 15 minutes; 7, 1 hour; 8, 3 hours; 9, 8 hours; 10, the device is disabled (or erased if set) (source: Apple Platform Security guide, as above).
- The session behind: notifications with previews by default ("Show Previews: When Unlocked" is offered but not the default), media controls with art, Live Activities, widgets. This is the most revealing of all the systems here, accepted because the device is personal.
- Background: the user's photo, not blurred; dimmed when the keypad shows.

### 1.7 ChromeOS (source read in Chromium's `ash/login/ui` on the main branch)

- Before anything is pressed: the users and their fields are already shown; there is no clock curtain. The time is in the shelf (status area) at the bottom right with battery and network, and a bottom-left shelf holds Shut down, Sign out, Browse as Guest, Add person.
- Users (`lock_contents_view.cc`, `login_user_view.cc`): with 1 or 2 users, large pods (avatar 96 dp, pod 306 dp wide), two side by side; with 3 to 6 users, one large pod plus a list of small ones (avatar 74 dp, 53 dp between rows); with 7 or more, an "extra small" scrolling list (avatar 60 dp, 32 dp between rows, a 112 dp gradient fade at the ends). The chosen user is always the large pod.
- The field: under the large pod, 204 dp wide plus focus ring, a submit button of 32 dp beside it, the show-password eye inside the field. Hidden characters are drawn 12 points larger than the base font as dots. Refused: a bubble under the field, the field cleared; Caps Lock: an icon in the field. Several failures move the user to a "Too many attempts" state that asks for the Google password instead of the PIN.
- The session behind: the lock screen of a session shows the lock-screen notification count or, if allowed, notifications in a center panel; media controls.
- Background: the user's wallpaper blurred and dimmed.

### 1.8 Game consoles

These matter as a model of choosing among a few people with a remote or a pad, where nobody types a secret by default.

- PlayStation 5: at start, a "Who's using the controller?" screen: a horizontal row of large round avatars in the middle (estimate: avatar about 1/6 of the screen's height, names under them), an "Add User" tile at the end, and the row scrolls sideways beyond what fits (estimate: five or six fit on screen; up to 16 users per console is commonly reported, not found in a Sony document). The chosen avatar grows and moves up. A passcode, if set, is a six-digit code entered with the pad's buttons on a row of six boxes. The power menu is reached with the PS button (a strip at the bottom of the screen). The background is a dark, blue, slowly moving field (see section 2).
- Xbox Series: on start, the last profile is signed in by default (or a profile chooser when "My home Xbox" is not set); the chooser is a row of gamer pictures with names on the left half of the screen, "Add new" and "Guest" at the end; a passkey is six button presses. The background is the user's chosen dynamic background or theme.
- Nintendo Switch: a "Select a user" row of round icons in the middle of the screen, up to 8 user accounts per console (source: Nintendo support FAQ "Nintendo Accounts on Nintendo Switch 2 and Nintendo Switch"); with one user, "Skip Selection Screen" can remove it (source: Nintendo support, "User" settings page). No secret at all; parental controls are separate. Background: a plain light or dark color.
- None of the three shows a clock large; the time is a small label in a corner.

### 1.9 Summary table

| System | Clock | Users | Field | Power and other controls | Background | Gets right | Gets wrong |
|---|---|---|---|---|---|---|---|
| macOS classic | none (menu bar) | row of avatars, list beyond about 10, "Other..." | under the chosen avatar; shake; hint after 3; delays from attempt 4 | Sleep/Restart/Shut Down row at sign-in; menu bar extras | blurred wallpaper | direct; one step to the field; strong attempt delays | no time shown; row breaks down with many users |
| macOS 14 to 26 | top, large, heavy, user-styled | one small avatar at the bottom, others on hover | small, at the bottom | as classic | aerial video slowing to a still | celebrates the picture; seamless into the desktop | users and field hard to find (bottom, small); low-vision complaints |
| Windows 11 | top center, bold, about 1/10 height (estimate) | last user centered; others in a list at bottom left | under the avatar; eye button; Caps Lock line | network, accessibility, power at bottom right | Spotlight or picture; acrylic blur at sign-in | always-visible power and accessibility; list scales | extra curtain step; keys typed on the curtain are lost; lock screen leaks notifications and widgets |
| GNOME 45-48 | middle, 72 pt, weight 800 | locked user, 160 px; login list of 64 px, unlimited, "Not listed?" | under the avatar; first key kept | top bar: accessibility, layout, power | wallpaper blur 90, brightness 0.65 | typed key not lost; hint only after 4 s; detail only if allowed | power off less visible at lock; list of names shown by default |
| KDE Plasma 6 | middle, 7.2 x font (about 72 pt), weight 600, shadow | row, 126 px avatar; names dropped beyond 7 | under the chosen one | labeled round buttons under the field | blur 50, darkened 0.7 | labeled power buttons in one place; clock shadow | many controls at once; fades in and out on idle |
| iPadOS | top, about 82 pt bold (iPhone) | none (personal) | keypad after swipe up | none on the lock screen | photo, depth effect | beautiful; fast; strong delays | shows notification previews and media to anyone |
| ChromeOS | small, in the shelf | large pods for 1-2, list for 3-6, compact list 7+ | under the large pod | shelf at bottom left | blurred wallpaper | clear scaling rules by count | no sense of place; utilitarian |
| PS5 / Xbox / Switch | small corner label | row of large avatars, 8 (Switch) or more | six-button code, optional | power via the home button | slow abstract field (PS5) | choosing a person is the whole screen; calm | no keyboard secret model; no time |

## 2. Animated backgrounds

### 2.1 The PlayStation family

- PS3 XMB "wave": a dark gradient field with one or two translucent ribbons (the "wave") drifting across the middle of the screen and a few faint sparkles. The ribbon is a lit, smoothly bending sheet; its undulation has a period of several seconds (estimate: 10 to 20 s for a full cycle), the drift much slower. Color follows the month by default (12 colors, changing gradually around mid-month), and since firmware 2.00 the brightness follows the time of day, brightest around late morning and darkest around 2 a.m. (reported, Wikipedia "XrossMediaBar"; psdevwiki "PlayStation 3 Theme (P3T)"). One wave, a gradient, a handful of particles: few layers, low cost.
- PS4: the default background is a blue field with slow curved lines; "dynamic themes" (paid or free) are short looping scenes with particles and parallax, sometimes with music (reported, GamesRadar "The PS5 is still missing one major PS4 feature - Dynamic Themes").
- PS5, start screen and system menus: a deep blue to black field with soft, large out-of-focus light blobs and very fine particles drifting slowly. Estimate from use: two or three layers (a gradient base, large soft glows that breathe in brightness over about 8 to 15 s, a sparse layer of small particles, a few tens visible, a few pixels across, moving at a fraction of the screen's width per ten seconds), all added (additive or screen blending) at low brightness. There is no high-frequency detail and no hard edge; text is white on a field whose brightness stays low.
- PS5 home: the background is the highlighted game's own art, changing as the selection moves (a cross-fade with a slight zoom), sometimes with a short video; since 2025 the Welcome hub can take an animated game background (flying birds, cloud particles) (reported, Push Square, Video Games Chronicle, 2025-2026). Color is chosen by the game, not the user.

### 2.2 Others

- macOS aerials (Sonoma and later): slow-motion video clips (Apple's description: "slow-motion aerials") shown while locked; they slow to a stop on a still frame that becomes the wallpaper at unlock. Cost: a video decode on the media engine. Community reports show the wallpaper video process using 20 to 100% of a CPU core and up to 1 GB of memory when misbehaving (Apple Community thread 255180158); no official figure.
- macOS dynamic wallpapers (Mojave and later): not animation at all. One HEIC file holds several stills (the Mojave desert: 16 images in a 114 MB file) with the sun's elevation and azimuth for each; the system picks the image for the sun's current position at the user's location (reported, NSHipster "macOS Dynamic Desktop"; Eclectic Light, 2018-11-26). Cost: one image decode every so often; effectively free.
- Windows Spotlight: a new still picture every day or so, downloaded; nothing moves.
- Xbox dynamic backgrounds: short looping animations (a logo in a field of slow particles, scenes from games), and since 2025 a shuffle of favorites (reported, TrueAchievements, Pure Xbox 2026-05).
- Recent phone lock screens: flowing or mesh gradients: a grid of 3 by 3 to 4 by 4 color points whose positions drift on slow sine paths (estimate: periods of 10 to 30 s), drawn as a smooth surface with no edges; colors taken from the user's photo or a chosen palette. Apple provides a mesh gradient primitive in its interface framework since 2024. Cheap on a GPU: one full-screen pass of a small mesh.

### 2.3 Why they do not distract

- Slow: periods of seconds to tens of seconds; nothing moves faster than about a tenth of the screen per second (estimate across all of the above).
- Low contrast and low spatial frequency: soft glows, gradients, blurred blobs; no edges for the eye to track.
- Dark under text: consoles keep the field dark everywhere text sits; Windows and GNOME blur and dim the picture when the field shows (GNOME to 0.65 brightness, KDE to 0.7 intensity).
- Few objects: tens of particles, not hundreds; each dim.
- They pause or settle when attention is needed: macOS aerials come to rest at unlock; the PS5 cross-fades rather than animates during navigation.

### 2.4 What they cost

- Consoles: Microsoft's own measurements of the Xbox Series X: main menu about 123 W and pause menu about 140 W at the wall, against 51 W for media apps; halving the frames a game's menu draws took one game's menu from about 133 W to about 78 W (source: Microsoft Learn, "Lab platform baselines" and the Elder Scrolls Online case study in the gaming sustainability documentation). This is the clearest number found: a full-screen menu drawn at full rate costs tens of watts on a console GPU, and the frame rate is the lever. No figure was found for the dashboard's own dynamic backgrounds.
- Phones: no study with a percentage for live wallpapers was found. Android's documentation measures component power with an external meter, comparing on and off (source.android.com, "Measure component power"). The common advice (Computerworld) is that cost comes from keeping the GPU busy and from bright pixels on OLED.
- Desktops: the aerial wallpaper reports above; no measured figure for GNOME or KDE animated wallpaper plugins was found.
- Estimate for a shader background like the PS5's on a laptop: a few full-screen passes at 60 frames per second keep the GPU out of its lowest power state; drawing at 30 or 20 frames per second, at half resolution (the content has no fine detail), and stopping when nothing is visible is the usual way to make it nearly free.

### 2.5 How they stop

- Screen off: all of them stop drawing.
- Reduced motion: macOS "Reduce motion" (one community report says it did not stop the aerial at unlock in 14.0); Windows "Animation effects" off; GNOME `org.gnome.desktop.interface enable-animations` false (gnome-shell scales animation times with `adjustAnimationTime`, so they become instant); Android "Remove animations". The expected behavior is a still frame, not a slower loop.
- Battery saver: Android and iOS stop live wallpapers and depth effects in low power modes (reported); consoles do not have one.

## 3. What each gets right and wrong, and what candidates should take

Candidates: (A) clock large and users in a row in the middle, the field under the chosen user (macOS classic and console style); (B) clock and date first, a key or press brings the users and the field (Windows, GNOME and iPadOS style). A third is worth showing:

(C) Clock and users together, the field already focused for the last user. The clock large in the upper third; under it, the last user with the field ready (as on macOS classic), the other users as a small row under the field. Typing goes straight into the field; there is no curtain step. This is what GNOME's "first key is kept" behavior approaches from the (B) side, and it is ChromeOS's rule that the chosen user is always the large one. It suits a personal computer that one person uses most of the time, while still showing others.

Lessons, most important first:

1. Never lose a key. If there is a curtain (B), the first key must lift it and land in the field (GNOME does; Windows does not). Every candidate should accept typing at once.
2. The user is never stuck. A visible way back (Escape and a button) from the field to the user choice, and power off and restart reachable from every state without signing in, in one predictable place. KDE's labeled buttons under the field and Windows' bottom-right icons are the clearest; macOS hides them at the lock screen of a running session. The PS5 keeps them behind a single button press. A fixed corner (bottom right) and a short text label beat icons alone.
3. Show nothing of a session to someone not signed in as its user. What each leaks: iPadOS shows previews and media by default; Windows shows notification toasts, widgets and media, and lists signed-in users; GNOME shows the app name and count for every notification and full content when the app allows it, plus media; KDE shows media; ChromeOS can show notifications; macOS shows nothing (the best here). The names and pictures of users are themselves shown by every system with a list; this is accepted as a convenience on home machines and turned off in hardened setups. Our rule should be macOS's: no notifications, no media, no app names; the only things shown are time, date, battery, network, and the list of users.
4. Scale by user count with explicit rules. ChromeOS: 1-2 large, 3-6 large plus small, 7+ compact scrolling list. SDDM: names dropped beyond 7. Switch: at most 8. macOS: row up to about 10, then a list. A row works up to about 5 to 7; beyond that a list or a name field.
5. Strong attempt delays, shown plainly. Apple's schedule (none for 3, then 1, 5, 15 minutes, 1, 3, 8 hours) is a good model; the wait should be counted down in text under the field, and the field disabled during it. Show the hint (if any) after 3 failures, as macOS does. Caps Lock always as a line of text, not only an icon.
6. Clock size. The systems that lead with the clock use about 72 to 82 pt in a heavy weight (GNOME 72 pt / 800, KDE about 72 pt / 600, iPhone about 82 pt bold); on a laptop that is about 1/10 to 1/8 of the height. A heavy weight reads over pictures better than a light one.
7. Legibility over moving or bright backgrounds. Blur and dim the picture under the interface when it shows (GNOME blur 90 and brightness 0.65; KDE blur 50 and intensity 0.7), keep a soft shadow under the clock (KDE: black at 0.7), and aim for a contrast of at least 4.5:1 between text and the darkest-to-lightest range of what is behind it (the WCAG 2 level for normal text; 3:1 for text 18 pt and larger). A moving background should be dark where text sits, as on the PS5.
8. Background motion. Slow (periods of 10 s or more), few soft layers, no edges, colors from the user's wallpaper or a fixed palette. Draw at a reduced frame rate and resolution; stop when the screen is off, when reduced motion is on (a still frame), and on battery saver. The macOS idea of coming to rest on a still that becomes the desktop picture at sign-in is worth copying, because it ties the lock screen to the desktop without a jump.
9. Return to rest. When the field is shown and nothing happens, go back to the resting screen (GNOME after 2 minutes, KDE after a few seconds) and clear what was typed.
10. Do not hide the way in. macOS 14 and later moved the user and the field to a small spot at the bottom and drew complaints from people with low vision; whatever we choose, the field and the user must be large, near the middle, and found without hunting.

Could not find (left as estimates above or open): Apple's published sizes for the current macOS lock screen clock and avatar; Windows 11 lock screen clock size and font; the PS5's user limit and its background's layer and particle counts in any Sony source; any measured power cost of a dynamic background on a console, a desktop animated wallpaper plugin, or an Android live wallpaper.
