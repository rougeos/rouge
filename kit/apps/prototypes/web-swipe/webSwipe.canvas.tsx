// A real web page with the swipe back and forward, to try with two fingers (T2691). It needs the
// native module with web views and the engine's program: the focused canvas (dev/focus-mac) sees
// that this entry imports @rouge-kit/web and uses them. The pages are the trial's own files
// (pages/), made up; any other address can be typed.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { BrowserWindow, type ArrowShape } from "./browserWindow.tsx";

//
// Constants.
//

const SHAPES: { value: ArrowShape; label: string }[] = [
  { value: "round", label: "Round button" },
  { value: "tab", label: "Edge tab" },
];

const HOW = "Swipe two fingers sideways over the page or beside it: to the right goes back, to the left goes forward, and it counts when you lift. Over something in the page that scrolls sideways, the stroke scrolls that first. A swipe begins after 4 points of movement, and the page gets every movement as it comes until then. The page that slides over is not offered: the app cannot get a picture of the page you came from, and a made-up one would mislead.";

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-3
`;

const Note = tiwi.text`
  w-[860px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Try: FC = () => {
  const k = useKnobs({ shape: knob<ArrowShape>("round", SHAPES.map(s => s.value)) });
  return (
    <Layout>
      <SegmentedControl label="Shape" options={SHAPES} value={k.shape} onChange={shape => setKnobs({ shape })} testID="swipe-shape" />
      <BrowserWindow arrowShape={k.shape} width={900} height={560} />
      <Note>{HOW}</Note>
    </Layout>
  );
};

export const WebSwipe = entry("A web page: swipe back and forward", () => <Try />, { group: "Prototypes/Back and forward", size: [940, 680], padding: 16, keywords: ["swipe", "gesture", "touchpad", "browser"] });
