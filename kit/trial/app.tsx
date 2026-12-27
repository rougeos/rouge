import { useRef, useState, type FC } from "react";
import { render, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, ZoomView, type ZoomViewHandle } from "../../src/index.ts";

// A large picture as the canvas entry has it, and a mark to find it by.
const Page = tiwi(Column)`w-full h-full bg-surface-1`;
const Content = tiwi.view`w-full h-full bg-[#b8d4f0]`;
const Mark = tiwi.view`absolute left-[40%] top-[40%] w-[20%] h-[20%] bg-[#80c080]`;
const say = (o: object) => console.error(JSON.stringify({ event: "said", at: performance.timeOrigin + performance.now(), ...o }));
const KEYS: Record<string, Zoom> = { f: "fit", "2": 2, "5": 0.5, "1": 1, "3": 3 };

const App: FC = () => {
  const view = useRef<ZoomViewHandle>(null);
  const [zoom, setZoom] = useState<Zoom>("fit");
  return (
    <Page focusable autoFocus keys={Object.keys(KEYS)} onKeyDown={e => { view.current?.zoomTo(KEYS[e.key]!); say({ key: e.key }); }}>
      <ZoomView ref={view} contentSize={{ width: 1440, height: 960 }} zoom={zoom} minZoom={0.1} maxZoom={3} testID="zoom"
        onSettled={s => { say({ settled: s }); setZoom(s.zoom); }}>
        <Content><Mark /></Content>
      </ZoomView>
    </Page>
  );
};
render(<App />);
