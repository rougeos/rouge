import { useLayoutEffect, useRef } from "react";
import { controller } from "@rouge-kit/react";
import {
  current, useSystemValue, useSystemWrite, type SoundOutput, type SoundOutputWrite,
  type SystemRefusal, type SystemValue, type WritableSource,
} from "@rouge-kit/system";

export type Output = WritableSource<SoundOutput, SoundOutputWrite>;

export interface SoundOutputController {
  readonly value: SystemValue<SoundOutput>;
  readonly isPending: boolean;
  readonly refusal: SystemRefusal | undefined;
  readonly onVolume: ((volume: number) => void) | undefined;
  readonly onMute: ((isMuted: boolean) => void) | undefined;
}

export const useSoundOutput = controller(function useSoundOutput(source: Output): SoundOutputController {
  const value = useSystemValue(source);
  const { set, refusal, isPending } = useSystemWrite(source);
  const output = value.kind === "value" && value.value.isPresent ? value.value : undefined;
  const active = useRef<((asked: SoundOutputWrite) => void) | undefined>(undefined);

  // Do not apply an old press to a newly selected output. Set only the field
  // the person touched. Its value on screen comes back through the subscription.
  const change = (asked: SoundOutputWrite) => {
    if (active.current !== change || current(source) !== value) {
      return;
    }
    active.current = undefined;
    set(asked);
  };
  useLayoutEffect(() => {
    active.current = isPending ? undefined : change;
    return () => {
      active.current = undefined;
    };
  }, [change, isPending]);

  return {
    value, isPending, refusal,
    onVolume: output?.volume !== undefined && !isPending ? volume => {
      if (volume >= 0 && volume <= 1 && volume !== output.volume) {
        change({ volume });
      }
    } : undefined,
    onMute: output?.isMuted !== undefined && !isPending ? isMuted => {
      if (isMuted !== output.isMuted) {
        change({ isMuted });
      }
    } : undefined,
  };
});
