// What a pinch gives an app (test/pinch.py, T1025): two pads side by side, each writing the zoom
// events it gets to the log as they come.
import type { FC } from "react";
import { render, type ZoomEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Row)`
  w-full
  h-full
  gap-10
  p-10
  bg-surface-1
`;

const Pad = tiwi.view`
  grow
  h-full
  bg-fill-2
`;

//
// Component.
//

const say = (pad: string, e: ZoomEvent) => console.error(JSON.stringify({ event: "zoom", pad, ...e }));

const App: FC = () => (
  <Page>
    <Pad testID="left" onZoom={e => say("left", e)} />
    <Pad testID="right" onZoom={e => say("right", e)} />
  </Page>
);

render(<App />);
