// The candidate organizations of Settings (T372), as data: which areas a person sees first, what
// each holds, and how. The same things (catalog.ts) are arranged four ways; the window draws any
// of them, and the test (test-list.ts) counts each against the list of what people look for.
//
// A room shows a thing in one of three ways: whole (`full`), its most used groups with a row
// into the rest (`essentials`), or a row into it (`link`).
import type { Icon } from "@rouge-kit/icons";
import { bell, globe, layoutGrid, plug, settings, user, volume2, wifi } from "@rouge-kit/icons";
import { accessibilityGlyph, appearanceGlyph, bluetoothGlyph, displayGlyph, driveGlyph, handGlyph, keyboardGlyph, powerGlyph, updateGlyph } from "./glyphs.ts";
import { thingOf, type Hue, type ThingId } from "./catalog.ts";

//
// Types.
//

export type StructureId = "rooms" | "home" | "intents" | "reference";

export type Show = "full" | "essentials" | "link";

export interface Block {
  readonly thing: ThingId;
  readonly show: Show;
  /** A link's own words, where the thing's title is not what a person looks for there. */
  readonly title?: string;
}

export interface Area {
  readonly id: string;
  readonly title: string;
  readonly icon: Icon;
  readonly hue: Hue;
  readonly blocks: readonly Block[];
  /** The row's second line, written by hand to fit one line: what is inside that the title does
   *  not already say (owner, T372: "No item should have a subtitle that takes two lines."). */
  readonly line?: string;
  /** On a computer with no battery: what is left in the area names it. */
  readonly withoutBattery?: { readonly title: string; readonly line?: string };
}

export interface AreaGroup {
  readonly title?: string;
  readonly areas: readonly Area[];
}

export interface Structure {
  readonly id: StructureId;
  readonly name: string;
  /** A sidebar of areas, or a home page that the areas are gone into from. */
  readonly nav: "sidebar" | "home";
  /** Each area's row says what is inside it (its things' names), under its title. */
  readonly showsContents: boolean;
  readonly groups: readonly AreaGroup[];
  /** The home page's live controls and what needs a look (home only): setting ids. */
  readonly home?: { readonly daily: readonly string[]; readonly attention: readonly string[] };
}

//
// Constants.
//

const full = (thing: ThingId): Block => ({ thing, show: "full" });
const most = (thing: ThingId): Block => ({ thing, show: "essentials" });
const link = (thing: ThingId, title?: string): Block => ({ thing, show: "link", title });

/** An area that is one thing, drawn with the thing's own icon and color. */
const single = (thing: ThingId, title?: string): Area => {
  const t = thingOf(thing);
  return { id: thing, title: title ?? t.title, icon: t.icon, hue: t.hue, blocks: [full(thing)] };
};

// A: the areas, one subject each, in the order a person meets them. What shares an area, and what
// was moved between the things, follows three reviewers who sorted the settings without having
// seen ours (AREAS.md, "The groupings, reviewed").
const ROOMS: readonly AreaGroup[] = [
  { areas: [
    { id: "network", title: "Wi-Fi & Network", icon: wifi, hue: "blue", blocks: [full("wifi"), full("network")], line: "VPN, Shared Folders" },
    { id: "devices", title: "Bluetooth & Printers", icon: bluetoothGlyph, hue: "blue", blocks: [full("bluetooth"), full("printers")], line: "Pair or Add a Device" },
  ] },
  { areas: [
    { id: "screen", title: "Screen", icon: displayGlyph, hue: "blue", blocks: [full("display"), link("sleep", "Turning Off and Sleep")], line: "Size, Brightness" },
    { id: "look", title: "Desktop & Appearance", icon: appearanceGlyph, hue: "graphite", blocks: [full("appearance"), full("wallpaper"), full("desktop")], line: "Dark, Wallpaper, Dock" },
    { id: "sound", title: "Sound & Notifications", icon: volume2, hue: "pink", blocks: [most("sound"), most("notifications")], line: "Volume, Do Not Disturb" },
    { id: "input", title: "Keyboard & Mouse", icon: keyboardGlyph, hue: "graphite", blocks: [most("keyboard"), most("trackpad")], line: "Trackpad, Shortcuts" },
  ] },
  { areas: [
    { id: "apps", title: "Apps & Agents", icon: layoutGrid, hue: "indigo", blocks: [full("apps"), full("agents")], line: "Default Apps, Uninstall" },
    { id: "privacy", title: "Privacy & Security", icon: handGlyph, hue: "blue", blocks: [full("privacy"), link("you", "Password & Screen Lock")], line: "Permissions, Encryption" },
    { id: "you", title: "You & Accounts", icon: user, hue: "silver", blocks: [full("you"), full("accounts"), full("people")], line: "Password, Other People" },
  ] },
  { areas: [
    { id: "battery", title: "Battery & Power", icon: powerGlyph, hue: "green", blocks: [full("battery"), full("sleep")], line: "Sleep, Screen Off", withoutBattery: { title: "Power & Sleep", line: "Power Mode, Screen Off" } },
    { id: "storage", title: "Storage & Backup", icon: driveGlyph, hue: "graphite", blocks: [full("storage"), full("backup"), link("reset")], line: "Disk Space, Restore" },
    { id: "updates", title: "Updates & About", icon: updateGlyph, hue: "cyan", blocks: [full("updates"), link("about"), link("reset")], line: "Version, Go Back, Erase" },
  ] },
  { areas: [
    { id: "language", title: "Language & Time", icon: globe, hue: "sea", blocks: [full("language")], line: "Region, Formats, Clock" },
    { id: "accessibility", title: "Accessibility", icon: accessibilityGlyph, hue: "blue", blocks: [full("accessibility"), link("display", "Size and Text Size")], line: "Seeing, Hearing, Moving" },
  ] },
];

