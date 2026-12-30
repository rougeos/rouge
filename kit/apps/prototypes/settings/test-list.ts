// The test every candidate organization is held to (T372): the things people most often open
// Settings for, in their words, with where they would look first, and for each structure the
// steps from opening Settings to the control and whether that first look is right. AREAS.md's
// table and the canvas notes are made from this file, so the argument and the prototype cannot
// drift apart.
//
// How it counts, without search (search is the other way in, and answers all of them in one):
// - Steps: one to open an area (a sidebar row, or a room's tile on the home page); one more when
//   the setting is in a part the area does not open on (another tab; or, on one page, past its most
//   used groups), when the area only links to the thing, when the setting is a row that goes in (a
//   list of networks, of layouts), and when it is inside a list's row (an app's page). Zero when the
//   home page shows it.
// - First look: the words a person would look for, most likely first. The first area whose title
//   has one of them (in that order) is where they go; where each area's row lists what is inside
//   it, those lines are read next. "Right" if the setting is there (or a row there leads to it),
//   "wrong" if not, "none" if no area shows any of the words, so they must read every area.
import { placedOf } from "./catalog.ts";
import { areasOf, contentsOf, tabHolding, tabsOf, type Area, type PageLayout, type Structure } from "./structures.ts";

//
// Types.
//

export interface LookTask {
  readonly words: string;
  readonly target: string;
  readonly look: readonly string[];
}

export type Guess = "right" | "wrong" | "none";

export interface TaskResult {
  readonly steps: number;
  readonly guess: Guess;
  /** The area the first look goes to. */
  readonly firstArea: string | undefined;
}

export interface Verdict {
  readonly steps: number;
  readonly wrong: number;
  readonly none: number;
  readonly withinOne: number;
  readonly count: number;
}

//
// Constants.
//

