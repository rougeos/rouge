// Made-up sound for the canvas and the checks: a controller of `useSound` in a given state.
import type { SoundRow } from "./soundModel.ts";
import type { SoundController } from "./useSound.ts";

export const fixtureSoundRow = (id: number, name: string | undefined, isDefault = false): SoundRow => ({ id, name, isDefault, isGone: false });

export const fixtureOutputs = [fixtureSoundRow(1, "Built-in Speakers", true), fixtureSoundRow(2, "Studio Display")] as const;
export const fixtureInputs = [fixtureSoundRow(3, "Built-in Microphone", true), fixtureSoundRow(4, "Headset Microphone")] as const;

export function soundFixture(changes: Partial<SoundController> = {}): SoundController {
  return {
    state: "there",
    output: { name: "Built-in Speakers", isMuted: false },
    level: 0.56,
    outputs: fixtureOutputs,
    inputs: fixtureInputs,
    failure: undefined,
    hasSettings: true,
    setLevel: () => undefined,
    setMuted: () => undefined,
    chooseOutput: () => undefined,
    chooseInput: () => undefined,
    openSoundSettings: () => undefined,
    ...changes,
  };
}
