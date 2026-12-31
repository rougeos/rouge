import { useState, type FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes, usePassword, useViewSize } from "@rouge-kit/react";
import { sampleRecoveryKey } from "@rouge-kit/system/first-account/testing";
import { useSetupAccount } from "./useSetupAccount.ts";
import { computerDraft, type ComputerReading, type InstallerSuggestions } from "./computerAnswers.ts";
import { ComputerSetup } from "./computerSetup.tsx";
import { exampleCities } from "./exampleCities.ts";
import { useSetupZone } from "./useSetupZone.ts";
import { useComputerSetup } from "./useComputerSetup.ts";
import { useSetupNetwork, type SetupNetworkRow } from "./useSetupNetwork.ts";

//
// Constants.
//

const STAGE = { group: "Apps/Onboarding", size: [1080, 680], padding: 0, moving: true } as const;
const EMPTY = { inForce: undefined, kept: { kind: "unanswered" } } as const;
const LAYOUTS = [
  { layout: "us", variant: "", name: "English (US)", englishName: "English (US)" },
  { layout: "fr", variant: "", name: "French", englishName: "French" },
  { layout: "ch", variant: "fr", name: "French (Switzerland)", englishName: "French (Switzerland)" },
];

const ROWS: readonly SetupNetworkRow[] = ["Home", "Home 5G", "Corner Café", "Library"].map((text, index) => ({
  id: String(index),
  isConnected: false,
  target: {
    name: { text, bytes: Buffer.from(text).toString("base64") }, security: index >= 2 ? "open" : "password",
    savedId: undefined, bars: 3, hasWrongPassword: false,
  },
}));

// The person's draft and any confirmed settings are confined to this entry.
const example = (values: ComputerReading, setValues: (next: ComputerReading) => void, initialPrompt?: SetupNetworkRow, showsKey?: boolean) => [
  ...exampleCities,
  fake(useSetupAccount, () => ({
    offered: "sample-pc", isSaving: false, hasFailed: false, create() {},
  })),
  fake(useSetupZone, () => ({
    status: "ready",
    zones: ["America/Los_Angeles", "America/Chicago", "Etc/UTC"],
    saved: values.timeZone?.inForce,
    isSaving: false,
    failure: undefined,
    retry: () => {},
    save: async zone => {
      setValues({ ...values, timeZone: { inForce: zone, kept: { kind: "answered", value: zone } } });
      return true;
    },
  })),
  fake(useSetupNetwork, function useSample() {
    const [prompt, choose] = useState(initialPrompt);
    const password = usePassword({ onExpire: () => choose(undefined) });
    const dismiss = () => {
      password.clear();
      choose(undefined);
    };
    return {
      state: {
        kind: "value",
        value: {
          internet: "offline", cable: "none", isKept: true, isMetered: undefined, signInPage: undefined, savedRevision: 0,
          wifi: { isOn: true, heldOffBy: undefined, joining: undefined, joined: undefined },
        },
      },
      nearby: { kind: "list", networks: ROWS.map(row => row.target), isComplete: true, isLooking: false },
      rows: ROWS, prompt, password, needsPassword: prompt?.target.security === "password", isJoining: false,
      result: undefined, choose, join: dismiss, dismiss, checkAgain: undefined,
    };
  }),
  fake(useViewSize, () => ({ width: STAGE.size[0], height: STAGE.size[1] })),
  fake(useComputerSetup, function useExample() {
    return {
      account: showsKey
        ? { kind: "key", recoveryKey: sampleRecoveryKey, confirm() {}, leave() {} }
        : { kind: "ready", create() {} },
      reading: values, layouts: LAYOUTS,
      battery: {
        isPresent: true, percentage: 82, state: "discharging", timeToEmpty: undefined, timeToFull: undefined,
        health: undefined, chargeCycles: undefined, warning: "none",
      },
      connection: { kind: "none" }, isSaving: false, failure: undefined,
      save: async ({ language, keyboard }) => {
        setValues({
          timeZone: values.timeZone,
          language: { inForce: language, kept: { kind: "answered", value: language } },
          keyboard: { inForce: keyboard, kept: { kind: "answered", value: keyboard } },
        });
        return true;
      },
    };
  }),
];

const US = { layout: "us", variant: "" };
const DEFAULT = { inForce: US, kept: EMPTY.kept };
const NEW = { language: EMPTY, keyboard: DEFAULT, timeZone: EMPTY };
const PARTIAL: ComputerReading = {
  language: { inForce: "fr_CH.UTF-8", kept: { kind: "answered", value: "fr_CH.UTF-8" } },
  keyboard: DEFAULT,
  timeZone: EMPTY,
};
const COMPLETE: ComputerReading = {
  timeZone: EMPTY,
  language: { inForce: "en_US.UTF-8", kept: { kind: "answered", value: "en_US.UTF-8" } },
  keyboard: { inForce: US, kept: { kind: "answered", value: US } },
};

const NAMED: ComputerReading = {
  ...COMPLETE,
  timeZone: { inForce: "Etc/UTC", kept: { kind: "answered", value: "Etc/UTC" } },
};

//
// Props.
//

interface ComputerExampleProps {
  readonly initial: ComputerReading;
  readonly suggestions?: InstallerSuggestions;
  readonly prompt?: SetupNetworkRow;
  readonly page?: "zone" | "account" | "recovery";
}

//
// Component.
//

const ComputerExample: FC<ComputerExampleProps> = props => {
  const { initial, suggestions, prompt, page } = props;
  const [values, setValues] = useState(initial);
  const [draft] = useState(() => {
    const draft = computerDraft();
    if (page) {
      draft.keep({ edits: {}, page: page === "zone" ? "zone" : "account" });
    }
    return draft;
  });
  return (
    <Fakes fakes={example(values, setValues, prompt, page === "recovery")}>
      <ComputerSetup draft={draft} suggestions={suggestions ?? {}} settings={undefined} network={undefined} isFrozen={isSnapshot()} />
    </Fakes>
  );
};

export const Welcome = entry("Welcome to Rouge", () => <ComputerExample initial={NEW} />, STAGE);

export const Language = entry("Language and keyboard", () => (
  <ComputerExample initial={PARTIAL} suggestions={{ keyboard: { layout: "ch", variant: "fr" } }} />
), STAGE);

export const Wifi = entry("Wi-Fi", () => <ComputerExample initial={COMPLETE} />, STAGE);

export const Join = entry("Join Wi-Fi Network", () => (
  <Preview>
    <ComputerExample initial={COMPLETE} prompt={ROWS[0]} />
  </Preview>
), STAGE);

export const TimeZone = entry("Choose a time zone", () => (
  <ComputerExample initial={COMPLETE} page="zone" suggestions={{ timeZone: "America/Los_Angeles" }} />
), STAGE);


export const Account = entry("Your first account", () => (
  <ComputerExample initial={NAMED} page="account" />
), STAGE);

export const Recovery = entry("Save your recovery key", () => (
  <ComputerExample initial={NAMED} page="recovery" />
), STAGE);