export const TASKS: readonly LookTask[] = [
  { words: "Connect to Wi-Fi", target: "wifi.networks", look: ["Wi-Fi", "Network", "Internet"] },
  { words: "Forget a network", target: "wifi.known", look: ["Wi-Fi", "Network", "Password"] },
  { words: "Pair headphones", target: "bt.pair", look: ["Bluetooth", "Devices", "Sound"] },
  { words: "Play sound through the headphones", target: "sound.output", look: ["Sound", "Bluetooth"] },
  { words: "Turn the alert sound down", target: "sound.alertVolume", look: ["Sound", "Notifications"] },
  { words: "Make the microphone louder", target: "sound.inputLevel", look: ["Sound", "Microphone", "Privacy"] },
  { words: "Change the wallpaper", target: "wallpaper.picker", look: ["Wallpaper", "Background", "Appearance", "Look", "Desktop"] },
  { words: "Turn on dark mode", target: "appearance.mode", look: ["Appearance", "Look", "Display", "Screen"] },
  { words: "Make text bigger", target: "appearance.textSize", look: ["Display", "Screen", "Text", "Accessibility", "Appearance"] },
  { words: "Make everything bigger", target: "display.scale", look: ["Display", "Screen", "Accessibility"] },
  { words: "Arrange two monitors", target: "display.arrangement", look: ["Display", "Screen", "Monitor"] },
  { words: "Warmer colors at night", target: "display.night", look: ["Display", "Screen", "Night"] },
  { words: "Change the screen's brightness", target: "display.brightness", look: ["Display", "Screen", "Brightness"] },
  { words: "Change the accent color", target: "appearance.accent", look: ["Appearance", "Look", "Color"] },
  { words: "Tap to click", target: "tp.tap", look: ["Trackpad", "Touchpad", "Mouse"] },
  { words: "Reverse the scroll direction", target: "tp.scroll", look: ["Trackpad", "Mouse", "Touchpad"] },
  { words: "Make the pointer faster", target: "tp.speed", look: ["Mouse", "Trackpad", "Pointer"] },
  { words: "Add a keyboard layout", target: "kb.layouts", look: ["Keyboard", "Language"] },
  { words: "Turn off autocorrect", target: "kb.autocorrect", look: ["Keyboard", "Typing", "Language"] },
  { words: "Change a keyboard shortcut", target: "kb.shortcuts", look: ["Keyboard", "Shortcuts"] },
  { words: "Change the system language", target: "lang.primary", look: ["Language", "Region"] },
  { words: "Use a 24-hour clock", target: "lang.clock", look: ["Time", "Clock", "Date", "Language", "Region"] },
  { words: "Set the time zone", target: "time.zone", look: ["Time", "Clock", "Date"] },
  { words: "Stop an app's notifications", target: "notif.apps", look: ["Notifications", "Apps"] },
  { words: "Do not disturb for an hour", target: "notif.dnd", look: ["Notifications", "Focus", "Do Not Disturb"] },
  { words: "Add a Google account", target: "accounts.add", look: ["Accounts", "Mail", "Google"] },
  { words: "Choose what an account fills (mail, calendar)", target: "accounts.list", look: ["Accounts", "Mail", "Calendar"] },
  { words: "Change my password", target: "you.password", look: ["Password", "Accounts", "Users", "Security", "You"] },
  { words: "Change my name or picture", target: "you.card", look: ["Accounts", "Users", "You", "Profile"] },
  { words: "Add a family member", target: "people.add", look: ["Users", "People", "Accounts", "Family"] },
  { words: "Ask for the password after sleep", target: "you.require", look: ["Lock", "Security", "Password", "Privacy"] },
  { words: "Check for an update", target: "updates.status", look: ["Update", "Software"] },
  { words: "Go back after a bad update", target: "updates.previous", look: ["Update", "Recovery", "Restore"] },
  { words: "Join the beta", target: "updates.channel", look: ["Update", "Beta"] },
  { words: "Set up a backup to a drive", target: "backup.status", look: ["Backup", "Time Machine", "Storage"] },
  { words: "Get back a deleted file", target: "backup.restore", look: ["Backup", "Restore", "Files"] },
  { words: "See which apps can use the camera", target: "privacy.kinds", look: ["Privacy", "Camera", "Security", "Apps"] },
  { words: "Stop an app from starting at sign-in", target: "apps.signIn", look: ["Apps", "Startup", "Login", "Users"] },
  { words: "Uninstall an app", target: "app.uninstall", look: ["Apps", "Storage"] },
  { words: "Let an app reach a folder", target: "app.files", look: ["Privacy", "Apps", "Files", "Security"] },
  { words: "Change the default browser", target: "apps.browser", look: ["Apps", "Default", "Browser"] },
  { words: "Limit what agents can reach", target: "agents.files", look: ["Agents", "Privacy", "AI"] },
  { words: "See how much disk is left", target: "storage.bar", look: ["Storage", "Disk", "About"] },
  { words: "Find what drains the battery", target: "battery.usage", look: ["Battery", "Power"] },
  { words: "See what drained my battery this afternoon", target: "battery.usage", look: ["Battery", "Power"] },
  { words: "Is my battery worn out?", target: "battery.health", look: ["Battery", "Power", "About"] },
  { words: "Turn the screen off sooner", target: "display.off", look: ["Display", "Screen", "Power", "Battery", "Lock"] },
  { words: "Why is the fan on?", target: "battery.status", look: ["Battery", "Power", "About"] },
  { words: "Which version is this?", target: "about.version", look: ["About", "Update", "Software"] },
  { words: "Turn on the screen reader", target: "a11y.screenReader", look: ["Accessibility"] },
  { words: "Reduce motion", target: "a11y.motion", look: ["Accessibility", "Display", "Appearance"] },
  { words: "Connect to a shared folder on a NAS", target: "net.connectShare", look: ["Network", "Files", "Sharing", "Shared"] },
  { words: "Add a printer", target: "printers.add", look: ["Printers", "Devices"] },
  { words: "Make the dock smaller", target: "dock.size", look: ["Dock", "Desktop", "Taskbar", "Appearance"] },
  { words: "Connect to a VPN", target: "net.vpn", look: ["VPN", "Network"] },
  { words: "Erase the computer to sell it", target: "storage.erase", look: ["Reset", "Recovery", "Storage", "Security", "About"] },
  { words: "Save battery", target: "battery.mode", look: ["Battery", "Power"] },
];

