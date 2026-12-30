// Windows: maximizing and going back, to try (T2752). One real-looking desktop with a window of
// Messages, and a switch between the ways to get from one size to the other. A trial for the
// compositor: nothing in the product moves because of it.
//
// How it plays. The page works out each moment from the time alone (maximize.ts) and draws it at
// once, so that what plays can be held and turned round. The other size's picture is drawn when
// the app "answers": `late` sets how long after the press that is.
//
// Knobs (for agents and checks): way, isMaximized (at rest, and where a play goes to), slow,
// late (ms), newPicture (fade or swap), isReduced, isTurnedBack (a second press half way), hold (null, or ms after the
// press; the press then goes to `isMaximized`).
import { useEffect, useRef, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { instantly } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, SegmentedControl, Switch } from "@rouge-kit/components";
import { FIXTURE, NOW } from "../messages/fixture.ts";
import { MaximizeDesk } from "./maximizeDesk.tsx";
import { DESK_W, draw, HALF, settled, WAYS, type Way } from "./maximize.ts";

//
// Types.
//

interface Play {
  readonly isMaximizing: boolean;
  /** When the person pressed, in the play's own seconds; the first at 0. */
  readonly presses: readonly number[];
  readonly slow: number;
  readonly began: number;
}

//
// Constants.
//

const LATE = [{ value: "0", label: "at once" }, { value: "30", label: "30 ms" }, { value: "100", label: "100 ms" }, { value: "500", label: "half a second" }];

const NEW_PICTURE = [{ value: "fade", label: "fades in" }, { value: "swap", label: "takes over at once" }];

