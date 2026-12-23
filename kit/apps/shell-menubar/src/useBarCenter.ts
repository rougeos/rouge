// What the middle of the bar holds (T555): the controller of BarCenter, the rules of the Desktop
// prototype's useBarCenter (T194) for what the bar shows: Caps Lock and the volume, in the pill or
// in the now-playing panel's lower row. The owner, 2026-12-22: "I don't want to have the now playing
// disappear when an overlay appears, and I want to keep the previous anmation of overlays starting
// from 50% width. But expanding now playing should be exclusive with the overlay." So the
// now-playing item stays in the bar whatever happens; under the bar there is one thing at a time.
//
// - Rest: nothing under the bar.
// - A change: the overlay's pill grows out of the bar with it. It stays 1.5 s after the last
//   change of a level (the volume), 2 s after words (Caps Lock), and at least 1 s at rest once
//   out, then goes back.
// - Another change while the pill shows: the same pill, its content changing in place (a new level
//   moves, another kind cross-fades); the time starts again. Never two pills.
// - The panel: the pointer (or a press) asks for it. It comes out only while the pill is neither
//   out nor going back.
// - A change while the panel is out: shown in the panel's lower row, in place of the position, for
//   as long as it would have stayed in the pill. The panel going back ends it.
// - The pointer asking for the panel while the pill shows: the pill goes back at once, and the
//   panel comes out once it has gone (the pointer's act wins over a passing status).
// - Playback starting, stopping or changing track changes nothing under the bar, but that with
//   nothing playing there is no panel.
//
// Caps Lock is a state on the compositor's feed (shellFeed.ts), the latest only: the first state
// the bar reads is where it starts, not a change, and two presses within one of the feed's lines
// (16 ms) are no change.
//
// The volume is the default sound output's (@rouge-kit/system, `sound.output`), and the pill shows
// it as read back, never as asked: a change shows whoever made it (a key, another app), and a
// refused one shows nothing new. A change is one of the volume or the mute on the same output; the
// first value read, a value read again after the helper's restart, and a change of output (the
// output's overlay comes later) are where the bar starts, not changes.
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
// Without a feed (the canvas, a bar the compositor did not start) no key comes and Caps Lock does
// not change; the volume still shows when changed elsewhere.
import { useEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { sound, useSystemValue, useSystemWrite } from "@rouge-kit/system";
import { OVERLAY_GROW, OVERLAY_REST_MS, VOLUME_STEPS, overlayStay, type SystemChange } from "./overlay.ts";
import { watchCapsLock, watchSystemKeys, type SystemKey } from "./shellFeed.ts";

//
// Types.
//

export interface BarCenterController {
  /** The change the pill shows; kept while it goes back, so that its content leaves with it. */
  readonly change: SystemChange | undefined;
  readonly isOverlayShown: boolean;
  /** The panel may not come out: the pill is out, or going back. */
  readonly isPanelBlocked: boolean;
  /** The change shown in the panel's lower row while the panel is out, if any. */
  readonly panelChange: SystemChange | undefined;
}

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

//
// Controller.
//

export const useBarCenter = controller(function useBarCenter(hasNowPlaying: boolean, isPanelWanted: boolean): BarCenterController {
  const [change, setChange] = useState<SystemChange | undefined>(undefined);
  const [isOverlayShown, setOverlayShown] = useState(false);
  const [isLeaving, setLeaving] = useState(false);
  const [panelChange, setPanelChange] = useState<SystemChange | undefined>(undefined);
  const isPanelBlocked = isOverlayShown || isLeaving;
  const isPanelOpen = hasNowPlaying && isPanelWanted && !isPanelBlocked;
  const output = useSystemValue(sound.output);
  const write = useSystemWrite(sound.output);
  // The output with its volume and mute both known; otherwise none, and the keys do nothing.
  const value = output.kind === "value" ? output.value : undefined;
  const present = useMemo<Heard | undefined>(
    () => (value?.isPresent && value.volume !== undefined && value.isMuted !== undefined ? { name: value.name, volume: value.volume, isMuted: value.isMuted } : undefined),
    [value],
  );
  const pill = useRef({
    isShown: false,
    shownAt: 0,
    hide: undefined as ReturnType<typeof setTimeout> | undefined,
    left: undefined as ReturnType<typeof setTimeout> | undefined,
    panelHide: undefined as ReturnType<typeof setTimeout> | undefined,
  });
  const isPanelOpenRef = useRef(isPanelOpen);
  isPanelOpenRef.current = isPanelOpen;
  const known = useRef<Heard | undefined>(undefined);
  const aim = useRef<Aim | undefined>(undefined);
  // What a key acts on: the output read back and the write, as of the last render.
  const latest = useRef({ present, set: write.set });
  latest.current = { present, set: write.set };

  // The pill goes back; the panel may come out once its way back is over.
  const hideOverlay = () => {
    const p = pill.current;
    clearTimeout(p.hide);
    p.isShown = false;
    setOverlayShown(false);
    setLeaving(true);
    clearTimeout(p.left);
    p.left = setTimeout(() => setLeaving(false), OVERLAY_GROW.duration);
  };

  // A change: in the panel's lower row while the panel is out, in the pill otherwise.
  const show = (next: SystemChange) => {
    const p = pill.current;
    if (isPanelOpenRef.current) {
      setPanelChange(next);
      clearTimeout(p.panelHide);
      p.panelHide = setTimeout(() => setPanelChange(undefined), overlayStay(next));
      return;
    }
    const now = Date.now();
    setChange(next);
    clearTimeout(p.left);
    setLeaving(false);
    if (!p.isShown) {
      p.isShown = true;
      p.shownAt = now;
      setOverlayShown(true);
    }
    clearTimeout(p.hide);
    const until = Math.max(now + overlayStay(next), p.shownAt + OVERLAY_GROW.duration + OVERLAY_REST_MS);
    p.hide = setTimeout(hideOverlay, until - now);
  };

  // The pointer asks for the panel while the pill shows: the pill goes back at once.
  useEffect(() => {
    if (isPanelWanted && hasNowPlaying && pill.current.isShown) {
      hideOverlay();
    }
  }, [isPanelWanted]);

  // The panel gone back: a change in it ends with it.
  useEffect(() => {
    if (!isPanelOpen) {
      clearTimeout(pill.current.panelHide);
      setPanelChange(undefined);
    }
  }, [isPanelOpen]);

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
    return () => {
      caps.stop();
      const p = pill.current;
      [p.hide, p.left, p.panelHide].forEach(t => clearTimeout(t));
    };
  }, []);

  // The volume and the mute as read back: a change on the same output shows.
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
    if (before.volume !== present.volume || before.isMuted !== present.isMuted) {
      show({ kind: "volume", level: present.volume, isMuted: present.isMuted });
    }
  }, [present]);

  // A refused or unavailable write is not counted from.
  useEffect(() => {
    if (write.refusal !== undefined) {
      aim.current = undefined;
    }
  }, [write.refusal]);

  // The keys.
  useEffect(
    () =>
      watchSystemKeys((key: SystemKey) => {
        const { present: o, set } = latest.current;
        if (o === undefined || (key !== "volumeUp" && key !== "volumeDown" && key !== "mute")) {
          return;
        }
        const now = Date.now();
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

  return { change, isOverlayShown, isPanelBlocked, panelChange };
});