const SHOW_ORDER = { full: 0, essentials: 1, link: 2 } as const;

//
// The count.
//

const titleHas = (title: string, word: string): boolean => {
  const words = title.toLowerCase().split(/[^a-z0-9-]+/);
  const w = word.toLowerCase();
  // "Accounts" is found in "Your Account" too: one or many is the same word to a person.
  return w.includes(" ") ? title.toLowerCase().includes(w) : words.some((t) => t.startsWith(w) || `${t}s` === w);
};

/** Where the setting lives in the structure: the area that holds its thing, best shown first. */
export const homeOf = (s: Structure, target: string, layout: PageLayout = s.layout): { area: Area; extra: number } | undefined => {
  const { setting, thing, group } = placedOf(target);
  const holding = areasOf(s).flatMap((area) => area.blocks.filter((b) => b.thing === thing.id).map((block) => ({ area, block })));
  const best = [...holding].sort((a, b) => SHOW_ORDER[a.block.show] - SHOW_ORDER[b.block.show])[0];
  if (!best) {
    return undefined;
  }
  // On one page only what is past the most used groups is a step further; under tabs or in the
  // sidebar the first part is open and any other is a step; as rows, every part is.
  // A part at the end of another has no tab of its own: it counts as the tab that holds it.
  const tabs = tabsOf(best.area);
  const tab = tabHolding(best.area, best.block.thing);
  const isPastFirst = tabs.findIndex((b) => b.thing === tab) > 0 || (layout === "rows" && tabs.length > 1);
  const hidden = best.block.show === "link" || (layout === "page" ? best.block.show === "essentials" && group >= thing.essentials : isPastFirst);
  const extra = (hidden ? 1 : 0) + (setting.control.kind === "link" ? 1 : 0) + (setting.isDeeper ? 1 : 0);
  return { area: best.area, extra };
};

export const runTask = (s: Structure, task: LookTask, layout: PageLayout = s.layout): TaskResult => {
  const place = homeOf(s, task.target, layout);
  const onHome = s.home != null && [...s.home.daily, ...s.home.attention].includes(task.target);
  const areas = areasOf(s);
  // The titles first; then, where each row lists what is inside it, those lines.
  const byTitle = task.look.map((w) => areas.find((a) => titleHas(a.title, w))).find((a) => a != null);
  const byContents = s.showsContents ? task.look.map((w) => areas.find((a) => titleHas(contentsOf(a), w))).find((a) => a != null) : undefined;
  const first = byTitle ?? byContents;
  if (onHome) {
    return { steps: 0, guess: "right", firstArea: "home" };
  }
  const steps = place ? 1 + place.extra : 99;
  if (!first) {
    return { steps, guess: "none", firstArea: undefined };
  }
  const isRight = first.blocks.some((b) => b.thing === placedOf(task.target).thing.id);
  return { steps, guess: isRight ? "right" : "wrong", firstArea: first.title };
};

export const verdictOf = (s: Structure, layout: PageLayout = s.layout): Verdict => {
  const results = TASKS.map((t) => runTask(s, t, layout));
  return {
    steps: results.reduce((n, r) => n + r.steps, 0),
    wrong: results.filter((r) => r.guess === "wrong").length,
    none: results.filter((r) => r.guess === "none").length,
    withinOne: results.filter((r) => r.steps <= 1).length,
    count: results.length,
  };
};
