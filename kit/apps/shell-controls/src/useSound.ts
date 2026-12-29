// The computer's sound as the bar's item and the column's tile show it, and what they ask of it: the
// controller of both (kit/docs/app-structure.md).
import { useCallback, useRef, useState } from "react";
import { openSettings } from "@rouge-kit/apps";
import { controller, log } from "@rouge-kit/react";
import { useSoundOutput } from "@rouge-kit/shell-db/soundOutput";
import { sound, useSystemValue, useSystemWrite, type NamedSoundDevice } from "@rouge-kit/system";
import { soundRows, type SoundRow } from "./soundModel.ts";
import { useHasSettings } from "./useHasSettings.ts";
import { useVolume } from "./useVolume.ts";

//
// Types.
//

export interface SoundController {
  /** `absent` with no sound server or session manager: there is no item and no tile. */
  readonly state: "absent" | "unknown" | "there";
  /** The output in use; undefined where there is none. */
  readonly output: (NamedSoundDevice & { readonly isMuted: boolean }) | undefined;
  /** 0 to 1, and 0 while muted; undefined with no output. */
  readonly level: number | undefined;
  readonly outputs: readonly SoundRow[];
  readonly inputs: readonly SoundRow[];
  /** The device that could not be chosen at the last press. */
  readonly failure: SoundRow | undefined;
  /** The computer has Settings, so that the menu can open its Sound page. */
  readonly hasSettings: boolean;
  /** Ends the mute, as the volume's keys do. */
  readonly setLevel: (level: number) => void;
  readonly setMuted: (isMuted: boolean) => void;
  readonly chooseOutput: (row: SoundRow) => void;
  readonly chooseInput: (row: SoundRow) => void;
  /** Only for a press by the person, first thing in its handler. */
  readonly openSoundSettings: () => void;
}

//
// Controller.
//

export const useSound = controller(function useSound(isMenuOpen: boolean): SoundController {
  const read = useSoundOutput();
  const { level, setLevel } = useVolume();
  // Followed for as long as this is on screen, so that a menu is whole in its first frame.
  const listed = useSystemValue(sound.devices);
  const devices = listed.kind === "value" ? listed.value : undefined;
  const { set: setOutput } = useSystemWrite(sound.output);
  const { set: choose, refusal } = useSystemWrite(sound.devices);
  const shown = useRef<{ outputs: readonly SoundRow[]; inputs: readonly SoundRow[] }>({ outputs: [], inputs: [] });
  const before = isMenuOpen ? shown.current : { outputs: [], inputs: [] };
  shown.current = { outputs: soundRows(before.outputs, devices?.outputs ?? []), inputs: soundRows(before.inputs, devices?.inputs ?? []) };
  const [asked, setAsked] = useState<SoundRow | undefined>(undefined);
  const output = read.kind === "value" && read.value.isPresent ? read.value : undefined;

  const chooseOutput = useCallback((row: SoundRow) => {
    setAsked(row);
    choose({ output: row.id });
  }, [choose]);
  const chooseInput = useCallback((row: SoundRow) => {
    setAsked(row);
    choose({ input: row.id });
  }, [choose]);
  const openSoundSettings = useCallback(() => {
    void openSettings({ page: "sound" }).then(({ kind }) => {
      if (kind === "unconfirmed") log("[sound menu] Settings did not answer");
    });
  }, []);

  return {
    state: read.kind === "value" ? "there" : read.kind === "noService" ? "absent" : "unknown",
    output: output && { name: output.name, kind: output.kind, number: output.number, isMuted: output.isMuted === true },
    level,
    outputs: shown.current.outputs,
    inputs: shown.current.inputs,
    failure: refusal && asked,
    hasSettings: useHasSettings(),
    setLevel,
    setMuted: useCallback((isMuted: boolean) => setOutput({ isMuted }), [setOutput]),
    chooseOutput,
    chooseInput,
    openSoundSettings,
  };
});
