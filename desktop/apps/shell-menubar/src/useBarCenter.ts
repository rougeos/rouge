// What the middle of the bar holds (T555): the controller of BarCenter, the rules of the Desktop
// prototype's useBarCenter (T194) for what the bar shows, Caps Lock, the volume, the display's
// brightness and the keyboard's light.
//
// The rules of what is under the bar, and when, are useCenterRules'; this tells them of each change.
//
// Caps Lock is a state on the compositor's feed (@rouge-kit/shell-feed), the latest only: the first state
// the bar reads is where it starts, not a change, and two presses within one of the feed's lines
// (16 ms) are no change.
//
// The volume is the default sound output's (@rouge-kit/system, `sound.output`), and the pill shows
// it as read back, never as asked, so a refused change shows nothing new. Only a volume key brings
// the pill down (T3149): a change made on screen (the slider of Control Center or of the Sound menu,
// Settings) or by an app shows nothing. What is read back shows for as long as a level stays after
// the last key. A change is one of the volume or the mute on the same output; the first value read,
// a value read again after the helper's restart, and a change of output (the output's overlay comes
// later) are where the bar starts, not changes.
//
// The volume keys (the feed's `volumeUp`, `volumeDown`, `mute`; keys = system) set it, as the
// prototype does and, where it does not say, as the classic overlay did (D63):
//
// - Up and down step by a sixteenth, from the step nearest the level, between silent and full:
//   the keys never amplify. Above full (amplified elsewhere), up changes nothing and down goes to
//   the step under full.
// - Up or down while muted also unmutes (the prototype's). Mute turns the mute on or off and
//   keeps the level, which the pill shows faint.
// - Each key press shows or keeps the pill, even one that changes nothing (up at full), with the
//   value read back so far; the value read back follows.
// - A held key steps at the compositor's repeat. Each step is sent, and the next step counts from
//   the one asked last until it is read back (or refused, or a second has passed), so that steps
//   are not lost while a write is under way. The family replaces a waiting write with a later one
//   of its kind, so a held key never queues; what is shown never goes back.
// - With no sound service, no output or the value not known yet, the keys do nothing visible: the
//   prototype has no form for it.
//
// The brightness keys (`brightnessUp`, `brightnessDown`, `keyboardLightUp`, `keyboardLightDown`;
// T1262) ask the power service (com.rougeos.Power) for a step of a sixteenth of the range. The
// service decides the level (the lowest light, automatic brightness, what is remembered) and the
// pill shows the one it answers, at the end of the range too:
//
// - One call is under way at a time. The steps of a held key that come meanwhile are added up into
//   the next one, so nothing queues.
// - With no service, a refusal or a light the computer does not have, nothing shows, the waiting
//   steps are dropped, and the next key asks again. A failure is logged once.
// - The service is not followed: a change that no key made (automatic brightness, Settings, the
//   keyboard's light going out while nobody types) shows nothing.
//
// While the screen is locked (T2219) all of this goes on: the keys act, and what the pill shows is said
// to the compositor too, for the locked screen, which passes on what a key made alone.
//
// Without a feed (the canvas, a bar the compositor did not start) no key comes and Caps Lock does
// not change, so nothing shows.
import { useEffect, useMemo, useRef } from "react";
import { controller } from "@rouge-kit/react";
import { log } from "@rouge-kit/react/platform";
import { useSoundOutput } from "@rouge-kit/shell-db/soundOutput";
import { brightnessStep, callService, lights, sound, useSystemWrite, type Light } from "@rouge-kit/system";
import { LIGHT_STEP_BPS, OVERLAY_STAY_LEVEL_MS, VOLUME_STEPS, type SystemChange } from "./overlay.ts";
import { sayLevel, watchCapsLock, watchSystemKeys, type SystemKey } from "@rouge-kit/shell-feed";
import { useCenterRules, type CenterRules } from "./useCenterRules.ts";

//
// Types.
//

export type BarCenterController = Omit<CenterRules, "show">;

/** The default output, with its volume and mute known. */
interface Heard {
  readonly name: string | undefined;
  readonly volume: number;
  readonly isMuted: boolean;
}

/** What was asked of the output last, until it is read back: what the next key counts from. */
interface Aim {
  readonly volume?: number;
  readonly isMuted?: boolean;
  readonly at: number;
}

//
// Constants.
//

/** How long a value asked is counted from without being read back. */
const AIM_MS = 1000;

/** How near a value read back is to the one asked, for it to be that one (the family writes three
 *  decimals, and reads back the server's own rounding). */
const SAME_VOLUME = 0.002;

/** What each brightness key asks for. */
const LIGHT_KEYS: Partial<Record<SystemKey, { readonly light: Light; readonly by: number }>> = {
  brightnessUp: { light: "display", by: LIGHT_STEP_BPS },
  brightnessDown: { light: "display", by: -LIGHT_STEP_BPS },
  keyboardLightUp: { light: "keyboard", by: LIGHT_STEP_BPS },
  keyboardLightDown: { light: "keyboard", by: -LIGHT_STEP_BPS },
};

//
// Controller.
//

