// What the system reports to the panes that show more than a value: networks in range, paired
// devices, accounts, apps, the backup's and the update's state, the battery and the disk. The
// Settings window's other controller (kit/docs/app-structure.md); the real one reads the
// services (spec 04, spec 20, rouge-update, the accounts service). Here it is a fixed, made-up
// computer: a laptop at home with headphones on, its people named by role
// (kit/docs/app-structure.md, "Fake data is made up"). Canvas entries fake it for other states (an
// update ready, a backup that failed).
import type { ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { controller } from "@rouge-kit/react";

export interface Network {
  readonly name: string;
  readonly isSecured: boolean;
  /** The signal's strength: 3 is full, 0 is none. */
  readonly bars: 0 | 1 | 2 | 3;
  readonly isConnected?: boolean;
}

export interface Device {
  readonly name: string;
  readonly kind: "headphones" | "keyboard" | "mouse" | "speaker";
  readonly state: string;
}

export interface Account {
  readonly id: string;
  readonly provider: string;
  readonly address: string;
  readonly fills: readonly string[];
}

/** An account that agents work under, by the program it signs in to. What is used of its limit is
 *  known only where the provider says it (D512, T746): a missing figure is said, never a zero. */
export interface AgentAccount {
  readonly id: string;
  readonly program: string;
  readonly name: string;
  readonly address: string;
  readonly state: "ready" | "signedOut";
  readonly used?: { readonly percent: number; readonly again: string };
  /** Paid by use: what this month cost so far. */
  readonly spent?: string;
}

/** A language the person types in (D262, D263): a keyboard layout, or a typing method. */
export interface TypingLanguage {
  readonly name: string;
  /** Its keyboard layout, or the method that makes its characters from the keys. */
  readonly way: string;
}

export interface InstalledApp {
  readonly id: string;
  readonly name: string;
  /** Its own icon, where the repository has one. */
  readonly icon?: ApprovedApp;
  readonly size: string;
  readonly camera?: boolean;
  readonly microphone?: boolean;
  readonly opensAtSignIn?: boolean;
  /** As answered; left out, the sample's own. */
  readonly notifications?: boolean;
  /** Part of the system: it cannot be uninstalled, and sees none of the person's files by itself. */
  readonly isOfSystem?: boolean;
  readonly batteryShare?: number;
}

export interface Person {
  readonly name: string;
  readonly initials: string;
  readonly role: string;
}

export interface BackupState {
  readonly state: "ok" | "running" | "failed" | "none";
  readonly last: string;
  /** When the next one comes, by how often they are made; none when they are made by hand. */
  readonly next: Readonly<Record<string, string>>;
  readonly destination: string;
  readonly progress?: number;
  readonly reason?: string;
}

export interface UpdateState {
  readonly state: "current" | "ready" | "downloading";
  readonly version: string;
  readonly newVersion?: string;
  readonly checked: string;
  readonly previous: string;
  readonly previousDate: string;
  readonly progress?: number;
}

/** "Update Apps Automatically", as the update service answers for it (T852). `ready`: a saved value
 *  is known. `saving`, then `refused`, or `checking` when the reply was lost. `unreadable`: the
 *  service answers, the saved value does not; never shown as Off. `unavailable`: no service. */
export type AppUpdatesState = "ready" | "saving" | "refused" | "checking" | "unreadable" | "unavailable";

/** The space this account has, in gigabytes, as the account service can say it (T803). The disk's own
 *  free space is not here: it is handed to a signed-in person in advance, so it says nothing. */
export interface AccountSpace {
  /** What the account's folder holds now, used and free, and how much of it is free. */
  readonly capacity: number;
  readonly free: number;
  /** How much more the folder can grow. Undefined while it is not known. */
  readonly growth: number | undefined;
  /** Undefined while it has not been measured: it is then part of "Everything Else", never zero. */
  readonly files: number | undefined;
  readonly appData: number | undefined;
}

/** What the last sleep used. None after a sleep on the charger, or before the first sleep. */
export interface LastSleep {
  readonly percent: number;
  readonly when: string;
}

/** What used the battery: an app, or the share no app can be given (the screen, the radios, the system). */
export interface BatteryShare {
  readonly name: string;
  readonly percent: number;
  readonly detail: string;
  readonly isSystem?: boolean;
}

/** What the computer has recorded of the battery over time (its state now: useBatteryStatus.ts). */
export interface BatteryRecord {
  /** The last 24 hours, every half hour from 5 PM yesterday: the level, and whether it was charging. */
  readonly day: { readonly levels: readonly number[]; readonly charging: readonly boolean[]; readonly screenMinutes: readonly number[] };
  /** The last 10 days: the battery used each day (100 is one full charge) and the hours the screen was on. */
  readonly days: { readonly labels: readonly string[]; readonly used: readonly number[]; readonly screenHours: readonly number[] };
  readonly usage: { readonly day: readonly BatteryShare[]; readonly afternoon: readonly BatteryShare[]; readonly days: readonly BatteryShare[] };
}

export interface SystemController {
  readonly userName: string;
  readonly userInitials: string;
  readonly userAddress: string;
  readonly computer: { readonly name: string; readonly model: string; readonly chip: string; readonly memory: string; readonly version: string };
  readonly networks: readonly Network[];
  readonly devices: readonly Device[];
  readonly printers: readonly string[];
  readonly accounts: readonly Account[];
  readonly agentAccounts: readonly AgentAccount[];
  /** The month that the agents' spending is counted in. */
  readonly agentMonth: string;
  /** Whether the person signed in may change what is the whole computer's. */
  readonly isAdministrator: boolean;
  readonly typing: readonly TypingLanguage[];
  /** Whether "Check for Sign-In Pages" could be read (T2159). Not readable: never shown as Off. */
  readonly signInPages: "ready" | "unreadable";
  readonly people: readonly Person[];
  readonly apps: readonly InstalledApp[];
  readonly backup: BackupState;
  readonly update: UpdateState;
  readonly appUpdates: AppUpdatesState;
  /** None until something has been recorded. */
  readonly batteryRecord: BatteryRecord | undefined;
  /** When it was last full, and its capacity in watt-hours now and when new, where known. */
  readonly batteryLastFull: string | undefined;
  readonly batteryWattHours: string | undefined;
  readonly batteryLastSleep: LastSleep | undefined;
  /** None when it cannot be read. `diskSize` is the disk's size alone: the two do not subtract. */
  readonly storage: { readonly diskSize: number; readonly account: AccountSpace } | undefined;
  /** Whether the light in the room can be read (T601): without it nothing adjusts by itself. */
  readonly hasLightSensor: boolean;
}

/** The made-up computer (exported for the fakes that change one part of it). */
export const COMPUTER: SystemController = {
  userName: "Alex Martin",
  userInitials: "AM",
  userAddress: "alex@example.com",
  computer: { name: "Home Laptop", model: "14-inch laptop, 2026", chip: "12-core processor", memory: "32 GB", version: "1.4 (2026.12.18)" },
  networks: [
    { name: "Home Network", isSecured: true, bars: 3, isConnected: true },
    { name: "Home Network 5G", isSecured: true, bars: 3 },
    { name: "Neighbors", isSecured: true, bars: 2 },
    { name: "Cafe Guest", isSecured: false, bars: 1 },
  ],
  devices: [
    { name: "Over-Ear Headphones", kind: "headphones", state: "Connected" },
    { name: "Travel Keyboard", kind: "keyboard", state: "Connected" },
    { name: "Living Room Speaker", kind: "speaker", state: "Not Connected" },
  ],
  printers: ["Office Printer"],
  accounts: [
    { id: "google", provider: "Google", address: "alex@example.com", fills: ["Mail", "Calendar", "Contacts"] },
    { id: "work", provider: "Work Mail", address: "alex@work.example", fills: ["Mail", "Calendar"] },
    { id: "apple", provider: "Apple Account", address: "alex@example.net", fills: ["Calendar", "Contacts", "Photos"] },
  ],
  agentMonth: "December",
  isAdministrator: true,
  agentAccounts: [
    { id: "claude-personal", program: "Claude Code", name: "Personal", address: "alex@example.com", state: "ready", used: { percent: 62, again: "Monday" } },
    { id: "claude-work", program: "Claude Code", name: "Work", address: "alex@work.example", state: "ready", spent: "$18.40" },
    { id: "codex-work", program: "Codex", name: "Work", address: "alex@work.example", state: "ready", spent: "$27.80" },
    { id: "antigravity", program: "Antigravity", name: "Personal", address: "alex@example.com", state: "signedOut" },
  ],
  typing: [
    { name: "English (US)", way: "Keyboard layout: US" },
    { name: "French", way: "Keyboard layout: French (AZERTY)" },
    { name: "Korean", way: "Typing method: Hangul" },
  ],
  signInPages: "ready",
  people: [
    { name: "Partner", initials: "P", role: "Administrator" },
    { name: "Child", initials: "C", role: "Standard, with limits" },
  ],
  apps: [
    { id: "browser", name: "Browser", size: "412 MB", camera: true, microphone: true, batteryShare: 31 },
    { id: "calls", name: "Video Calls", size: "286 MB", camera: true, microphone: true, opensAtSignIn: true, batteryShare: 22 },
    { id: "music", name: "Music Player", size: "198 MB", microphone: true, batteryShare: 9 },
    { id: "notes", name: "Notes", size: "54 MB", batteryShare: 3 },
    { id: "photos", name: "Photo Editor", size: "1.2 GB", batteryShare: 6 },
    { id: "chat", name: "Team Chat", size: "340 MB", opensAtSignIn: true, batteryShare: 12 },
    { id: "terminal", name: "Terminal", size: "38 MB", isOfSystem: true },
  ],
  backup: { state: "ok", last: "20 minutes ago", next: { "Every Hour": "in 40 minutes", "Every Day": "tomorrow at 9:00 AM", "Every Week": "on Monday at 9:00 AM" }, destination: "Backup Drive" },
  update: { state: "current", version: "1.4", checked: "today at 9:12 AM", previous: "1.3", previousDate: "December 2" },
  appUpdates: "ready",
  batteryLastFull: "this morning at 8:30 AM",
  batteryWattHours: "53.2 of 58.5 Wh",
  batteryRecord: {
    day: {
      levels: [
        70, 68, 66, 64, 62, 60, 58, 57, 56, 55, 54, 53,
        53, 53, 52, 52, 52, 52, 51, 51, 51, 51, 50, 50, 50, 50, 49, 49,
        62, 78, 92,
        100, 98, 96, 94, 92, 90, 88,
        87, 86,
        80, 74, 68, 63, 58, 54, 50, 46,
      ],
      charging: Array.from({ length: 48 }, (_, i) => i >= 28 && i <= 30),
      screenMinutes: [50, 55, 60, 45, 40, 30, 0, 0, 0, 0, 0, 0, 0, 0, 10, 40, 55, 60, 50, 30, 60, 60, 60, 58],
    },
    days: {
      labels: ["Sat", "Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Today"],
      used: [140, 95, 120, 160, 80, 110, 130, 60, 150, 118],
      screenHours: [6.5, 4.2, 5.8, 7.9, 3.1, 5.0, 6.2, 2.4, 7.1, 5.6],
    },
    usage: {
      day: [
        { name: "Video Calls", percent: 34, detail: "2 h 10 min on screen, camera on" },
        { name: "Browser", percent: 21, detail: "3 h 5 min on screen" },
        { name: "Team Chat", percent: 9, detail: "40 min on screen, 6 h in the background" },
        { name: "Music Player", percent: 6, detail: "2 h in the background" },
        { name: "Photo Editor", percent: 4, detail: "25 min on screen" },
        { name: "The Screen and the System", percent: 26, detail: "Display, Wi-Fi and the rest", isSystem: true },
      ],
      afternoon: [
        { name: "Video Calls", percent: 58, detail: "1 h 40 min on screen, camera on" },
        { name: "Browser", percent: 12, detail: "35 min on screen" },
        { name: "Team Chat", percent: 7, detail: "In the background" },
        { name: "The Screen and the System", percent: 23, detail: "Display, Wi-Fi and the rest", isSystem: true },
      ],
      days: [
        { name: "Browser", percent: 29, detail: "31 h on screen" },
        { name: "Video Calls", percent: 18, detail: "9 h on screen, camera on" },
        { name: "Team Chat", percent: 11, detail: "6 h on screen, most days in the background" },
        { name: "Photo Editor", percent: 8, detail: "5 h on screen" },
        { name: "Music Player", percent: 5, detail: "14 h in the background" },
        { name: "The Screen and the System", percent: 29, detail: "Display, Wi-Fi and the rest", isSystem: true },
      ],
    },
  },
  batteryLastSleep: { percent: 4, when: "8 hours, from 11 PM to 7 AM" },
  storage: { diskSize: 512, account: { capacity: 320, free: 90, growth: 122, files: 188, appData: 42 } },
  hasLightSensor: true,
};

export const useSystem = controller(function useSystem(): SystemController {
  return COMPUTER;
});
