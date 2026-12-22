// What the system reports to the panes that show more than a value: networks in range, paired
// devices, accounts, apps, the backup's and the update's state, the battery and the disk. The
// Settings window's other controller (kit/docs/app-structure.md); the real one reads the
// services (spec 04, spec 20, rouge-update, the accounts service). Here it is a fixed, made-up
// computer: a laptop at home with headphones on, its people named by role
// (kit/docs/app-structure.md, "Fake data is made up"). Canvas entries fake it for other states (an
// update ready, a backup that failed).
import { controller } from "@rouge-kit/react";

export interface Network {
  readonly name: string;
  readonly isSecured: boolean;
  readonly bars: 1 | 2 | 3;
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

export interface InstalledApp {
  readonly id: string;
  readonly name: string;
  readonly size: string;
  readonly camera?: boolean;
  readonly microphone?: boolean;
  readonly opensAtSignIn?: boolean;
  readonly isBackground?: boolean;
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
  readonly next: string;
  readonly destination: string;
  readonly oldest: string;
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

export interface DiskUse {
  readonly label: string;
  readonly gigabytes: number;
  readonly tone: "apps" | "files" | "system" | "history";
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
  readonly people: readonly Person[];
  readonly apps: readonly InstalledApp[];
  readonly backup: BackupState;
  readonly update: UpdateState;
  readonly battery: { readonly level: number; readonly left: string; readonly isCharging: boolean };
  readonly disk: { readonly total: number; readonly used: readonly DiskUse[] };
  readonly displays: readonly { readonly name: string; readonly isMain: boolean }[];
}

/** The made-up computer (exported for the fakes that change one part of it). */
export const COMPUTER: SystemController = {
  userName: "The Owner",
  userInitials: "O",
  userAddress: "owner@example.com",
  computer: { name: "Studio Laptop", model: "14-inch laptop, 2026", chip: "12-core processor", memory: "32 GB", version: "1.4 (2026.12.18)" },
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
    { id: "google", provider: "Google", address: "owner@example.com", fills: ["Mail", "Calendar", "Contacts"] },
    { id: "work", provider: "Work Mail", address: "owner@work.example", fills: ["Mail", "Calendar"] },
    { id: "apple", provider: "Apple Account", address: "owner@example.net", fills: ["Calendar", "Contacts", "Photos"] },
  ],
  people: [
    { name: "Partner", initials: "P", role: "Administrator" },
    { name: "Child", initials: "C", role: "Standard, with limits" },
  ],
  apps: [
    { id: "browser", name: "Browser", size: "412 MB", camera: true, microphone: true, batteryShare: 31 },
    { id: "calls", name: "Video Calls", size: "286 MB", camera: true, microphone: true, opensAtSignIn: true, batteryShare: 22 },
    { id: "music", name: "Music Player", size: "198 MB", microphone: true, isBackground: true, batteryShare: 9 },
    { id: "notes", name: "Notes", size: "54 MB", batteryShare: 3 },
    { id: "photos", name: "Photo Editor", size: "1.2 GB", batteryShare: 6 },
    { id: "chat", name: "Team Chat", size: "340 MB", opensAtSignIn: true, batteryShare: 12 },
  ],
  backup: { state: "ok", last: "20 minutes ago", next: "in 40 minutes", destination: "Studio Drive", oldest: "March 3, 2026" },
  update: { state: "current", version: "1.4", checked: "today at 9:12 AM", previous: "1.3", previousDate: "December 2" },
  battery: { level: 82, left: "about 9 hours", isCharging: false },
  disk: { total: 512, used: [
    { label: "Apps", gigabytes: 61, tone: "apps" },
    { label: "Your Files", gigabytes: 188, tone: "files" },
    { label: "System", gigabytes: 14, tone: "system" },
    { label: "File History", gigabytes: 37, tone: "history" },
  ] },
  displays: [{ name: "Built-in Display", isMain: true }],
};

export const useSystem = controller(function useSystem(): SystemController {
  return COMPUTER;
});
