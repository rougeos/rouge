import { useState } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes, usePassword, useViewSize } from "@rouge-kit/react";
import { computerDraft, type ComputerReading } from "./computerAnswers.ts";
import { ComputerSetup } from "./computerSetup.tsx";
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
const example = (reading: ComputerReading, initialPrompt?: SetupNetworkRow) => [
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
    const [values, setValues] = useState(reading);
    return {
      isNew: true, reading: values, layouts: LAYOUTS,
      battery: {
        isPresent: true, percentage: 82, state: "discharging", timeToEmpty: undefined, timeToFull: undefined,
        health: undefined, chargeCycles: undefined, warning: "none",
      },
      connection: { kind: "none" }, isSaving: false, failure: undefined, askAgain: undefined,
      save: async ({ language, keyboard }) => {
        setValues({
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
const NEW = example({ language: EMPTY, keyboard: DEFAULT });
const PARTIAL = example({
  language: { inForce: "fr_CH.UTF-8", kept: { kind: "answered", value: "fr_CH.UTF-8" } },
  keyboard: DEFAULT,
});
const COMPLETE: ComputerReading = {
  language: { inForce: "en_US.UTF-8", kept: { kind: "answered", value: "en_US.UTF-8" } },
  keyboard: { inForce: US, kept: { kind: "answered", value: US } },
};
const NEARBY = example(COMPLETE);
const PROTECTED = example(COMPLETE, ROWS[0]);

//
// Component.
//

export const Welcome = entry("Welcome to Rouge", () => (
  <Fakes fakes={NEW}>
    <ComputerSetup draft={computerDraft()} suggestions={{}} settings={undefined} network={undefined} isFrozen={isSnapshot()} />
  </Fakes>
), STAGE);

export const Language = entry("Language and keyboard", () => (
  <Fakes fakes={PARTIAL}>
    <ComputerSetup draft={computerDraft()} suggestions={{ keyboard: { layout: "ch", variant: "fr" } }}
      settings={undefined} network={undefined} isFrozen={isSnapshot()} />
  </Fakes>
), STAGE);

export const Wifi = entry("Wi-Fi", () => (
  <Fakes fakes={NEARBY}>
    <ComputerSetup draft={computerDraft()} suggestions={{}} settings={undefined} network={undefined} isFrozen={isSnapshot()} />
  </Fakes>
), STAGE);

export const Join = entry("Join Wi-Fi Network", () => (
  <Fakes fakes={PROTECTED}>
    <Preview>
      <ComputerSetup draft={computerDraft()} suggestions={{}} settings={undefined} network={undefined} isFrozen={isSnapshot()} />
    </Preview>
  </Fakes>
), STAGE);