const NOTES: Record<Way, string> = {
  stretch: "A  Stretch. The picture of the window is pulled to the frame. When the app has drawn the new size, its new picture is the one pulled. Text is a little narrower or wider on the way, sharp at both ends. 120 a second: one picture drawn scaled, the least work after C. Turned round half way: it goes back from where it is, at the speed it has.",
  zoom: "B  Zoom. Like A, but the picture keeps its shape: it grows the same both ways and the frame cuts off what is over. Text is never squashed; the edges of the window are cut on the way. 120 a second: as A. Turned round half way: as A.",
  reveal: "C  Reveal. Nothing is scaled. The frame grows over the picture, plain ground fills the room, and the new one comes in at its own size. Text never changes size. 120 a second: the least work. Turned round half way: as A.",
  redraw: "D  Redraw. The app lays itself out at every size on the way, as a Mac app can. Text is never scaled. 120 a second only if the app draws each size within 8 ms: set “The app answers after” to 30 or 100 ms to see it trail the frame. The desktop cannot force this. Turned round half way: the app trails the other way.",
  today: "Today. The window is at its new place at once, with whatever the app last drew, until the app draws the new size.",
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  text-sm
  text-primary
  whitespace-normal
`;

const Spacer = tiwi.view`
  grow
`;

//
// Component.
//

const Maximize: FC = () => {
  const k = useKnobs({
    way: knob<Way>("stretch", WAYS.map((w) => w.value)),
    isMaximized: knob<boolean>(false, [true, false]),
    late: knob<number>(30, [0, 30, 100, 500]),
    isReduced: knob<boolean>(false, [true, false]),
    isTurnedBack: knob<boolean>(false, [true, false]),
    newPicture: knob<string>("swap", ["fade", "swap"]),
    slow: knob<number>(1, [1, 5]),
    hold: null as number | null,
  });
  const [play, setPlay] = useState<Play | null>(null);
  const [t, setT] = useState(0);
  const last = useRef(true);
  const playing = useRef(play);
  playing.current = play;
  const late = k.late / 1000;

  // A press: from rest, a new play; on the way, the way turns.
  const press = (slow: number) => {
    const now = playing.current;
    const isThere = now ? now.presses.length % 2 === 1 : false;
    const target = now ? (isThere ? !now.isMaximizing : now.isMaximizing) : !k.isMaximized;
    if (now) setPlay({ ...now, presses: [...now.presses, (Date.now() - now.began) / 1000 / now.slow] });
    else begin(target, slow);
    setKnobs({ isMaximized: target, hold: null });
  };
  const begin = (isMaximizing: boolean, slow: number) => {
    last.current = isMaximizing;
    instantly(() => { setT(0); setPlay({ isMaximizing, presses: k.isTurnedBack ? [0, HALF] : [0], slow, began: Date.now() }); });
  };
  // The last way once more (at first, maximizing); a turned one begins from where it rested.
  const again = (slow: number) => {
    setKnobs({ isMaximized: last.current, hold: null });
    begin(last.current, slow);
  };

  useEffect(() => {
    if (!play) return;
    const step = setInterval(() => {
      const now = (Date.now() - play.began) / 1000 / play.slow;
      if (now >= settled(play.presses, late)) {
        clearInterval(step);
        const isThere = play.presses.length % 2 === 1;
        instantly(() => { setPlay(null); setKnobs({ isMaximized: isThere ? play.isMaximizing : !play.isMaximizing }); });
        return;
      }
      instantly(() => setT(now));
    }, 8);
    return () => clearInterval(step);
  }, [play, late]);

  const held = k.hold !== null;
  const rest = !play && !held;
  const frames = draw({
    way: k.way,
    isMaximizing: rest ? k.isMaximized : play ? play.isMaximizing : k.isMaximized,
    t: rest ? 10 : play ? t : (k.hold ?? 0) / 1000,
    presses: rest ? [0] : play ? play.presses : k.isTurnedBack ? [0, HALF] : [0],
    late: rest ? 0 : late,
    isReduced: k.isReduced,
    isSwapped: k.newPicture === "swap",
  });

  return (
    <Page style={{ w: DESK_W }}>
      <Line>
        <SegmentedControl options={[...WAYS]} value={k.way} onChange={(v) => setKnobs({ way: v, hold: null })} label="The way" testID="mx-way" />
        <Spacer />
        <Button onPress={() => press(1)} testID="mx-press">{k.isMaximized ? "Go back" : "Maximize"}</Button>
        <Button onPress={() => again(1)} testID="mx-again">Play again</Button>
        <Button onPress={() => again(5)} testID="mx-slow">Play slowly</Button>
      </Line>
      <Line>
        <Label>The app answers after</Label>
        <SegmentedControl options={LATE} value={String(k.late)} onChange={(v) => setKnobs({ late: Number(v) })} label="The app answers after" size="small" testID="mx-late" />
        <Label>The new picture</Label>
        <SegmentedControl options={NEW_PICTURE} value={k.newPicture} onChange={(v) => setKnobs({ newPicture: v })} label="The new picture" size="small" isDisabled={k.way === "redraw" || k.way === "today" || k.isReduced} testID="mx-new" />
        <Spacer />
        <Switch isChecked={k.isTurnedBack} onChange={(v) => setKnobs({ isTurnedBack: v })} size="small" testID="mx-turn">Turn back half way</Switch>
        <Switch isChecked={k.isReduced} onChange={(v) => setKnobs({ isReduced: v })} size="small" testID="mx-reduce">Reduce motion</Switch>
      </Line>
      <MaximizeDesk frames={frames} onZoom={() => press(1)} testID="mx-desk" />
      <Note testID="mx-note" style={{ w: DESK_W }}>{k.isReduced ? "Reduce motion, whichever way is chosen: nothing moves or grows. The window stays until the app has drawn the new size, then one fades into the other in 150 ms." : NOTES[k.way]}</Note>
    </Page>
  );
};

//
// Entries.
//

export const WindowMaximize = entry("Windows: maximize (try)", () => <Maximize />, { group: "Prototypes/Windows", size: [DESK_W + 48, 860], padding: 24, db: FIXTURE, now: NOW });
