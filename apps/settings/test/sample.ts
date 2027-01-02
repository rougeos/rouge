// Made-up readings for every controller of the window, for the tests that draw all of it. The
// computer, its devices and its people are invented; nothing is read and nothing changes.
import { fake, usePassword, type Fake } from "@rouge-kit/react";
import { useAccount } from "../src/useAccount.ts";
import { useAppearance } from "../src/useAppearance.ts";
import { useAppPermissions } from "../src/useAppPermissions.ts";
import { useBatteryStatus } from "../src/useBatteryStatus.ts";
import { useBluetoothPage } from "../src/useBluetoothPage.ts";
import { useChangePassword } from "../src/useChangePassword.ts";
import { useDeveloperMode } from "../src/useDeveloperMode.ts";
import { useEnvironmentFolders } from "../src/useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "../src/useEnvironmentLinks.ts";
import { useEnvironments } from "../src/useEnvironments.ts";
import { useKeyboard } from "../src/useKeyboard.ts";
import { useImageLocales } from "../src/useImageLocales.ts";
import { useKeyboardLayouts } from "../src/useKeyboardLayouts.ts";
import { useLanguageSettings } from "../src/useLanguageSettings.ts";
import { useProjectsFolder } from "../src/useProjectsFolder.ts";
import { useReopening } from "../src/useReopening.ts";
import { useSleepTimes } from "../src/useSleepTimes.ts";
import { useSoundOutput } from "../src/useSoundOutput.ts";
import { useTime } from "../src/useTime.ts";
import { useWallpaper } from "../src/useWallpaper.ts";
import { useWifi } from "../src/useWifi.ts";

//
// Constants.
//

const done = async () => undefined;
const nothing = () => {};
const name = (text: string) => ({ text, bytes: text });
const seen = (text: string, bars: 1 | 2 | 3, security: "open" | "password") =>
  ({ key: text, number: 1, canJoin: true, target: { name: name(text), security, bars, savedId: undefined, hasWrongPassword: false } });

const LAYOUTS = [{ layout: "us", variant: "", name: "English (US)", englishName: "English (US)" },
  { layout: "fr", variant: "", name: "French", englishName: "French" }];

