// Windows: docking to a half (T2905), a design round: nothing of it is built in the compositor.
// Drag a window by its title bar until the pointer is at the screen's left or right edge.
//
// Knobs (the switches set the same ones): look (auto, light, dark), speed (normal, slow), app (quick,
// slow), gap (flush, gap), wait (none, short), and show, a state held for a picture.
import { useRef, type FC } from "react";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { QUICK_MS, SLOW_APP_MS, SLOW_APPEAR, SLOW_RESIZE, SLOW_STATE, MIN_SCREEN, type Gap } from "./halves-geometry.ts";
import { HalvesDesktop } from "./halvesDesktop.tsx";
import { heldState, type HeldId } from "./halves-states.ts";

//
// Types.
//

type Look = "auto" | "light" | "dark";
type Speed = "normal" | "slow";
type App = "quick" | "slow";
type Wait = "none" | "short";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-3
`;

// Takes the rest of the room; the screen is laid over it, at its size, and does not stretch it.
const Room = tiwi.view`
  relative
  grow
  min-h-0
  w-full
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlName = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Halves: FC<{ readonly show: HeldId | "live" }> = props => {
  const { show } = props;
  const { look, speed, app, gap, wait, run } = useKnobs({
    look: knob<Look>("auto", ["auto", "light", "dark"]),
    speed: knob<Speed>("normal", ["normal", "slow"]),
    app: knob<App>("quick", ["quick", "slow"]),
    gap: knob<Gap>("flush", ["flush", "gap"]),
    wait: knob<Wait>("none", ["none", "short"]),
    run: 0,
  });
  const isSlow = speed === "slow";
  const room = useRef<HostNode | null>(null);
  const size = useViewSize(room);
  const screen = size && { w: Math.max(MIN_SCREEN.w, Math.floor(size.width)), h: Math.max(MIN_SCREEN.h, Math.floor(size.height)) };
  const held = show === "live" || !screen ? undefined : heldState(show, screen);

  return (
    <Page>
      <Controls>
        <Control>
          <ControlName><Tr>Appearance</Tr></ControlName>
          <SegmentedControl label={t`Appearance`} size="small" testID="halves-look" value={look} onChange={(v: Look) => setKnobs({ look: v })}
            options={[{ value: "auto", label: t`Auto` }, { value: "light", label: t`Light` }, { value: "dark", label: t`Dark` }]} />
        </Control>
        <Control>
          <ControlName><Tr>Motion</Tr></ControlName>
          <SegmentedControl label={t`Motion`} size="small" testID="halves-speed" value={speed} onChange={(v: Speed) => setKnobs({ speed: v })}
            options={[{ value: "normal", label: t`Normal` }, { value: "slow", label: t`Slow` }]} />
        </Control>
        <Control>
          <ControlName><Tr>App draws</Tr></ControlName>
          <SegmentedControl label={t`App draws`} size="small" testID="halves-app" value={app} onChange={(v: App) => setKnobs({ app: v })}
            options={[{ value: "quick", label: t`At Once` }, { value: "slow", label: t`Late` }]} />
        </Control>
        <Control>
          <ControlName><Tr>Halves</Tr></ControlName>
          <SegmentedControl label={t`Halves`} size="small" testID="halves-gap" value={gap} onChange={(v: Gap) => setKnobs({ gap: v })}
            options={[{ value: "flush", label: t`Flush` }, { value: "gap", label: t`8 pt Gap` }]} />
        </Control>
        <Control>
          <ControlName><Tr>Target shows</Tr></ControlName>
          <SegmentedControl label={t`Target shows`} size="small" testID="halves-wait" value={wait} onChange={(v: Wait) => setKnobs({ wait: v })}
            options={[{ value: "none", label: t`At Once` }, { value: "short", label: t`After 0.25 s` }]} />
        </Control>
        <SegmentedControl label={t`Windows`} size="small" testID="halves-reset" value={"keep"} onChange={() => setKnobs({ run: run + 1 })}
          options={[{ value: "reset", label: t`Reset` }]} />
      </Controls>
      <Room role="none" ref={room}>
        {screen ? (
          <HalvesDesktop
              screen={screen}
            key={`${run}-${show}`}
            gap={gap}
            delay={app === "slow" ? SLOW_APP_MS : QUICK_MS}
            hasWait={wait === "short"}
            wallpaper={look === "dark" ? "night" : "warm"}
            appearance={look === "auto" ? undefined : look}
            spring={isSlow ? SLOW_RESIZE : undefined}
            fade={isSlow ? SLOW_STATE : undefined}
            appear={isSlow ? SLOW_APPEAR : undefined}
            windows={held?.windows}
            shownTarget={held?.target}
          />
        ) : null}
      </Room>
    </Page>
  );
};

//
// Entries.
//

const SCREEN = { group: "Prototypes/Windows", padding: 12, center: false, db: `${FILES}\n${MESSAGES}`, now: NOW };

// The one to drag: as large as the stage it is shown in.
export const HalvesEntry = entry("Windows: docking to a half", () => <Halves show="live" />, SCREEN);

// The held states, for pictures, at the stage that a preview's window of 1440 by 900 gives.
const PICTURE = { ...SCREEN, size: [1100, 850] as [number, number] };

export const HalvesLeftEntry = entry("Windows: docking, held: target left", () => <Halves show="left" />, PICTURE);

export const HalvesRightEntry = entry("Windows: docking, held: target right", () => <Halves show="right" />, PICTURE);

export const HalvesMovingEntry = entry("Windows: docking, held: on the way to a half", () => <Halves show="moving" />, PICTURE);

export const HalvesFilledEntry = entry("Windows: docking, held: both halves", () => <Halves show="filled" />, PICTURE);
