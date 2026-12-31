// Made-up sound for the canvas and the checks: a controller of `useSound` in a given state.
import type { SoundRow } from "./soundModel.ts";
import type { SoundController } from "./useSound.ts";

/** A device with a name of its own, as one connected by USB. */
export const fixtureSoundRow = (id: number, name: string | undefined, isDefault = false): SoundRow =>
  ({ id, name, kind: undefined, number: undefined, isDefault, isGone: false });

export const fixtureOutputs = [fixtureSoundRow(1, "Built-in Speakers", true), fixtureSoundRow(2, "Studio Display")] as const;
export const fixtureOutput = { name: "Built-in Speakers", kind: undefined, number: undefined, isMuted: false } as const;
export const fixtureInputs = [fixtureSoundRow(3, "Built-in Microphone", true), fixtureSoundRow(4, "Headset Microphone")] as const;

/** What the sound server's list holds (`sound.devices`): the devices above, and a screen and a
 *  line input with nothing connected, which the menu does not show. */
export const fixtureSoundDevices = {
  outputs: fixtureOutputs,
  inputs: fixtureInputs,
  disconnectedOutputs: [fixtureSoundRow(5, "Screen")],
  disconnectedInputs: [fixtureSoundRow(6, "Line In")],
} as const;

export function soundFixture(changes: Partial<SoundController> = {}): SoundController {
  return {
    state: "there",
    output: fixtureOutput,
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