/** A laptop with everything there: what every page draws when all is known. */
export const SAMPLE: readonly Fake[] = [
  fake(useAppearance, () => ({
    value: { kind: "value" as const, value: {
      colorScheme: undefined, accentColor: undefined, accentFollowsWallpaper: false, contrast: undefined,
      isMotionReduced: undefined, isColoringOtherApps: undefined,
    } },
    desktop: { picture: undefined }, refusal: undefined,
    changes: { onScheme: nothing, onAccent: nothing, onFollow: nothing },
  })),
  fake(useWallpaper, () => ({
    value: { kind: "value" as const, value: { picture: undefined, choice: "gradient" as const } },
    offered: [], chosen: "gradient" as const, refusal: undefined, onChoose: nothing,
  })),
  fake(useAccount, () => ({ isAdministrator: true, hasDevMode: true, isChecking: false, initials: "AL", onRetry: nothing })),
  fake(useBatteryStatus, () => ({
    status: "battery" as const, level: 72, state: "discharging" as const, timeToEmpty: 4 * 3600, timeToFull: undefined,
    health: 93, chargeCycles: 124,
  })),
  fake(useSleepTimes, () => ({ state: { status: "ready" as const, times: { battery: 600, plugged: 1800, canEdit: true } }, change: nothing, check: undefined })),
  fake(useSoundOutput, () => ({
    value: { kind: "value" as const, value: { isPresent: true, name: "Speakers", kind: undefined, number: undefined, volume: 0.4, isMuted: false } },
    isPending: false, refusal: undefined, onVolume: nothing, onMute: nothing,
  })),
  fake(useWifi, function useSampleWifi() {
    const password = usePassword();
    return {
      value: {
        kind: "value" as const,
        value: {
          internet: "online" as const, signInPage: undefined, isKept: true, isMetered: false, savedRevision: 1, cable: "none" as const,
          wifi: {
            isOn: true, heldOffBy: undefined, joining: undefined,
            joined: { name: name("Maple House"), security: "password" as const, bars: 3 as const, savedId: "home", addresses: [] },
          },
        },
      },
      nearby: { kind: "list" as const, networks: [], isLooking: false, isComplete: true },
      rows: [seen("Corner Café", 2, "open"), seen("Library Guest", 2, "password"), seen("Platform 4", 1, "password")],
      pending: undefined, answer: undefined, prompt: undefined, password, invalid: undefined,
      onSwitch: nothing, onLeave: nothing, onJoin: nothing, onSubmit: nothing, onCancel: nothing, onCheck: nothing,
    };
  }),
  fake(useBluetoothPage, () => {
    const device = (id: string, text: string, kind: "headphones" | "mouse", link: "connected" | "notConnected", battery: number | undefined) => ({
      device: id, name: { text }, number: 1, kind, link, hasFailed: false, battery, isLastKeyboard: false, isLastPointer: false,
      may: [link === "connected" ? "disconnect" as const : "connect" as const, "forget" as const],
    });
    const devices = [device("a", "Studio Headphones", "headphones", "connected", 80), device("b", "Travel Mouse", "mouse", "notConnected", undefined)];
    return {
      value: { kind: "value" as const, value: { power: "on" as const, offLeavesNoKeyboard: false, offLeavesNoPointer: false, devices } },
      isOn: true, pending: undefined, failure: undefined, warning: undefined,
      onPower: nothing, onDevice: nothing, onConfirm: nothing, onCancel: nothing,
    };
  }),
  fake(useKeyboard, () => ({
    value: { kind: "value" as const, value: { shortcutKey: undefined, methods: [{ layout: "fr" }, { typing: "korean" }], isForgettingWords: false } },
    refusal: undefined, forgetRefusal: undefined, forgetting: "none" as const, hasFirst: false,
    changes: { onAdd: nothing, onMove: nothing, onRemove: nothing, onAskForget: nothing },
    onCancelForget: nothing, onConfirmForget: undefined,
  })),
  fake(useKeyboardLayouts, () => ({ own: { layout: "us", variant: "" }, layouts: LAYOUTS, available: LAYOUTS })),
  fake(useLanguageSettings, () => ({
    status: "ready" as const, revision: 1, language: "en_US.UTF-8", moreLanguages: ["fr_FR.UTF-8"], formats: undefined,
    computerLanguage: "en_US.UTF-8", isLanguageWaiting: false, isMoreWaiting: false, isFormatsWaiting: false, canChange: true,
    isPending: false, unsaved: undefined, onSave: done, onDiscard: nothing,
  })),
  fake(useImageLocales, () => ({ status: "listed" as const, locales: ["en_US.UTF-8", "fr_FR.UTF-8"] })),
  fake(useTime, () => ({ status: "known" as const, now: new Date("2026-01-15T09:30:00Z"), zone: "Europe/Paris" })),
  fake(useReopening, () => ({ isOn: true, isUnavailable: false, refusal: undefined, onChange: nothing })),
  fake(useDeveloperMode, function useSampleDeveloperMode() {
    const password = usePassword();
    return {
      isOn: true, isConfirming: false, isPending: false, canChange: true, password, seconds: 0, result: undefined,
      onChange: nothing, onCancel: nothing, onSubmit: nothing, onRefresh: nothing,
    };
  }),
  fake(useChangePassword, function useSamplePasswords() {
    const password = usePassword();
    const newPassword = usePassword();
    const repeat = usePassword();
    return {
      status: "ready" as const, isKnownToAdministrator: false, password, newPassword, repeat, isPending: false, canChange: true,
      seconds: 0, result: undefined, invalid: undefined, onSubmit: nothing, onCancel: nothing,
    };
  }),
  fake(useAppPermissions, () => ({
    status: "ready" as const, isIncomplete: false, saving: undefined, problem: undefined, set: nothing, refresh: nothing,
    microphone: [{ id: "org.example.Calls", name: "Calls", state: "yes" as const }, { id: "org.example.Recorder", name: "Recorder", state: "no" as const }],
    identity: [{ id: "org.example.Vault", name: "Vault", state: "yes" as const }],
  })),
  fake(useEnvironments, () => ({
    status: "ready" as const, imagesStatus: "ready" as const, isSaving: false, problem: undefined, refusedFolder: undefined,
    restartNeeded: [], images: [{ id: "full", image: "example/full:1", name: "Full 1", isDefault: true }], pastImages: [],
    environments: [{
      id: "tools", name: "Tools", color: "blue" as const, image: "example/full:1", folders: [], state: "stopped" as const,
      sessions: [], ended: [], setup: { kind: "ready" as const },
    }],
    create: done, rename: async () => false, setColor: nothing, setFolders: nothing, refresh: nothing, clearProblem: nothing,
  })),
  fake(useEnvironmentLinks, () => ({
    status: "loading" as const, apps: [], environments: [], saving: undefined, problem: undefined, refusal: undefined,
    changeLink: async () => {}, refresh: nothing,
  })),
  fake(useProjectsFolder, () => ({ isPending: false, path: "/home/sample/Projects" })),
  fake(useEnvironmentFolders, () => ({ home: "/home/sample", places: [], canChoose: false, isChoosing: false, problem: undefined, choose: nothing })),
];
