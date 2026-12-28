// Trial only (T1118), never to land: a zoom view over a drawn picture, and its commands as buttons.
import { useRef, useState, type FC } from "react";
import { Image, render, type Zoom } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, ZoomView, type ZoomViewHandle } from "../../src/index.ts";

const W = 864, H = 540;
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}"><rect width="${W}" height="${H}" fill="#204060"/><circle cx="200" cy="200" r="60" fill="#80c080"/></svg>`;
const source = { bytes: new TextEncoder().encode(svg) };
const Page = tiwi(Column)`w-full h-full bg-surface-1`;
const Frame = tiwi.view`h-[450px]`;
const Bar = tiwi(Row)`h-[50px] gap-2 p-2`;
const Content = tiwi.view`w-full h-full`;
const Picture = tiwi(Image)`w-full h-full`;
// 12 by 12 around the content's point (648, 270).
const Mark = tiwi.view`absolute left-[642px] top-[264px] w-[12px] h-[12px] bg-[#ff00ff]`;
const say = (o: object) => console.error(JSON.stringify({ event: "said", at: performance.timeOrigin + performance.now(), ...o }));

const App: FC = () => {
  const view = useRef<ZoomViewHandle>(null);
  const [zoom, setZoom] = useState<Zoom>("fit");
  const key = (k: string) => {
    const v = view.current;
    if (!v) return;
    const from = v.target();
    if (k === "f") v.zoomTo("fit");
    if (k === "1") v.zoomTo(1);
    if (k === "m") v.zoomTo(1.5, { at: { x: 486, y: 225 } });
    if (k === "=") v.zoomTo(from.scale * 1.25);
    if (k === "-") v.zoomTo(from.scale / 1.25);
    if (k === "2") v.zoomTo(2);
    if (k === "5") v.zoomTo(0.5);
    if (k === "p") setZoom(2);
    say({ key: k, from, target: v.target() });
  };
  return (
    <Page focusable autoFocus keys={["f", "1", "m", "=", "-", "p"]} onKeyDown={e => key(e.key)}>
      <Frame><ZoomView ref={view} contentSize={{ width: W, height: H }} zoom={zoom} minZoom={0.1} maxZoom={3} testID="zoom"
        onSettled={s => { say({ settled: s }); setZoom(s.zoom); }}>
        <Content>
          <Picture source={source} isDecorative />
          <Mark testID="mark" />
        </Content>
      </ZoomView></Frame>
      <Bar>
        {["f", "1", "2", "5", "m", "=", "-"].map(k => <Button key={k} testID={`key-${k}`} onPress={() => key(k)}>{t.string`${k}`}</Button>)}
      </Bar>
    </Page>
  );
};
render(<App />);
