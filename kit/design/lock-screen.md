# The lock screen and animated backgrounds: research and candidates

Status: **a proposal, nothing decided** (task T205, first two items; written 2026-12-18). Research (sections 1 to 3), then our candidates in the canvas (section 4), the animated backgrounds and what they cost (section 5), a recommendation (section 6), what the screen needs from the base system (section 7), the proposed questions for the owner (section 8) and what was not checked (section 9). Nothing is built into a real session.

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

## 4. Our candidates, in the canvas

Under Prototypes / Desktop, from `kit/apps/prototypes/lock-screen/` (one component a file; the entries in `lockScreen.canvas.tsx`):

| Entry | What it shows |
| --- | --- |
| Lock screen (compare) | The whole 1440 by 900 screen, live. Switches for the design (A, B, C), the background (light bands, dunes, the desktop's wallpaper, a bright wallpaper) and the number of people (one, three, twelve); in the canvas's knob panel, the background's color (the chosen person's, the accent, blue, rose, teal), its speed (still, slow, normal, fast) and density (low, medium, high), the screen's corners (square, 16, 22) and caps lock. Moves by itself (marked `moving`); its snapshot is drawn still. |
| Lock screen: A, B and C over each background (compare) | Twelve screens at 30%: each design over each background, three people, B after a key. |
| Lock screen: one, three and twelve people (compare) | Nine screens at 34%: each design with one, three and twelve people, over the dunes. |
| Lock screen: the field, the people and the controls (compare) | At full size: the field empty, typing, checking, refused, too many attempts, caps lock on; the people's tiles signed in and not, chosen and not, before anyone is chosen, and small; B's clock alone and A at rest at 40%; the controls at the edges. Light and dark follow the canvas's appearance. |
| Lock screen: square and rounded screen (compare) | A over the light bands, square and with 22 pt corners. |
| Lab / Lock screen / Lock screen backgrounds: frame cost | A background alone at a stage's size, for `tests/bench/lock_frames.mjs`. Still unless its `moving` knob is on. |

Every entry but the first draws its backgrounds frozen, so its pictures are the same from run to run and can be compared.

### What the three share

