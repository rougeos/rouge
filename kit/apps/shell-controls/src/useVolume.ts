// The default output's volume, read and set: the volume bar's controller (kit/docs/app-structure.md).
import { useCallback } from "react";
import { controller } from "@rouge-kit/react";
import { useSoundOutput } from "@rouge-kit/shell-db/soundOutput";
import { sound, useSystemWrite } from "@rouge-kit/system";

//
// Types.
//

export interface VolumeController {
  /** 0 to 1, and 0 while muted; undefined with no sound server or no output. */
  readonly level: number | undefined;
  readonly setLevel: (level: number) => void;
}

//
// Controller.
//

export const useVolume = controller(function useVolume(): VolumeController {
  const read = useSoundOutput();
  const { set } = useSystemWrite(sound.output);
  const output = read.kind === "value" && read.value.isPresent ? read.value : undefined;
  const isMuted = output?.isMuted === true;
  const level = output?.volume === undefined ? undefined : isMuted ? 0 : Math.min(1, output.volume);
  const setLevel = useCallback((next: number) => {
    if (isMuted) {
      set({ isMuted: false });
    }
    set({ volume: next });
  }, [isMuted, set]);

  return { level, setLevel };
});
