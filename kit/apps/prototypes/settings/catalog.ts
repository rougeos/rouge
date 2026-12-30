// Every setting the Settings prototype shows, in one place (T372): the "things" (Wi-Fi, Display,
// Backup...), each a list of groups of settings, each setting with its words, its control and the
// other words a person searches it by. The panes draw their rows from here, search indexes it,
// and the test of the candidate structures (test-list.ts) counts the steps to each setting from
// it. This is the shape the real app's index needs: each pane registers its settings with these
// fields (AREAS.md, "Search").
//
// What is fake: every value is a made-up starting value; nothing reads or writes the system.
import type { Icon } from "@rouge-kit/icons";
import { bell, bot, clock, globe, heartPulse, image, info, layoutGrid, moon, mouse, network, panelBottom, rotateCcw, user, users, volume2, wifi } from "@rouge-kit/icons";
import {
  accessibilityGlyph, accountsGlyph, appearanceGlyph, backupGlyph, bluetoothGlyph, displayGlyph, driveGlyph, handGlyph, keyboardGlyph,
  powerGlyph, printerGlyph, trackpadGlyph, updateGlyph,
} from "./glyphs.ts";

//
// Types.
//

export type ThingId =
  | "wifi" | "bluetooth" | "network" | "printers" | "display" | "appearance" | "wallpaper" | "desktop" | "sound" | "notifications"
  | "keyboard" | "trackpad" | "mouse" | "language" | "you" | "people" | "accounts" | "backup" | "updates" | "apps" | "privacy" | "agents"
  | "battery" | "batteryHealth" | "sleep" | "storage" | "reset" | "accessibility" | "about" | "appDefaults" | "agentAccess" | "agentUsage" | "agentAway" | "time";

/** A tile's color, after the app icons' palette (kit/design/app-icons.md on T224's branch). */
export type Hue = "red" | "orange" | "amber" | "green" | "sea" | "cyan" | "sky" | "blue" | "indigo" | "violet" | "pink" | "silver" | "graphite";

export type Control =
  | { readonly kind: "switch"; readonly value: boolean }
  | { readonly kind: "select"; readonly options: readonly string[]; readonly value: string }
  | { readonly kind: "segmented"; readonly options: readonly string[]; readonly value: string }
  | { readonly kind: "slider"; readonly value: number; readonly ends: readonly [string, string] }
  | { readonly kind: "button"; readonly label: string; readonly isDestructive?: boolean }
  | { readonly kind: "link"; readonly value: string }
  | { readonly kind: "info"; readonly value: string }
  | { readonly kind: "custom" };

export interface Setting {
  readonly id: string;
  readonly title: string;
  readonly description?: string;
  readonly control: Control;
  /** Other words a person uses for it: synonyms, other systems' names, the task in their words. */
  readonly also?: readonly string[];
  /** It sits one step further in than its group (inside a list's row: an app's page, a network's). */
  readonly isDeeper?: boolean;
  /** Shown only on a computer with a battery. */
  readonly needsBattery?: boolean;
  /** Shown only on a computer known to have none. */
  readonly needsNoBattery?: boolean;
}

export interface SettingGroup {
  readonly title?: string;
  readonly footnote?: string;
  /** Its title on a computer with no battery, where the usual one says nothing there. */
  readonly titleWithoutBattery?: string;
  readonly items: readonly Setting[];
}

export interface Thing {
  readonly id: ThingId;
  readonly title: string;
  readonly icon: Icon;
  readonly hue: Hue;
  /** What a row that links to it says under its title. */
  readonly summary: string | undefined;
  /** How many of its groups a room shows before "All … Settings" (the most used first). */
  readonly essentials: number;
  readonly groups: readonly SettingGroup[];
  readonly also?: readonly string[];
}

//
// Constants.
//

const on = (value = true): Control => ({ kind: "switch", value });
const off = (): Control => ({ kind: "switch", value: false });
const select = (value: string, options: readonly string[]): Control => ({ kind: "select", options, value });
const segments = (value: string, options: readonly string[]): Control => ({ kind: "segmented", options, value });
const slider = (value: number, ends: readonly [string, string]): Control => ({ kind: "slider", value, ends });
const button = (label: string, isDestructive = false): Control => ({ kind: "button", label, isDestructive });
const link = (value = ""): Control => ({ kind: "link", value });
const infoValue = (value: string): Control => ({ kind: "info", value });
const custom: Control = { kind: "custom" };

// On two pages, last on each (owner, T372: "let's just duplicate the "languages you type in section" in
// both "Keyboard" and "Language & Time", at the end in both cases."): one group, so one set of values.
const TYPING_LANGUAGES: SettingGroup = { title: "Languages You Type In", footnote: "Control-Space goes to the next one, and the menu bar shows which is on.", items: [
  { id: "kb.addLayout", title: "Add a Language", control: button("Add…"), also: ["add keyboard", "add layout", "new language", "german keyboard", "french keyboard", "spanish keyboard"] },
  { id: "kb.layouts", title: "Languages You Type In", control: custom, also: ["keyboard language", "keyboard layout", "layout", "azerty", "qwertz", "input source", "input method", "typing method", "pinyin", "hangul", "chinese", "korean", "dvorak"] },
] };