export const STRUCTURES: Record<StructureId, Structure> = {
  rooms: {
    id: "rooms", name: "One subject an area", nav: "sidebar", showsContents: false,
    groups: ROOMS,
  },
  home: {
    id: "home", name: "Home first", nav: "home", showsContents: true,
    groups: ROOMS,
    home: {
      daily: ["wifi.on", "bt.on", "sound.volume", "sound.output", "display.brightness", "notif.dnd", "battery.mode"],
      attention: ["updates.status", "backup.status"],
    },
  },
  intents: {
    id: "intents", name: "By what you want to do", nav: "sidebar", showsContents: true,
    groups: [{ areas: [
      { id: "connect", title: "Connect", icon: plug, hue: "blue", blocks: [most("wifi"), full("bluetooth"), most("network"), most("printers"), link("display")], line: "Wi-Fi, Bluetooth, Printers" },
      { id: "see-hear", title: "See & Hear", icon: appearanceGlyph, hue: "indigo", blocks: [most("display"), most("appearance"), most("sound"), link("wallpaper"), link("desktop")], line: "Display, Sound, Wallpaper" },
      { id: "type-point", title: "Type & Point", icon: keyboardGlyph, hue: "graphite", blocks: [most("keyboard"), most("trackpad"), link("language")], line: "Keyboard, Trackpad, Language" },
      { id: "notifications", title: "Notifications", icon: bell, hue: "red", blocks: [full("notifications")], line: "Do Not Disturb, Each App" },
      { id: "safe", title: "Keep Safe", icon: handGlyph, hue: "green", blocks: [most("backup"), most("updates"), most("privacy"), link("you", "Password & Screen Lock"), link("about"), link("reset")], line: "Backup, Updates, Privacy" },
      { id: "apps-agents", title: "Apps & Agents", icon: layoutGrid, hue: "indigo", blocks: [most("apps"), most("agents")], line: "Permissions, Each App" },
      { id: "people", title: "Accounts & People", icon: user, hue: "silver", blocks: [most("you"), most("accounts"), most("people")], line: "You, Online Accounts" },
      { id: "power", title: "Battery & Storage", icon: powerGlyph, hue: "green", blocks: [most("battery"), full("sleep"), most("storage")], line: "Power, Sleep, Disk Space", withoutBattery: { title: "Power & Storage" } },
      { id: "accessibility", title: "Accessibility", icon: accessibilityGlyph, hue: "blue", blocks: [full("accessibility")], line: "Seeing, Hearing, Moving" },
    ] }],
  },
  // The reference: macOS's own organization (its pane names and where it puts things), filled
  // with our things, so the test compares organizations rather than contents.
  reference: {
    id: "reference", name: "As macOS does it (reference)", nav: "sidebar", showsContents: false,
    groups: [
      { areas: [{ id: "account", title: "Your Account", icon: user, hue: "silver", blocks: [full("accounts")] }] },
      { areas: [single("wifi"), single("bluetooth"), single("network", "Network"), { ...single("battery", "Battery"), blocks: [full("battery"), full("sleep")], withoutBattery: { title: "Power" } }] },
      { areas: [
        { id: "general", title: "General", icon: settings, hue: "silver", blocks: [link("about"), link("updates"), link("storage"), link("apps"), link("language"), link("backup"), link("reset")] },
        single("accessibility"), single("appearance"), single("desktop", "Desktop & Dock"), single("display", "Displays"), single("wallpaper"),
      ] },
      { areas: [single("notifications"), single("sound")] },
      { areas: [
        single("you", "Lock Screen"),
        { id: "privacy", title: "Privacy & Security", icon: handGlyph, hue: "blue", blocks: [full("privacy"), link("agents")] },
        single("people", "Users & Groups"),
      ] },
      { areas: [single("keyboard"), single("trackpad", "Trackpad"), single("printers", "Printers & Scanners")] },
    ],
  },
};

/** What an area's row says under its title: the things inside it. */
export const contentsOf = (area: Area): string => {
  if (area.line != null) {
    return area.line;
  }
  // An area of one thing lists what is in it: its groups' titles, or its first settings.
  if (area.blocks.length === 1) {
    const t = thingOf(area.blocks[0]!.thing);
    return t.groups.flatMap((g) => g.title != null ? [g.title] : g.items.slice(0, 3).map((i) => i.title)).join(", ");
  }
  return area.blocks.map((b) => b.title ?? thingOf(b.thing).title).join(", ");
};

/** Every area of a structure, in order. */
export const areasOf = (s: Structure): readonly Area[] => s.groups.flatMap((g) => g.areas);