export const useBarCenter = controller(function useBarCenter(hasNowPlaying: boolean, isPanelWanted: boolean): BarCenterController {
  const { show: showInBar, ...center } = useCenterRules(hasNowPlaying, isPanelWanted);
  const output = useSoundOutput();
  const write = useSystemWrite(sound.output);
  // The output with its volume and mute both known; otherwise none, and the keys do nothing.
  const value = output.kind === "value" ? output.value : undefined;
  const present = useMemo<Heard | undefined>(
    () => (value?.isPresent && value.volume !== undefined && value.isMuted !== undefined ? { name: value.name, volume: value.volume, isMuted: value.isMuted } : undefined),
    [value],
  );
  const known = useRef<Heard | undefined>(undefined);
  const aim = useRef<Aim | undefined>(undefined);
  // When a volume key was pressed last.
  const keyAt = useRef<number | undefined>(undefined);
  // What a key acts on: the output read back and the write, as of the last render.
  const latest = useRef({ present, set: write.set });
  latest.current = { present, set: write.set };

  // Behind the lock the bar is not seen: the locked screen has a pill of its own, for what a key changed.
  const show = (change: SystemChange) => {
    showInBar(change);
    if (change.kind !== "capsLock") {
      sayLevel({ kind: change.kind, level: change.level, isMuted: change.kind === "volume" && change.isMuted });
    }
  };

  // Caps Lock, from the feed.
  useEffect(() => {
    let isKnown: boolean | undefined;
    const caps = watchCapsLock(isOn => {
      if (isOn !== undefined && isKnown !== undefined) {
        show({ kind: "capsLock", isOn });
      }
      isKnown = isOn;
    });
    isKnown = caps.now;
    return () => caps.stop();
  }, []);

  // The volume and the mute as read back: a change on the same output shows, after a key alone.
  useEffect(() => {
    const before = known.current;
    known.current = present;
    const a = aim.current;
    if (present !== undefined && a !== undefined && (a.volume === undefined || Math.abs(present.volume - a.volume) < SAME_VOLUME) && (a.isMuted === undefined || present.isMuted === a.isMuted)) {
      aim.current = undefined;
    }
    if (present === undefined || before === undefined || before.name !== present.name) {
      return;
    }
    const isOfKey = keyAt.current !== undefined && Date.now() - keyAt.current < OVERLAY_STAY_LEVEL_MS;
    if (isOfKey && (before.volume !== present.volume || before.isMuted !== present.isMuted)) {
      show({ kind: "volume", level: present.volume, isMuted: present.isMuted });
    }
  }, [present]);

  // A refused or unavailable write is not counted from.
  useEffect(() => {
    if (write.refusal !== undefined) {
      aim.current = undefined;
    }
  }, [write.refusal]);

  // The brightness keys: the service makes each step, and the pill shows what it answers.
  useEffect(() => {
    // The steps asked for by keys and not sent yet, for each light.
    const waiting: Record<Light, number> = { display: 0, keyboard: 0 };
    let isAsking = false;
    let isOver = false;
    let hasSaidFailure = false;
    const ask = async () => {
      isAsking = true;
      while (!isOver && (waiting.display !== 0 || waiting.keyboard !== 0)) {
        const target: Light = waiting.display !== 0 ? "display" : "keyboard";
        const delta_bps = waiting[target];
        waiting[target] = 0;
        const answer = await callService(brightnessStep, { target, delta_bps });
        // 0 is a light at its lowest, and also the answer for one that is not there.
        const there = answer.kind === "done" && answer.value === 0 ? await callService(lights, {}) : undefined;
        if (isOver) {
          return;
        }
        const failure = answer.kind !== "done" ? answer : there !== undefined && there.kind !== "done" ? there : undefined;
        if (failure !== undefined) {
          waiting.display = 0;
          waiting.keyboard = 0;
          if (!hasSaidFailure) {
            hasSaidFailure = true;
            log(`[menu-bar] the power service did not step the ${target}'s light: ${failure.kind === "failed" ? failure.error : failure.reason}`);
          }
        } else if (answer.kind === "done" && (there === undefined || (there.kind === "done" && there.value[target]))) {
          show({ kind: target === "display" ? "brightness" : "keyboard", level: answer.value / 10_000 });
        }
      }
      isAsking = false;
    };
    const stop = watchSystemKeys((key: SystemKey) => {
      const step = LIGHT_KEYS[key];
      if (step === undefined) {
        return;
      }
      // The service takes a step of the whole range at most.
      waiting[step.light] = Math.max(-10_000, Math.min(10_000, waiting[step.light] + step.by));
      if (!isAsking) {
        ask();
      }
    });
    return () => {
      isOver = true;
      stop();
    };
  }, []);

  // The volume's keys.
  useEffect(
    () =>
      watchSystemKeys((key: SystemKey) => {
        const { present: o, set } = latest.current;
        if (o === undefined || (key !== "volumeUp" && key !== "volumeDown" && key !== "mute")) {
          return;
        }
        const now = Date.now();
        keyAt.current = now;
        const a = aim.current !== undefined && now - aim.current.at < AIM_MS ? aim.current : undefined;
        const volume = a?.volume ?? o.volume;
        const isMuted = a?.isMuted ?? o.isMuted;
        let nextVolume: number | undefined;
        let nextMuted: boolean | undefined;
        if (key === "mute") {
          nextMuted = !isMuted;
        } else {
          nextMuted = isMuted ? false : undefined;
          const step = Math.min(VOLUME_STEPS, Math.round(volume * VOLUME_STEPS));
          if (key === "volumeUp" && volume < 1) {
            nextVolume = Math.min(VOLUME_STEPS, step + 1) / VOLUME_STEPS;
          } else if (key === "volumeDown" && volume > 0) {
            nextVolume = Math.max(0, step - 1) / VOLUME_STEPS;
          }
        }
        if (nextMuted !== undefined || nextVolume !== undefined) {
          aim.current = { volume: nextVolume ?? a?.volume, isMuted: nextMuted ?? a?.isMuted, at: now };
        }
        if (nextMuted !== undefined) {
          set({ isMuted: nextMuted });
        }
        if (nextVolume !== undefined) {
          set({ volume: nextVolume });
        }
        show({ kind: "volume", level: o.volume, isMuted: o.isMuted });
      }),
    [],
  );

  return center;
});