export const THINGS: readonly Thing[] = [
  {
    id: "wifi", title: "Wi-Fi", icon: wifi, hue: "blue", summary: "Home Network", essentials: 2, also: ["wireless", "internet", "wlan"],
    groups: [
      { items: [
        { id: "wifi.on", title: "Wi-Fi", control: on(), also: ["turn off wifi", "airplane"] },
        { id: "wifi.known", title: "Known Networks", control: link("6"), also: ["forget network", "saved networks"] },
        { id: "net.signInPages", title: "Help With Public Wi-Fi", description: "Opens a café or hotel network’s sign-in page for you.", control: on(), also: ["captive portal", "sign-in pages", "hotel wifi", "public wifi", "login page", "connectivity check"] },
      ] },
      { title: "Networks in Range", items: [
        { id: "wifi.networks", title: "Networks", control: custom, also: ["connect to wifi", "join network", "hotspot", "no internet", "wifi password"] },
      ] },
    ],
  },
  {
    id: "bluetooth", title: "Bluetooth", icon: bluetoothGlyph, hue: "blue", summary: "2 connected", essentials: 2, also: ["devices"],
    groups: [
      { items: [
        { id: "bt.on", title: "Bluetooth", control: on() },
        { id: "bt.pair", title: "Pair a New Device", control: button("Pair…"), also: ["pair headphones", "add device", "connect headphones", "game controller"] },
      ] },
      { title: "Your Devices", items: [
        { id: "bt.devices", title: "Devices", control: custom, also: ["headphones", "earbuds", "speaker", "connected devices", "disconnect"] },
      ] },
    ],
  },
  {
    id: "network", title: "Network", icon: network, hue: "sky", summary: "VPN off · 2 folders", essentials: 2, also: ["network", "ethernet"],
    groups: [
      { title: "Wired", items: [
        { id: "net.ethernet", title: "Ethernet", control: infoValue("Not Connected"), also: ["cable", "lan"] },
        { id: "net.proxy", title: "Proxy", control: link("None") },
      ] },
      { title: "Remote Access", items: [
        { id: "net.vpn", title: "VPN", control: link("Off"), also: ["vpn", "work network", "tunnel"] },
        { id: "net.private", title: "Reach Your Devices From Anywhere", description: "Your computers and phones work as if they were at home, through a service such as Tailscale.", control: link("Not Set Up"), also: ["private network", "tailscale", "mesh", "zerotier", "wireguard"] },
      ] },
      { title: "Shared Folders", footnote: "Folders on other computers and network drives, as places in Files.", items: [
        { id: "net.shares", title: "Shared Folders", control: link("2"), also: ["nas", "smb", "server", "network drive", "windows share"] },
        { id: "net.connectShare", title: "Connect to a Shared Folder", control: button("Connect…"), also: ["connect to server", "map network drive"] },
      ] },
    ],
  },
  {
    id: "printers", title: "Printers", icon: printerGlyph, hue: "graphite", summary: "Office Printer", essentials: 2, also: ["scanner", "print"],
    groups: [
      { items: [
        { id: "printers.add", title: "Add a Printer", control: button("Add…"), also: ["add printer", "add scanner", "install printer"] },
      ] },
      { title: "Your Printers", items: [
        { id: "printers.list", title: "Printers", control: custom, also: ["default printer"] },
      ] },
    ],
  },
  {
    id: "display", title: "Screen", icon: displayGlyph, hue: "blue", summary: "Built-in Screen, default size", essentials: 1, also: ["display", "monitor", "displays"],
    groups: [
      { title: "Arrangement", items: [
        { id: "display.arrangement", title: "Arrangement", control: custom, also: ["two monitors", "second screen", "external display", "arrange displays", "multiple screens", "mirror", "rotate", "projector"] },
        { id: "display.main", title: "Main Screen", description: "Has the dock, and new windows open on it.", control: custom, also: ["primary display", "main display"] },
      ] },
      { items: [
        { id: "display.scale", title: "Size", control: custom, also: ["scale", "scaling", "resolution", "everything bigger", "more space", "zoom", "hidpi", "retina"] },
        { id: "display.brightness", title: "Brightness", control: slider(0.7, ["Dimmer", "Brighter"]), also: ["dim", "brighter screen"] },
        { id: "display.autoBrightness", title: "Adjust Brightness Automatically", description: "The screen and any keyboard light follow the light in the room.", control: on(), also: ["auto brightness", "automatic brightness", "ambient light", "light sensor", "keyboard light", "keyboard backlight", "backlit keys"] },
        { id: "display.refresh", title: "Refresh Rate", control: select("Adaptive", ["Adaptive", "120 Hz", "60 Hz"]), also: ["hz", "smooth"] },
        { id: "display.color", title: "Color", control: select("Automatic", ["Automatic", "Standard", "Wide"]), also: ["color profile", "srgb", "p3", "calibrate"] },
      ] },
      { title: "All Screens", items: [
        { id: "appearance.textSize", title: "Text Size", control: slider(0.5, ["Smaller", "Larger"]), also: ["bigger text", "font size", "larger letters", "small text", "readable"] },
        { id: "display.night", title: "Warmer Colors at Night", control: off(), also: ["night light", "night shift", "blue light", "eye strain"] },
        { id: "display.nightSchedule", title: "At Night Means", control: select("Sunset to Sunrise", ["Sunset to Sunrise", "Custom Hours"]) },
      ] },
    ],
  },
  {
    id: "appearance", title: "Appearance", icon: appearanceGlyph, hue: "graphite", summary: "Automatic, yellow accent", essentials: 1, also: ["look", "theme", "personalize"],
    groups: [
      { items: [
        { id: "appearance.mode", title: "Light or Dark", control: custom, also: ["dark mode", "night mode", "theme", "black background", "light mode"] },
        { id: "appearance.accent", title: "Accent Color", control: custom, also: ["color", "highlight color", "yellow"] },
      ] },
      { title: "Scroll Bars and Sidebars", items: [
        { id: "appearance.scrollBars", title: "Show Scroll Bars", control: select("When Scrolling", ["When Scrolling", "Always"]) },
        { id: "appearance.translucent", title: "Translucent Sidebars and Bars", control: on(), also: ["transparency", "blur"] },
      ] },
    ],
  },
  {
    id: "wallpaper", title: "Wallpaper", icon: image, hue: "cyan", summary: "Dunes", essentials: 1, also: ["background", "desktop picture"],
    groups: [
      { items: [
        { id: "wallpaper.picker", title: "Wallpaper", control: custom, also: ["background", "desktop picture", "change wallpaper", "photo on desktop"] },
        { id: "wallpaper.lock", title: "Same Picture on the Lock Screen", control: on(), also: ["lock screen picture"] },
        { id: "wallpaper.lockBlur", title: "Blur the Lock Screen’s Picture", control: on(), also: ["blurred lock screen", "sharp lock screen"] },
        { id: "wallpaper.own", title: "A Picture of Your Own", control: button("Choose…"), also: ["my photo", "own picture", "photo on desktop"] },
      ] },
      { title: "Collections", items: [
        { id: "wallpaper.collections", title: "Pictures", control: custom, also: ["landscape", "photos", "wallpaper collection", "my own picture"] },
      ] },
    ],
  },
  {
    id: "desktop", title: "Dock & Windows", icon: panelBottom, hue: "indigo", summary: "Dock at the bottom", essentials: 1, also: ["desktop", "taskbar", "multitasking"],
    groups: [
      { title: "Dock", items: [
        { id: "dock.size", title: "Size", control: slider(0.4, ["Smaller", "Larger"]), also: ["dock size", "taskbar size", "smaller dock"] },
        { id: "dock.autohide", title: "Hide the Dock Automatically", control: off(), also: ["hide dock", "hide taskbar"] },
        { id: "dock.position", title: "Position", control: segments("Bottom", ["Left", "Bottom", "Right"]) },
      ] },
      { title: "Windows", items: [
        { id: "windows.snap", title: "Snap Windows to Edges", control: on(), also: ["snapping", "split screen", "side by side"] },
        { id: "windows.tiling", title: "Tile Windows", control: off(), also: ["tiling"] },
        { id: "windows.menus", title: "Menus", control: select("At the Top of the Screen", ["At the Top of the Screen", "In Each Window"]), also: ["menu bar", "global menu"] },
      ] },
      { title: "Corners", items: [
        { id: "desktop.corners", title: "Screen Corners", control: link("Off"), also: ["hot corners"] },
      ] },
    ],
  },
  {
    id: "sound", title: "Sound", icon: volume2, hue: "pink", summary: "Over-Ear Headphones", essentials: 2, also: ["audio", "volume"],
    groups: [
      { title: "Output", items: [
        { id: "sound.output", title: "Play Through", control: select("Over-Ear Headphones", ["Built-in Speakers", "Over-Ear Headphones", "Living Room Speaker"]), also: ["output", "headphones", "speakers", "audio device"] },
        { id: "sound.volume", title: "Volume", control: slider(0.55, ["Quieter", "Louder"]), also: ["louder", "mute"] },
      ] },
      { title: "Input", items: [
        { id: "sound.input", title: "Record With", control: select("Built-in Microphone", ["Built-in Microphone", "Headphones Microphone"]), also: ["input", "mic", "microphone"] },
        { id: "sound.inputLevel", title: "Microphone Volume", control: slider(0.6, ["Quieter", "Louder"]), also: ["input level", "mic too quiet", "boost microphone"] },
      ] },
      { title: "Alerts", items: [
        { id: "sound.alert", title: "Alert Sound", control: select("Chime", ["Chime", "Pop", "Glass", "Bell"]), also: ["beep", "notification sound"] },
        { id: "sound.alertVolume", title: "Alert Volume", control: slider(0.4, ["Quieter", "Louder"]), also: ["alert too loud"] },
        { id: "sound.actions", title: "Play Sounds for Actions", description: "Emptying the trash, taking a screenshot.", control: on() },
      ] },
    ],
  },
  {
    id: "notifications", title: "Notifications", icon: bell, hue: "red", summary: "Do Not Disturb off", essentials: 3, also: ["alerts", "banners"],
    groups: [
      { items: [
        { id: "notif.dnd", title: "Do Not Disturb", control: off(), also: ["silence", "quiet", "mute notifications", "focus", "dnd"] },
        { id: "notif.dndUntil", title: "Until", control: select("One Hour", ["One Hour", "This Evening", "Tomorrow Morning", "I Turn It Off"]) },
        { id: "notif.quietHours", title: "Quiet Hours", control: link("10:00 PM to 7:00 AM"), also: ["schedule", "night"] },
      ] },
      { title: "Everywhere", items: [
        { id: "notif.previews", title: "Show Previews", control: select("When Unlocked", ["Always", "When Unlocked", "Never"]), also: ["hide message content"] },
        { id: "notif.lock", title: "On the Lock Screen", control: on() },
      ] },
      { title: "Apps", footnote: "An app asks before it sends its first notification.", items: [
        { id: "notif.apps", title: "Apps", control: custom, also: ["stop notifications", "app notifications", "turn off notifications", "too many notifications"] },
      ] },
    ],
  },
  {
    id: "keyboard", title: "Keyboard", icon: keyboardGlyph, hue: "graphite", summary: "Shortcuts, key repeat, spelling", essentials: 1, also: ["keys", "typing"],
    groups: [
      { items: [
        { id: "kb.shortcuts", title: "Shortcuts", control: link(), also: ["hotkeys", "key combination", "change a shortcut", "command or control", "ctrl", "cmd", "copy paste key"] },
        { id: "kb.repeat", title: "Key Repeat", control: slider(0.6, ["Slower", "Faster"]) },
        { id: "kb.caps", title: "Caps Lock Key", control: select("Caps Lock", ["Caps Lock", "Next Language", "Escape"]) },
      ] },
      { title: "Help While Typing", items: [
        { id: "kb.autocorrect", title: "Correct Spelling Automatically", control: on(), also: ["autocorrect", "spell check", "spelling"] },
        { id: "kb.capitalize", title: "Capitalize Sentences", control: on() },
        { id: "kb.learned", title: "Learned Words", control: link("14"), also: ["dictionary", "forget word"] },
        { id: "kb.dictation", title: "Dictation", control: off(), also: ["voice typing", "speech to text", "talk to type"] },
      ] },
      TYPING_LANGUAGES,
    ],
  },
  {
    id: "trackpad", title: "Trackpad", icon: trackpadGlyph, hue: "silver", summary: "Tap to click on", essentials: 1, also: ["touchpad", "pointer"],
    groups: [
      { items: [
        { id: "tp.tap", title: "Tap to Click", control: on(), also: ["tap", "click without pressing"] },
        { id: "tp.scroll", title: "Scroll Direction", control: segments("Natural", ["Natural", "Reversed"]), also: ["invert scroll", "reverse scrolling", "natural scrolling", "scroll wrong way"] },
        { id: "tp.speed", title: "Pointer Speed", control: slider(0.5, ["Slower", "Faster"]), also: ["cursor speed", "tracking speed", "sensitivity"] },
      ] },
      { title: "Clicks and Gestures", items: [
        { id: "tp.secondary", title: "Right Click", control: select("Two-Finger Click", ["Two-Finger Click", "Bottom Right Corner"]), also: ["secondary click", "context menu"] },
        { id: "tp.drag", title: "Tap and Drag", control: off() },
        { id: "tp.typing", title: "Ignore While Typing", control: on(), also: ["palm rejection"] },
        { id: "tp.scrollSpeed", title: "Scroll Speed", control: slider(0.5, ["Slower", "Faster"]) },
        { id: "tp.gestures", title: "Gestures", control: link("4 on"), also: ["swipe", "pinch", "three fingers"] },
      ] },
    ],
  },
  {
    id: "mouse", title: "Mouse", icon: mouse, hue: "silver", summary: "Scrolls the other way", essentials: 1, also: ["pointer"],
    groups: [
      { items: [
        { id: "mouse.speed", title: "Pointer Speed", control: slider(0.5, ["Slower", "Faster"]), also: ["mouse speed", "cursor speed", "faster mouse", "sensitivity"] },
        { id: "mouse.scroll", title: "Scroll Direction", control: segments("Reversed", ["Natural", "Reversed"]), also: ["mouse wheel", "invert scroll", "reverse scrolling"] },
      ] },
    ],
  },
  {
    id: "language", title: "Language", icon: globe, hue: "sea", summary: "English (US), United States", essentials: 2, also: ["region"],
    groups: [
      { items: [
        { id: "lang.primary", title: "Language", control: custom, also: ["system language", "translate interface", "locale", "change language"] },
        { id: "lang.region", title: "Region", control: select("United States", ["United States", "France", "United Kingdom", "Germany"]), also: ["country", "formats"] },
      ] },
      { title: "Formats", items: [
        { id: "lang.date", title: "Dates", control: select("12/31/2026", ["12/31/2026", "31/12/2026", "2026-12-31"]), also: ["date format"] },
        { id: "lang.week", title: "First Day of the Week", control: select("Sunday", ["Sunday", "Monday"]) },
        { id: "lang.units", title: "Measurements", control: segments("US", ["US", "Metric"]), also: ["celsius", "fahrenheit", "miles", "kilometers"] },
      ] },
      TYPING_LANGUAGES,
    ],
  },
  {
    id: "time", title: "Time", icon: clock, hue: "sea", summary: "Paris, 12-hour clock", essentials: 1, also: ["date", "clock"],
    groups: [
      { items: [
        { id: "time.zone", title: "Time Zone", control: select("Paris", ["Paris", "New York", "London", "Tokyo"]), also: ["timezone", "clock wrong", "wrong time"] },
        { id: "time.zoneAuto", title: "Set Time Zone from Location", control: off() },
        { id: "time.auto", title: "Set Time Automatically", control: on() },
        { id: "lang.clock", title: "Clock", control: segments("12-Hour", ["12-Hour", "24-Hour"]), also: ["24 hour", "am pm", "time format"] },
      ] },
    ],
  },
  {
    id: "you", title: "You", icon: user, hue: "silver", summary: "Name, password", essentials: 3, also: ["account", "profile", "me", "sign-in"],
    groups: [
      { items: [
        { id: "you.card", title: "Name and Picture", control: custom, also: ["name", "picture", "photo", "avatar", "profile"] },
        { id: "you.password", title: "Password", control: button("Change…"), also: ["change password", "passcode", "new password"] },
      ] },
      { title: "Signing In", items: [
        { id: "you.require", title: "Ask for Password", control: select("Immediately", ["Immediately", "After 5 Minutes", "After 1 Hour"]), also: ["lock", "screen lock", "after sleep", "require password"] },
        { id: "you.fingerprint", title: "Fingerprint", description: "Unlocks the lock screen. Signing in always takes your password.", control: link("1 finger"), also: ["touch id", "biometric"] },
        { id: "you.automatic", title: "Sign In Automatically", description: "Your password unlocks your files, so it is asked at every start.", control: infoValue("Not Available"), also: ["auto login", "skip password"] },
      ] },
      { title: "Sync", footnote: "Only you can read your synced passwords, notes and settings.", items: [
        { id: "sync.on", title: "Sync Across Your Computers", control: infoValue("Coming Soon"), also: ["cloud", "sync"] },
      ] },
    ],
  },
  {
    id: "people", title: "Other Users", icon: users, hue: "silver", summary: "2 others", essentials: 2, also: ["people", "family"],
    groups: [
      { items: [
        { id: "people.add", title: "Add a User", control: button("Add…"), also: ["add person", "family member", "new account", "child account"] },
      ] },
      { title: "Users of This Computer", items: [
        { id: "people.list", title: "Users", control: custom, also: ["people", "user accounts", "remove user"] },
      ] },
    ],
  },
  {
    id: "accounts", title: "Internet Accounts", icon: accountsGlyph, hue: "sky", summary: "Google, Mail", essentials: 2, also: ["online accounts", "email"],
    groups: [
      { title: "Internet Accounts", items: [
        { id: "accounts.add", title: "Add an Account", control: button("Add…"), also: ["add google account", "add email", "add mail account", "sign in to google"] },
        { id: "accounts.list", title: "Accounts", control: custom, also: ["google", "gmail", "icloud", "apple account", "exchange", "imap", "email account", "calendar account", "contacts"] },
      ] },
    ],
  },
  {
    id: "backup", title: "Backup", icon: backupGlyph, hue: "green", summary: "Backed up 20 minutes ago", essentials: 1, also: ["time machine", "file history"],
    groups: [
      { items: [
        { id: "backup.status", title: "Backup", control: custom, also: ["back up now", "last backup", "time machine", "set up backup", "external drive", "back up to drive"] },
        { id: "backup.restore", title: "Restore Files", description: "The oldest copy is from March 3, 2026.", control: button("Restore…"), also: ["get back a file", "deleted file", "old version", "recover"] },
      ] },
      { title: "Where", items: [
        { id: "backup.disks", title: "Backup Disks", control: link("Backup Drive, Cloud Storage"), also: ["add backup disk", "s3", "backup destination"] },
        { id: "backup.often", title: "Back Up", control: select("Every Hour", ["Every Hour", "Every Day", "Every Week", "Manually"]), also: ["automatic backup", "how often", "frequency", "schedule", "manual backup"] },
        { id: "backup.leaveOut", title: "Leave Out", control: link("2 folders"), also: ["exclude"] },
      ] },
      { title: "On This Computer", footnote: "File history keeps a copy every 15 minutes for 14 days, on this computer's own disk: it is not a backup.", items: [
        { id: "backup.history", title: "Keep File History", control: on(), also: ["snapshots", "undo changes"] },
      ] },
    ],
  },
  {
    id: "updates", title: "Updates", icon: updateGlyph, hue: "cyan", summary: "Up to date", essentials: 2, also: ["software update", "upgrade"],
    groups: [
      { items: [
        { id: "updates.status", title: "System", control: custom, also: ["update", "check for updates", "software update", "new version", "install update", "upgrade"] },
        { id: "updates.auto", title: "Install Updates Automatically", description: "A new version starts the next time you restart.", control: on() },
      ] },
      { items: [
        { id: "updates.previous", title: "Go Back", control: custom, also: ["rollback", "downgrade", "previous version", "undo update", "bad update", "revert"] },
      ] },
      { footnote: "Beta versions come earlier and may have problems. Only an administrator can change the channel.", items: [
        { id: "updates.channel", title: "Update Channel", control: select("Stable", ["Stable", "Beta"]), also: ["beta", "insider", "preview", "testing"] },
      ] },
    ],
  },
  {
    id: "apps", title: "Apps", icon: layoutGrid, hue: "indigo", summary: "24 apps", essentials: 1, also: ["applications", "programs", "software"],
    groups: [
      { items: [
        { id: "apps.list", title: "Installed Apps", control: custom, also: ["uninstall", "remove app", "delete app", "app size", "installed"] },
        { id: "app.camera", title: "Camera", control: off(), isDeeper: true, also: ["allow camera"] },
        { id: "app.files", title: "Your Files", control: select("All Your Files", ["All Your Files", "Only What You Choose", "None"]), isDeeper: true, also: ["folder access", "allow folder", "file permission"] },
        { id: "app.uninstall", title: "Uninstall", control: button("Uninstall…", true), isDeeper: true, also: ["uninstall app", "remove app"] },
      ] },
    ],
  },
  {
    id: "appDefaults", title: "Defaults", icon: layoutGrid, hue: "indigo", summary: "Web browser, mail, app updates", essentials: 3, also: ["default apps"],
    groups: [
      { title: "Default Apps", items: [
        { id: "apps.browser", title: "Web Browser", control: select("Browser", ["Browser", "Firefox", "Chromium"]), also: ["default browser"] },
        { id: "apps.mail", title: "Mail", control: select("Mail", ["Mail", "Thunderbird"]), also: ["default mail app"] },
        { id: "apps.pdf", title: "PDF Documents", control: select("Preview", ["Preview", "Browser"]), also: ["open with", "file association", "default app", "pdf"] },
      ] },
      { title: "Updates", items: [
        { id: "updates.apps", title: "Update Apps Automatically", description: "The Software app too. Open apps use the new version the next time they start.", control: on(), also: ["app updates", "app store updates", "auto update"] },
        { id: "updates.appsAway", title: "Update Apps While You’re Away", description: "Apps that come back exactly as you left them are updated while you are not using them.", control: on() },
      ] },
      { title: "Opening at Sign-In and in the Background", footnote: "Nothing runs unseen: an app that keeps running shows its icon in the menu bar.", items: [
        { id: "apps.signIn", title: "Open at Sign-In", control: link("2 apps"), also: ["startup apps", "login items", "autostart", "launch at login", "slow startup"] },
        { id: "apps.background", title: "Running in the Background", control: link("1 app"), also: ["background apps", "menu bar apps"] },
      ] },
    ],
  },
  {
    id: "privacy", title: "Privacy", icon: handGlyph, hue: "blue", summary: "Camera: 2 apps", essentials: 2, also: ["permissions", "security"],
    groups: [
      { title: "What Apps Can Use", items: [
        { id: "privacy.kinds", title: "By Kind", control: custom, also: ["camera", "microphone", "screen recording", "location", "which app uses camera", "permissions", "app permissions"] },
      ] },
      { items: [
        { id: "privacy.indicators", title: "Camera and Microphone Light", description: "When an app uses the camera, the microphone or records the screen, a light shows in the menu bar. It is always on.", control: infoValue("Always Shown"), also: ["green dot", "orange dot", "is my camera on", "recording indicator"] },
      ] },
      { title: "Your Files and Passwords", items: [
        { id: "you.encryption", title: "Encryption", control: infoValue("On, with your password"), also: ["filevault", "bitlocker", "encrypt"] },
        { id: "you.recovery", title: "Recovery Key", control: button("Show…"), also: ["forgot password"] },
        { id: "sync.keychain", title: "Saved Passwords", control: link("214"), also: ["keychain", "passwords and keys", "password manager"] },
      ] },
      { title: "This Computer", items: [
        { id: "privacy.integrity", title: "System", control: infoValue("Verified"), also: ["secure boot", "tpm", "tampering", "integrity", "virus"] },
        { id: "privacy.reports", title: "Send Error Reports", control: off(), also: ["telemetry", "crash reports", "diagnostics"] },
      ] },
    ],
  },
  {
    id: "agents", title: "Agents", icon: bot, hue: "green", summary: "2 accounts", essentials: 2, also: ["ai", "assistant", "agent manager"],
    groups: [
      { items: [
        { id: "agents.open", title: "Your Agents and Their Work", control: button("Open Agents…"), also: ["agent manager"] },
      ] },
      { title: "When You Start an Agent", items: [
        { id: "agents.default", title: "Account", control: select("Claude Code, Personal", ["Claude Code, Personal", "Claude Code, Work", "Codex, Work"]), also: ["default agent", "harness"] },
        { id: "agents.nearLimit", title: "When an Account Nears Its Limit", control: select("Ask Me", ["Ask Me", "Go On With Another Account", "Stop"]), also: ["agent limit", "usage limit", "rate limit", "switch account", "quota"] },
      ] },
      { title: "Agent Accounts", items: [
        { id: "agents.add", title: "Add an Agent Account", control: button("Add…"), also: ["sign in claude", "sign in codex", "connect agent", "api key", "subscription"] },
        { id: "agents.accounts", title: "Agent Accounts", control: custom, also: ["claude", "codex", "antigravity", "signed in", "sign out agent", "agent usage", "agent tools"] },
      ] },
    ],
  },
  {
    id: "agentAccess", title: "Access", icon: bot, hue: "green", summary: "Your files, 2 apps", essentials: 2, also: ["agent permissions"],
    groups: [
      { title: "Files and Internet", footnote: "Whatever an agent reads is also read by the company that runs its model.", items: [
        { id: "agents.files", title: "Your Files", description: "Where an agent may read and change files. Each folder can be left out.", control: select("All Your Files", ["All Your Files", "Only What You Choose", "None"]), also: ["what can agents see", "agent access", "agent files", "agent permissions"] },
        { id: "agents.network", title: "The Internet", description: "Its own provider and the usual places for code are always allowed.", control: select("Ask for Other Sites", ["Ask for Other Sites", "Any Site", "No Other Sites"]), also: ["agent network", "allowed sites"] },
        { id: "agents.push", title: "Sending Code to Your Repositories", control: select("Ask Each Time", ["Ask Each Time", "Allowed", "Not Allowed"]), also: ["git push", "github", "publish code"] },
      ] },
      { title: "Always So", items: [
        { id: "agents.cannotUndo", title: "Deleting for Good, Sending, Paying", control: infoValue("Asks Each Time"), also: ["agent sends mail", "agent deletes"] },
        { id: "agents.never", title: "Passwords, Terminals, the Lock Screen, These Settings", control: infoValue("Never"), also: ["agent passwords"] },
      ] },
      { title: "Stopping", items: [
        { id: "agents.stop", title: "Stop Every Agent", description: "One key stops them all at once, whatever is on the screen.", control: link("Control-Alt-Escape"), also: ["stop agents", "panic"] },
      ] },
      { title: "Your Apps", footnote: "An agent leaves your pointer and keyboard alone, and asks once for each app it uses.", items: [
        { id: "agents.apps", title: "Your Apps", control: custom, also: ["computer use", "agent uses apps", "allow agent app"] },
      ] },
    ],
  },
  {
    id: "agentUsage", title: "Usage", icon: bot, hue: "green", summary: "62% of one limit", essentials: 2, also: ["agent limits"],
    groups: [
      { title: "What Each Account Has Used", items: [
        { id: "agents.usage", title: "Agent Usage", control: custom, also: ["agent cost", "tokens used", "quota left"] },
      ] },
      { footnote: "Only for accounts that are paid by use.", items: [
        { id: "agents.spend", title: "Spending Limit", control: select("$50 a Month", ["$20 a Month", "$50 a Month", "$200 a Month", "No Limit"]), also: ["budget", "cost", "tokens", "money"] },
      ] },
    ],
  },
  {
    id: "agentAway", title: "While Away", icon: bot, hue: "green", summary: "Tells you when one needs you", essentials: 2, also: ["agent notifications"],
    groups: [
      { title: "Tell Me", items: [
        { id: "agents.tellAsk", title: "When an Agent Needs an Answer", control: on(), also: ["agent notification", "agent waiting"] },
        { id: "agents.tellDone", title: "When an Agent Finishes", control: on(), also: ["agent done"] },
      ] },
      { title: "When You Are Not There", items: [
        { id: "agents.awake", title: "Keep the Computer Awake While One Works", description: "Agents go on when the screen is locked, and stop when you sign out.", control: on(), also: ["agent sleep", "overnight"] },
        { id: "agents.onBattery", title: "Work on Battery", control: select("Until 20%", ["Always", "Until 50%", "Until 20%", "Never"]), needsBattery: true, also: ["agent battery"] },
      ] },
    ],
  },
  {
    id: "battery", title: "Battery", icon: powerGlyph, hue: "green", summary: "46%, about 4 hours", essentials: 3, also: ["power", "energy", "battery usage", "battery history"],
    groups: [
      { items: [
        { id: "battery.status", title: "Battery", control: custom, needsBattery: true, also: ["battery life", "battery level", "fan", "hot", "cpu", "slow"] },
        { id: "battery.mode", title: "Power Mode", control: segments("Balanced", ["Saver", "Balanced", "Performance"]), also: ["low power", "battery saver", "performance mode", "fan noise"] },
        { id: "battery.percentage", title: "Show Percentage in the Menu Bar", control: off(), needsBattery: true, also: ["battery percentage"] },
      ] },
      { items: [
        { id: "battery.history", title: "Battery Level Over Time", control: custom, needsBattery: true, also: ["battery graph", "battery history", "usage over time", "screen on time", "screen time", "charging history"] },
        { id: "battery.lastSleep", title: "Last Sleep", control: custom, needsBattery: true, also: ["overnight", "lost overnight", "overnight drain", "used while asleep"] },
      ] },
      { title: "What Used the Battery", footnote: "Estimates, from the time each app used the processor and the screen. What cannot be given to one app is counted as the system's.", items: [
        { id: "battery.usage", title: "Battery Usage", control: custom, needsBattery: true, also: ["battery usage", "drain", "drained", "draining", "drains battery", "what uses battery", "this afternoon", "energy use", "power hungry"] },
      ] },
    ],
  },
  {
    id: "batteryHealth", title: "Health", icon: heartPulse, hue: "green", summary: "Normal", essentials: 1, also: ["battery health"],
    groups: [
      { items: [
        { id: "battery.health", title: "Battery Health", control: custom, needsBattery: true, also: ["battery health", "cycle count", "cycles", "worn out", "capacity", "maximum capacity", "condition", "replace battery", "service battery"] },
      ] },
      { items: [
        { id: "battery.limit", title: "Limit Charging to 80%", description: "The battery lasts more years when it is not kept full.", control: off(), needsBattery: true, also: ["charge limit", "charging threshold", "optimized charging", "preserve battery", "80 percent"] },
      ] },
    ],
  },
  {
    id: "sleep", title: "Sleep", icon: moon, hue: "indigo", summary: "Screen off after 5 minutes", essentials: 2, also: ["standby", "suspend"],
    groups: [
      { title: "On Battery", items: [
        { id: "display.off", title: "Turn the Screen Off After", control: select("5 Minutes", ["2 Minutes", "5 Minutes", "10 Minutes", "Never"]), needsBattery: true, also: ["screen timeout", "display sleep", "screen saver", "screen turns off"] },
        { id: "battery.sleep", title: "Sleep After", control: select("10 Minutes", ["5 Minutes", "10 Minutes", "30 Minutes", "1 Hour", "Never"]), needsBattery: true, also: ["sleep", "standby", "suspend"] },
      ] },
      { title: "Plugged In", titleWithoutBattery: "Sleep", items: [
        { id: "display.offPlugged", title: "Turn the Screen Off After", control: select("10 Minutes", ["2 Minutes", "5 Minutes", "10 Minutes", "Never"]), also: ["screen timeout", "display sleep", "screen turns off"] },
        { id: "battery.sleepPlugged", title: "Sleep After", control: select("30 Minutes", ["10 Minutes", "30 Minutes", "1 Hour", "Never"]), also: ["sleep", "standby", "never sleep", "stay awake"] },
      ] },
      { title: "Power Button", items: [
        { id: "power.button", title: "Pressing the Power Button", control: select("Sleeps", ["Sleeps", "Shuts Down", "Asks What to Do"]), needsNoBattery: true, also: ["power button", "turn off button", "shut down button"] },
      ] },
      { title: "Waking", items: [
        { id: "power.wakeNetwork", title: "Wake for Network Access", description: "Other computers can reach what you share while it sleeps.", control: off(), needsNoBattery: true, also: ["wake on lan", "wake on network", "remote access"] },
        { id: "power.afterCut", title: "Start Up After a Power Cut", control: off(), needsNoBattery: true, also: ["power failure", "turn on automatically", "outage"] },
      ] },
      { items: [
        { id: "battery.lid", title: "Closing the Lid", description: "It stays on only while a monitor and the charger are both connected.", control: infoValue("Sleeps"), needsBattery: true, also: ["lid", "clamshell", "sleep"] },
      ] },
    ],
  },
  {
    id: "storage", title: "Storage", icon: driveGlyph, hue: "graphite", summary: "212 GB available", essentials: 1, also: ["disk", "space"],
    groups: [
      { items: [
        { id: "storage.bar", title: "Disk", control: custom, also: ["disk space", "free space", "full disk", "hard drive", "free up space"] },
      ] },
    ],
  },
  {
    id: "reset", title: "Start Over", icon: rotateCcw, hue: "red", summary: "Reset your settings, or erase this computer", essentials: 1, also: ["reset", "erase"],
    groups: [
      { title: "Start Over", items: [
        { id: "storage.resetMe", title: "Reset Your Apps and Settings", description: "Your files stay. Your apps' data and your settings go back to new.", control: custom, also: ["reset settings", "clean state"] },
        { id: "storage.erase", title: "Erase This Computer", description: "Everyone's files, apps and settings are removed.", control: custom, also: ["factory reset", "reset", "wipe", "start fresh", "as new", "sell computer"] },
      ] },
    ],
  },
  {
    id: "accessibility", title: "Accessibility", icon: accessibilityGlyph, hue: "blue", summary: "Nothing turned on", essentials: 3, also: ["a11y", "vision", "hearing"],
    groups: [
      { title: "Seeing", items: [
        { id: "a11y.screenReader", title: "Screen Reader", control: off(), also: ["voiceover", "narrator", "blind", "read aloud"] },
        { id: "a11y.zoom", title: "Zoom", control: off(), also: ["magnifier", "magnify"] },
        { id: "a11y.contrast", title: "Increase Contrast", control: off(), also: ["high contrast"] },
        { id: "a11y.pointer", title: "Pointer Size", control: slider(0.2, ["Smaller", "Larger"]), also: ["cursor size", "bigger cursor", "bigger mouse"] },
        { id: "a11y.motion", title: "Reduce Motion", control: off(), also: ["animations", "motion sickness"] },
      ] },
      { title: "Hearing", items: [
        { id: "a11y.captions", title: "Captions", control: off(), also: ["subtitles"] },
      ] },
      { title: "Moving", items: [
        { id: "a11y.sticky", title: "Sticky Keys", control: off() },
      ] },
    ],
  },
  {
    id: "about", title: "About This Computer", icon: info, hue: "silver", summary: "Version 1.4", essentials: 1, also: ["system information", "specs"],
    groups: [
      { title: "About This Computer", items: [
        { id: "about.summary", title: "This Computer", control: custom, also: ["what computer", "model", "specs", "memory", "processor"] },
        { id: "about.name", title: "Name", control: link("Home Laptop"), also: ["computer name", "hostname", "rename computer"] },
        { id: "about.version", title: "Version", control: infoValue("1.4 (2026.12.18)"), also: ["os version", "what version"] },
        { id: "about.serial", title: "Serial Number", control: infoValue("R14-0427-1186") },
        { id: "about.notices", title: "Notices", description: "The licenses of the software and data this system is made of.", control: link(), also: ["licenses", "licences", "open source", "legal", "acknowledgements", "credits", "attribution", "copyright"] },
      ] },
    ],
  },
];

/** A thing by its id. */
export const thingOf = (id: ThingId): Thing => THINGS.find((t) => t.id === id)!;

/** Every setting, with the thing and group it is in. */
export interface Placed {
  readonly setting: Setting;
  readonly thing: Thing;
  readonly group: number;
}

export const SETTINGS: readonly Placed[] = THINGS.flatMap((thing) =>
  thing.groups.flatMap((g, group) => g.items.map((setting) => ({ setting, thing, group }))));

export const placedOf = (id: string): Placed => {
  const found = SETTINGS.find((p) => p.setting.id === id);
  if (!found) {
    throw new Error(`no setting ${id}`);
  }
  return found;
};