- **Ink and veil.** The clock, the names and the messages are white in both appearances; every background gets a veil of black at 30% at the top and the bottom, clear in the middle; a wallpaper is also blurred (radius 40, drawn once since it does not move) and dimmed by black at 25%, as GNOME and KDE treat theirs. The animated backgrounds are dark by design (their lightest part is the color mixed about 55% toward black, apart from thin threads and particles). The field and the controls sit on surfaces of the library that follow light and dark: the field is the library's secure `TextInput` at the large size (28 pt), 248 pt wide, with a round submit `IconButton` at its end; the controls are `IconButton`, `Button` and `Menu` on the popup material (frosted-2 over the popup blur, a line-1 hairline) in two pills.
- **The clock.** Equal-width figures, semibold: 96 pt on 104 over a 20 pt date (A and C), 128 pt on 136 over a 24 pt date (B's clock alone). The research's systems that lead with a clock use 72 to 82 pt in a heavy weight on smaller screens; ours is larger because nothing else is on B's first screen, and semibold rather than light because thin strokes break up over a moving background.
- **People.** A disc of the person's color with their initials (no photographs here: the account card's picture would take its place, D111), the name in 14 pt semibold under it, "Signed in" in 12 pt under the name when a session of theirs is open behind the screen (D22). The chosen one wears a white ring; the others are drawn at 70%. Each person is a button named with the name ("Mei Tanaka, signed in"). Sizes: 96 pt for up to five in a row, 72 or 56 pt up to what fits with 96 pt clear at each side (ten at 1440 wide), and beyond that the row follows the chosen person with a "+n" tile at each end (a press on it, or the arrow keys past the end, choose the nearest hidden person). A list is not built: section 6.
- **The field's states.** Empty (the placeholder "Password"); typing (dots); checking (the field disabled, "Checking…" under it); refused (the field emptied, its danger border, "Incorrect password. Try again."); too many attempts (the field disabled, "Too many attempts. Try again in 60 seconds.", counted down); caps lock (the caps lock arrow and "Caps Lock is on"). The line under the field keeps its height when empty, so nothing moves, and it is a status: a screen reader hears a refusal. No shaking: the line and the border say it (a shake could be added behind a setting, off by default; it is not built).
- **The keyboard alone.** The field is mounted in every state and keeps the focus. Typing goes to the field; on B's clock the first key brings the field and lands in it (GNOME's rule: no key is lost). Left and Right, while the field is empty, choose the person before or after (with text in the field they move the caret). Return submits. Escape empties the field, and with the field empty goes back: in A to the row with nobody chosen, in B to the clock, in C to the first person. The people's buttons take no keyboard focus; assistive technology presses them as buttons. A press on one, like any press outside a field, takes the keys from the field (the framework's rule today: a field keeps the focus only through presses on focusable things), and a press on the field gives them back; macOS's login window keeps the keys in the field after a press on a person, and the shell should too, which needs a way to give a field the focus from the app (section 7, item 8). At rest (B's clock, A with nobody chosen) the field is drawn at 1% opacity rather than 0: our renderer leaves a field drawn at 0 out of the focus, and the next key would be lost (found by the behaviour check).
- **Never stuck.** Power (Sleep, Restart, Shut Down), accessibility (screen reader, larger text, high contrast, on-screen keyboard) and the keyboard layout sit in a pill at the bottom end in every state, the field's lockout included; the network and the battery in a pill at the top end, saying their state and opening nothing. On a screen with rounded corners the pills move in from 24 pt to 24 pt plus 0.6 of the radius (37 pt at 22).
- **Nothing of a session.** No notification, no media, no app names; only that a session is open. That is macOS's rule, the strictest of section 1.
- **No motion but the background's.** Each state appears whole in its first frame; nothing changes on hover; a press is not animated. Hover was weighed for the people's pictures (the owner's rule is a principle, not a ban, since 2026-12-18): the ring says who is chosen and the keyboard's ring says where the keys are, and a third look under the pointer would compete with both, so there is none. That is the one place hover was considered; nothing on the screen uses it.

### A: the row

The clock at the top tenth; the people in a row with their tops at 40% of the height; the field under the chosen person, centered on them (kept 24 pt inside the screen's edges). Close to macOS's login window before 2023 and the consoles' "who is using" screens. It shows everyone at once and chooses in one press; the field moves with the choice, which ties it to its person. Its weakness is many people: the row shrinks the pictures, then pages.

### B: the clock first

The clock and the date alone at the middle (128 pt), "Press any key or click to sign in" near the bottom; a key, a press anywhere, or an arrow brings the chosen person at 128 pt with the name and the field under them, and the others at 32 pt in a row at 80% of the height. Windows, GNOME and iPadOS. The calmest resting screen and the best for showing the background, at the cost of one step, which typing hides (the key lands in the field).

### C: one person first

The clock at the top tenth (96 pt) and, at once, the last person at 96 pt with the field focused under them; the others at 32 pt under the field. From the research (section 3): no curtain, the field ready, others one arrow away. Suited to a machine one person uses most of the time, which is most machines.

## 5. The animated backgrounds

Both are drawn by our renderer with what it can do today (`kit/docs/backend.md`): fills, linear gradients, circles, a soft shadow, opacity, and the renderer's own loops (a slide back and forth by a share of the element's size over a period, an opacity pulse from 1 to 0.5 and back). No change to the renderer. The interface does no work per frame: once drawn, the motion is the renderer's alone. Each takes the color, a speed (the periods are divided by it: 0.5, 1 or 2) and a density (low, medium, high), and `isFrozen` draws the same picture with every loop off: that is the static fallback.

- **Light bands** (`bandsBackground.tsx`), in the manner the owner named. A vertical gradient of the color mixed 74 to 90% toward black. Two to four crests of light: each the top of a circle three to four screens wide (the renderer has no free curve and no radial gradient, and a rotation set on the first drawing's straight bands did not draw, so the curves are circles), filled with a gradient from the color lightened 45% at its edge, at 30 to 42% opacity, to clear 320 pt below; each drifts 2 to 4% of its own size sideways and 1% up and down over 29 to 53 s. Three hairline threads (1.25 pt, the color lightened 80%, at 30 to 50%) along the edges of other such circles, drifting over 37 to 59 s. Three large out-of-focus glows (circles of 12 to 20% of the width, each with a soft shadow as wide as itself) drifting over 31 to 43 s, off by default for what they cost (below). And 24, 60 or 140 particles of 1.5 to 4 pt, white at 35 to 85%, rising 60 to 220 pt and swaying up to 40 pt over 10 to 28 s, each twinkling over 2.5 to 6.5 s. The crests sit in the lower half, under the names and the field rather than behind the clock.
- **Dunes** (`dunesBackground.tsx`), ours. A dusk sky (the color 92% toward black at the top to 55% near the horizon), four ridges of hills (tops of circles 2.4 to 4 screens wide, each darker than the one behind, a lighter rim at the crest) drifting sideways 1.5 to 3.5% over 44 to 96 s, the nearer faster, so that depth shows by parallax; a low moon with a soft halo rising and sinking over 60 s; 20, 50 or 110 stars twinkling over 3 to 9 s in the upper half. Calmer than the bands: above the horizon only the stars change.

Why neither distracts, after section 2.3: periods of 10 s and more for anything large, travel of a few percent of the screen, no hard edge but the thin threads and the moon, dark where the text sits, tens of particles rather than hundreds, each dim.

### What they cost

Measured with `tests/bench/lock_frames.mjs` on the remote build machine, in the workflow's Fedora container, on 2026-12-18. That container has no GPU: the renderer draws through Mesa's software GL ("default") or its own CPU painter (`RUNE_CPU_FIRST=only`), into a headless compositor at about 50 frames a second. So these are what a software renderer makes of it; a laptop's GPU was not measured. "Frame" is the median and 95th percentile of the update (view, layout, paint) plus the encode (the painter's work) per drawn frame; "cores" is the canvas process's processor time over the same 4 seconds, in cores; medium density unless said.

| Background | Size | Frames a second | Frame, median / p95 (ms) | Cores |
| --- | --- | --- | --- | --- |
| Light bands, glows breathing (first drawing) | 1920 by 1080 | 49.9 | 6.35 / 7.27 | 3.29 |
| Light bands, without glows | 1920 by 1080 | 48.7 | 3.28 / 5.04 | 0.30 |
| Light bands, high density, without glows | 1920 by 1080 | 47.0 | 3.24 / 4.89 | 0.30 |
| Light bands, glows breathing | 2560 by 1440 | 46.4 | 5.70 / 6.02 | 2.93 |
| Light bands, without glows | 2560 by 1440 | 49.1 | 2.86 / 3.31 | 0.15 |
| Dunes | 1920 by 1080 | 47.7 | 3.53 / 5.10 | 0.39 |
| Dunes, high density | 1920 by 1080 | 46.9 | 4.17 / 6.69 | 0.71 |
| Dunes | 2560 by 1440 | 48.1 | 3.98 / 5.71 | 0.27 |
| Light bands, glows breathing, CPU painter | 1920 by 1080 | 48.4 | 6.32 / 6.64 | 3.38 |
| Light bands, without glows, CPU painter | 1920 by 1080 | 47.5 | 3.92 / 5.50 | 0.35 |
| Dunes, CPU painter | 1920 by 1080 | 47.9 | 3.52 / 5.12 | 0.41 |
| Any background, still (the fallback) or the wallpaper | both | 0 | none drawn | 0.00 to 0.04 |

A second measurement the same evening, with the glows still (no opacity loop on them; they only drift), the same container:

| Background | Size | Frames a second | Frame, median / p95 (ms) | Cores |
| --- | --- | --- | --- | --- |
| Light bands, glows still | 1920 by 1080 | 49.1 | 5.39 / 7.33 | 1.16 |
| Light bands, without glows | 1920 by 1080 | 49.2 | 3.66 / 5.65 | 0.33 |
| Light bands, glows still | 2560 by 1440 | 48.1 | 3.76 / 8.82 | 1.27 |
| Light bands, without glows | 2560 by 1440 | 47.7 | 2.58 / 3.26 | 0.13 |
| Light bands, glows still, CPU painter | 1920 by 1080 | 48.8 | 5.49 / 7.47 | 1.16 |
| Light bands, without glows, CPU painter | 1920 by 1080 | 47.0 | 1.52 / 4.49 | 0.14 |

The machine's load average stayed between 0.3 and 1.7 during the second set and up to 4 during parts of the first (another job shared the machine then); the numbers between the two sets agree within about 0.1 core where they measure the same thing.

What this says:

- **Every frame is well inside its budget** (16.7 ms at 60 Hz) even in software, and a still background costs nothing at all: no frame is drawn while nothing moves.
- **The soft shadows were the cost.** The glows of the first drawing, three circles whose soft shadows breathed (an opacity loop), took ten times the processor of the rest of the picture together, on both software painters: about 3.3 cores against 0.3. Still glows that only drift cost about 1.2 cores: a soft shadow redrawn as it moves is the expensive thing, and its opacity changing every frame trebles it. So the glows are off by default (the live entry's glows knob turns them on), and the bands without them cost what the dunes cost, 0.1 to 0.35 cores. A soft glow is the first thing a shader would make cheap (below).
- **Density and size matter little** in software: high density adds about 0.3 cores to the dunes and nothing measurable to the bands; 2560 by 1440 costs no more than 1920 by 1080 here (the painters' work is dominated by what moves, not by the area).
- **0.3 cores is still not free** on a battery: about a third of one processor core, continuously, while the screen is on and locked. On a GPU the same picture should be a few full-screen passes a frame (section 2.4), not measured.

### How it stops

- **The screen off or asleep**: nothing is drawn, so nothing runs (the compositor stops asking for frames; to be confirmed in a real session).
- **Reduced motion** (the user's or the sign-in screen's accessibility setting): the frozen picture, at once, not a slower loop.
- **On battery**: the frozen picture by default, given the cost above in software and until a GPU is measured; on mains power the motion. An option to keep the motion on battery can come later.
- **After a while**: macOS lets its aerial come to rest on a still frame. Proposed: the motion plays for a minute after the screen comes on or after the last input, then the background settles on its still picture, until the next input; nothing is lost and the cost is bounded. Not built.
- **At sign-in**: the background stops before the session starts; it is never drawn behind a session.

### What a shader would give

Not built, for the coordinator to decide. A full-screen fragment shader in the renderer (one draw of a rectangle running a small program of our own per pixel) would give: true free curves and ribbons with lighting (the PS5's lit, bending sheets), radial and mesh gradients (soft glows without shadows, the phones' flowing gradients), and an additive blend for light; all in one pass whose cost is fixed by the screen's size rather than by the number of elements, and which can be drawn at a lower resolution and frame rate (section 2.4). What it needs: an element kind or style that names a shader from a small set we ship (not arbitrary code from apps), with a few numeric parameters (colors, time, speed) passed each frame, drawn by the GPU painter and with a CPU fallback that draws its still picture; the renderer's loop clock as its time. The light bands as drawn here stay as the fallback.

### The dust, drawn by our own GPU code (T223)

The light bands were judged a first try, far from a console's backgrounds. The dust is drawn instead by a small GPU program of ours, on the renderer's own device, as a `scene` element (`kit/docs/scenes.md`; `kit/crates/backend-rune/src/scene.rs` and `scene/dust.wgsl`). No change to the renderer and no new dependency: the renderer already hands a compositor its device, queue and command encoder every frame and places an effect slot in paint order, and WGSL is translated to Metal, Vulkan or GL by the renderer's own wgpu. A Rust 3D engine (Bevy's renderer, the one that can share a device) would bring its whole scheduling system for one quad; a JavaScript engine under Node (three.js with a WebGPU or WebGL binding) would bring a second GPU stack of about 20 MB per platform and copy each frame through the processor (8 MB a frame at 1920 by 1080). No copyleft licence was found in any of them; none is added.

- **The simulation.** 3,000 to 26,000 grains (density 0 to 1; 14,500 at medium), each placed from its index alone in the vertex program: no state is kept between frames, so a position is a function of time and the picture of any moment can be drawn directly (the four moments entry; the still picture). Each drifts on a slow wind and is swirled by an analytic curl of three octaves of plane waves (a divergence-free flow, after Bridson's curl noise, so grains swirl without bunching or thinning), wraps in a box around the camera with a fade at the seam, and glints as it turns.
- **The camera.** A perspective camera that sways a little, its focal plane drifting between about 2.3 and 4.1 units over five minutes. Depth of field by the thin-lens circle of confusion: each grain is a disc of radius `sqrt(r0² + coc²)` at sub-pixel position, its light divided by its area so a blurred grain keeps its energy (bokeh are larger and fainter, not brighter).
- **Light.** Grains are added into a half-float target (`Rgba16Float`) of the element's size, then composed over a deep gradient of the color with a soft shaft from the upper left and a pool at the lower right, a vignette, a tone curve with a soft shoulder, the target's own encoding, and a triangular dither of one step against banding. The middle column, from the top to near the bottom, is held back (the grains at 38%, the light at 60%): the clock, the names and the field sit on calm dark.
- **Time, not frames.** The scene's time is the renderer's frame clock in seconds times the speed. Recorded on the macOS test VM (Metal, 1920 by 1080, medium): 193 frames in 3.2 s, frame interval median 16.7 ms, 95th percentile 19.9 ms, longest 20.7 ms; computed from those frame times, two grains move 0.09 to 0.17 px a frame (median 0.12 and 0.14) at a steady 7.2 and 8.3 px/s, their fractional positions running through every value (0.14, 0.30, 0.43, 0.57, 0.70, 0.84, 0.96, 0.12, ...): motion between pixels, without snapping.
- **Stopping.** With no GPU, or with a software one (llvmpipe and the like), with `time` given (reduced motion, battery, the frozen picture), or at speed 0, one still picture is drawn and no further frame is asked for. The CPU painter draws a flat color near the scene's own.

What it costs, measured on 2026-12-19:

- **On a GPU** (the macOS test VM, its paravirtual Metal GPU, 1920 by 1080, medium): 60 frames a second steady (interval median 16.7 ms, longest 20.7 ms), the processor's part of a frame 0.26 ms to encode and 0.09 ms to update (median). The VM reports no GPU use, so the GPU's own time is not measured; a laptop's real GPU is the judge of both look and cost.
- **On a software GPU** (the build machine's llvmpipe, 1920 by 1080): one still frame (5.7 to 7.6 ms) and then nothing; 0.01 to 0.12 cores over the 4 s, against 0.15 for the light bands moving without glows.
- **On the other backgrounds**: a window that can draw scenes costs nothing measurable when it shows none (light bands, llvmpipe, in one run: 1.39 to 1.51 ms to encode a frame with the compositor attached, 1.29 to 1.38 ms without).

On Linux the canvas's pictures are taken with the CPU painter first, so a scene there is its flat color or its software still, depending on whether the renderer has moved to the GPU when the picture is taken; the scene's look is judged on macOS.

### The gold (T232)

The owner, on the dust: much better than the first try; keep it, and try another with more of a gold look and shinier particles, the time inside the scene with particles in front and behind it, rays that move, and a slight move through the particles at sign-in as the desktop zooms in. The reference was a 40 s concept video of a console's start screen. The first gold (a fan of four beams wandering each on its own, flakes parting around the digits, a fixed cream-gold palette) was judged by the owner on 2026-12-21: the shimmer is liked, but the color should follow the chosen person again as the dust's does; the rays look arbitrary in their places and sizes, not like real sunlight; nothing should react to the time (no change to the flakes' paths), flakes should pass in front of it and behind it, and the time should not be flat white but lit like a part of the scene; and some particles should be much closer to the camera, as in the reference. This section is the second gold, built on that.

**What the reference shows, looked at again frame by frame** (a still every second and runs of consecutive frames; the video itself is kept out of the repository):

- **The light.** One source, just above the top edge about a sixth of the way in from the left. A bundle of wide soft shafts fans down and to the right from it, with finer streaks of brighter and dimmer light inside the bundle and a defined outer edge on its left; it fades by about half the height. Over the 40 s it barely moves.
- **The ground.** A lifted warm gray (about #2c292e in the middle, #50 to #60 on the lit left), a lighter band of mist along the bottom, blue-black in the far right corner (about #0b0c16). Its median brightness is about 54 to 67 of 255.
- **The particles.** Every one is an out-of-focus disc, in three depths: far, tiny discs of 3 to 8 px in a river rising to the right; mid, discs of 10 to 40 px in cream, pale olive, white, taupe and rust; near, a few huge faint discs of 200 to 500 px that fade in and out over two or three seconds.
- **The pace.** The discs drift only a few pixels a second. What moves is their brightness: each brightens and dims over half a second to a second and a half, the brightest reaching white.
- One large rust disc with a colored fringe stays nearly still: a lens's ghost.

**What we take**: one light whose shafts open from a point above the top-left, slow and almost still; a lifted ground lit on the side of the light and dark in the far corner, with mist along the bottom; three depths, the near ones large faint discs that come and go; sparkle as brightness changing, not as speed. **What we do not take**: its palette (ours follows the person's color), the lens's ghost, and its wholly blurred mid field (ours keeps the field around the clock in focus, so that the flakes read as flakes of metal and the clock as standing among them).

The gold is a second scene beside the dust (`gold`, `kit/crates/backend-rune/src/scene/gold.rs` and `gold.wgsl`; the numbers in `kit/docs/scenes.md`); the dust is unchanged.

- **Color.** The palette follows the chosen person's color, as the dust's does: changing the person changes the scene's color. It is worked out in Oklab from the color's hue, so that every color gives the same richness: the metal at a lightness of 0.74 and a chroma of 0.05 to 0.13 in that hue, the light at 0.94 and the flares at 0.975 with little chroma (near white, a trace of the hue), the ground at 0.25 with a chroma of at most 0.026 (neither muddy nor bright), and an accent at a neighbouring hue for one flake in seventeen. A gray takes a warm hue. Unit tests check every color of the prototype's people and the old gold for these bounds and that the hue is kept.
- **The light is one thing.** One direction toward the light, from beyond the top of the picture toward its left and behind the scene, swaying by a few degrees over minutes. Between it and the scene is something with gaps; how much light reaches a place is that occluder's pattern, read in the light's own plane, so that every point on one line of light gets the same answer: a shaft is a straight tube in space, all the tubes are parallel, and on the screen they open out from the light's point as sunlight does in perspective. Their widths and the gaps between come from the pattern, irregular but coherent, with soft edges and finer streaks inside, and they move together, slowly, when the light sways. The same answer decides three things: the shafts in the air (the pattern integrated along each view ray, brightest looking toward the light by forward scattering, denser in a mist near the floor, fading with distance; never a uniform band), which flakes are lit and which of those flare (a flake in the shadow between shafts is dim and never flares), and the light on the time. Three occluders, the live entry's light knob: **broad shafts, as through a window's frame** (the pick, closest to the reference), **many fine shafts, as through leaves**, and **one wide beam**.
- **The time stands in the scene, and nothing reacts to it.** Nothing in the flakes' motion depends on the clock: their paths are the same with it and without it. The time is drawn by the scene's front layer as a surface standing in the air at the clock's depth: lit by the same light (brighter where a shaft falls across it, dimmer in the shadow between shafts), tinted by the palette, its edges that face the light catching it, with a little of the flakes' glow on it; flakes nearer than it pass truly in front of it, those deeper pass behind. The time stays a real text element of the interface: laid out by it, in the accessibility tree with its value ("10:24"), in its font and size, at the legibility rules; the scene takes its shape (a mask repainted by the renderer when the glyphs change, once a minute) and, for each frame, the interface's own glyphs of that element are left out so that only the lit surface is seen. This was chosen over shading the interface's text from outside (the interface would have to repaint the text with the scene's light every frame, which is per-frame work in the interface) and over the earlier rule of holding flakes off the digits (the owner asked for flakes really in front). Legibility: the surface is brightened where needed to keep 4.5:1 against what is behind it, the ground, the shafts and the flakes lit in them; what passes in front is small or out of focus, faint, and gone in seconds. Without a GPU, or with a software one: the plain white time over the ground's color, as before. With reduced motion, on battery, or settled after a minute: the still picture, the time still lit as at that moment.
- **Depth.** Three bands, as in the reference. Twelve motes near the lens (0.3 to 1.05 units from the camera, against 2.6 for the clock), drawn through a wide aperture as large faint discs of a lens's blur (flat, a slightly brighter rim, a soft edge, a fringe of color on the largest, most of them 150 to 400 px across at 1440 by 900); each keeps to its own band of the picture's height, crosses it faster than the rest by parallax, and is seen for about a third of a cycle of 16 to 30 s, fading in and out over a few seconds, so a disc lies over the clock or the field for a few seconds at a time, and faintly. The mid field around the clock's depth is in focus (the focal plane drifts a little around it); the far field is small and dim, lifted enough to read as points of light.
- **Signing in: an exception to "no entrance animation".** When the password is accepted, the camera moves forward through the flakes (0.7 s, eased in and out; the near flakes grow, blur and streak outward as they pass), the lock screen fades out on the renderer's own curve, and the desktop behind it scales in from 94% to 100% on the same curve. This is a listed exception to the rule that screens appear whole (design/README.md): the owner asked for it, it is the one moment the user is leaving one place for another, and it is short. Starting smaller was chosen over starting larger: moving forward, what is ahead grows toward you; a desktop shrinking into place reads as falling back. Both stay in the canvas's knob. The interface sends one commit; the scene runs the move from its own clock and the fade and scale are the renderer's transitions. Reduced motion: the fade alone, the desktop at its size. Without a GPU: the plain ground, the fade. Unchanged by this round.

Measured on 2026-12-21:

- **The flakes ignore the clock.** Stills of the scene at 40, 60 and 140 s with the time and with an empty clock, at scales 1 and 2, differ in no pixel outside the clock's box; a unit test checks that the only numbers the scene reads differently with a shape are the shape's own (its place and that there is one), none of which the flakes read.
- **The time's contrast.** Against what is behind it with the small flakes set aside (each pixel inside a digit, three pixels in from its edge, against the median of the scene without the clock over 21 px around it): median 4.9 to 5.3; at its dimmest 2.7 at 40 s and 2.9 at 60 s, where the digits are already white over a shaft full of lit flakes, and 4.4 at 140 s. The rule held by the shader, 4.5:1 against the ground, the shafts and an allowance for the lit flakes, holds everywhere the shader can see; where the flakes behind are denser than the allowance, the digits are as bright as they can be. At 128 pt the time is large text, whose rule is 3:1: below it are 1.2% of the digits' pixels at 40 s, 0.8% at 60 s and none at 140 s (at scale 2: 1.3%, none and none; the dimmest 2.4), each in a small patch over a cluster of lit flakes that moves on.
- **What it costs, on a GPU** (the macOS test VM's paravirtual Metal GPU, the live canvas, 4 s each): medium density at 1920 by 1080, 60 frames a second (interval median 16.7 ms, 95th percentile 19.6, longest 20.1), the processor's part 0.32 ms to encode and 0.09 ms to update a frame, 0.09 cores; high density, the same rate, one frame of 36 ms in the four seconds; 2560 by 1440, the same rate, longest 20.4 ms; the whole live screen with both layers and the time drawn by the scene, 60 frames a second, longest 22.7 ms, 0.08 cores. Still, one frame and nothing after. The VM reports no GPU time, so the GPU's own cost is not measured; a laptop's real GPU is the judge.

On the canvas: the live entry's gold (with knobs for the light, the rays' strength, the shine, the sign-in's length, the camera's travel, the desktop's start, a moment to hold the move at, and reduced motion), "the scene in each person's color", "the rays, three ways", "the clock in the light, at four moments" and "near, mid and far".

## 6. Recommendation

1. **Design C, with B's resting screen after a minute.** C puts the field under the last person at once (nothing to press, no key lost) and keeps the clock large; the others are one arrow away. After a minute without input it rests as B's clock alone, so the background is seen; any key brings C back with the key in the field. A is the best when several people share a machine equally and stays available as a setting if the owner wants one (the account card knows how many people there are).
2. **Light bands, without the breathing glows, as the default animated background**, in the chosen person's color, with the dunes as a second choice; the person's own wallpaper (blurred and dimmed) as the other default. Frozen on battery and with reduced motion, and settling after a minute.
3. **Beyond ten people, a list**, not a paged row: a scrolling column of names with small pictures at the start side (ChromeOS from seven, GNOME's list), the chosen one large in the middle. Not built here; it belongs to the sign-in screen of a machine shared that widely, which is rare.
4. **Attempt delays as Apple's** (none for the first three, then 1, 5, 15 minutes, 1, 3 and 8 hours), counted down under the field, the power menu always there. The prototype's five refusals and 60 seconds are placeholders. The actual limits are the base system's (section 7).
5. **No hover anywhere on this screen**, no shake, no transition between B's clock and the field (one could be put behind a setting that is off).

## 7. For the OS coordinator: what the screen needs from the base system

Proposals only; Q65 is the base system's.

1. **People, before sign-in** (D111's account cards): for each person, an id, the full name, the picture (or none), the language and keyboard layout (applied when the person is chosen, before a key is typed), the accessibility needs (applied when chosen: the screen reader, larger text, high contrast), whether a session of theirs is open now (D22: the "Signed in" line), and which person was last signed in on this machine (C's first person). Ordered: last signed in first, then by name.
2. **The check of the secret, as states**: started; accepted (with the session to switch to or to start); refused; refused and now closed for N seconds (with N, so the screen counts down); needs another factor or the recovery key (D120: the TPM refused, a moved disk); the account service unavailable (the screen says so and keeps power and accessibility working). The screen never sees the secret after handing it over, and never learns why a refusal happened beyond those states.
3. **Attempt limits and delays** decided by the base system, not by the screen, and kept across a restart (so that restarting does not reset them).
4. **Caps lock and the keyboard layout** as state the screen reads (the layout list from shared config or the image's defaults, D30).
5. **What may be shown before sign-in**: the time and date, the battery, the network's name and strength (D35: networks are shared), the list of people and the "signed in" fact, nothing else. No notifications, no media, no app names, no session's windows (the lock screen of a session is drawn by the compositor over it, not as a picture of it).
6. **Power from the screen**: sleep, restart and shut down allowed from the sign-in screen and the lock screen without signing in (the "never stuck" rule), with the usual check that another person's open session is warned about (macOS and GNOME ask when someone else is signed in).
7. **Reduced motion and power state** for the sign-in screen: a machine-level reduced-motion choice (from any account card that asks for it, or the image's default), whether the machine is on battery, and the screen's on and off, so the background can freeze and stop.
8. **Two framework items, for the kit coordinator** (not the base system's, listed here so they are not lost). A field's focus from the app: a person chosen by a press must leave the keys in the password field, and today a press on anything that takes no focus takes the focus from the field, and a field mounted again with `shouldAutoFocus` after such a press did not take it back (tried in the behaviour check). And the secure field's accessible name: our renderer's secure field does not carry its name to the accessibility tree (seen in the behaviour check: a plain field has its name, the secure one has none); the prototype names it through a group around it. A screen reader at the sign-in screen must hear "Password for Mei Tanaka" on the field itself.

## 8. The proposed questions for the owner

Not sent; the coordinator sends them after looking at the entries.

**Q1. Which lock screen layout?** (Canvas: "Lock screen (compare)", the Design switch.)
- C: one person first: the clock, and the last person's field ready at once; others one arrow away. Rests as the clock alone after a minute. *(Recommended.)*
- A: everyone in a row, the field under the chosen one, the clock above.
- B: the clock alone first; a key or a press brings the person and the field (the key typed lands in it).

**Q2. Which animated background, and when does it move?** (Canvas: the Background switch, and the speed and density knobs.)
- Light bands, in the person's color; still on battery and with reduced motion, and settling to a still picture a minute after the last input. *(Recommended.)*
- Dunes, the same rules.
- Both offered, the person chooses; wallpaper by default.
- Neither for now: the person's wallpaper only, until the renderer can draw a background with a shader (section 5).

## 9. Not checked

- How the backgrounds look and feel at full speed on a real display, and what they cost on a GPU: only pictures (frozen) and software painters in a headless container were seen. The live entry in the canvas is where the owner judges the motion.
- Whether a rotation set on an element draws (the first light bands were rotated and drew straight); not investigated, the curves were made another way.
- The behaviour check (`lock_checks` in `apps/prototypes/test/behaviour.py`, run on candidate A with three people) covers choosing by the arrows and by a press, typing into a secure field, a refusal announced, Escape going back, the accepted password, the background hidden and taking no press. B's and C's keyboard paths are the same code and were tried only through the pictures.
- The prototype's window at start: the field asked for the focus as it appeared, and the behaviour check found nothing focused until a press or a key (the window may not have had the keyboard yet in the headless session); it is recorded in the check's output, not judged.
- The research's estimates (section 1, marked).
