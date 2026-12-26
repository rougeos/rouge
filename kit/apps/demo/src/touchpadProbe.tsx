// The touchpad probe (T510): what this app gets for a scroll, a glide, a pointer move, a button
// and a pinch, shown as it comes. With `KIT_PROBE_RECORD=FILE` the framework also writes the probe
// log (desktop/touchpad/docs/probe-log.md):
//   KIT_PROBE_RECORD=/path/to/probe.jsonl npm run touchpad-probe
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column";

//
// Constants.
//

const ROWS = Array.from({ length: 300 }, (_, i) => i + 1);

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-2
  p-4
  bg-canvas
`;

const Readout = tiwi.text`
  text-sm
  text-ink
`;

/** Takes the pointer's moves and the pinch, over the list and its margins. */
const Pad = tiwi(Column)`
  grow
  min-h-0
`;

const List = tiwi.scroll`
  grow
  min-h-0
  rounded-lg
  bg-surface
  p-2
`;

const ItemText = tiwi.text`
  h-8
  text-sm
  text-muted
`;

//
// Component.
//

export const TouchpadProbe: FC = () => {
  const [offset, setOffset] = useState(0);
  const [pointer, setPointer] = useState({ x: 0, y: 0 });
  const [zoom, setZoom] = useState(1);
  const [presses, setPresses] = useState(0);
  const scrolled = Math.round(offset);
  const x = Math.round(pointer.x);
  const y = Math.round(pointer.y);
  const scale = zoom.toFixed(2);
  return (
    <Page>
      <Readout>{t`Scroll the list, pinch, move the pointer or click here. This window shows what the app gets.`}</Readout>
      <Readout testID="probe-offset">{t`Scrolled to ${scrolled}`}</Readout>
      <Readout testID="probe-pointer">{t`Pointer at ${x}, ${y}`}</Readout>
      <Readout testID="probe-zoom">{t`Zoom ${scale}`}</Readout>
      <Readout testID="probe-presses">{t`Presses: ${presses}`}</Readout>
      <Pad
        testID="probe-pad"
        onPointerMove={setPointer}
        onPress={() => setPresses(n => n + 1)}
        onZoom={e => setZoom(z => (e.phase === "begin" ? e.scale : z * e.scale))}
      >
        <List testID="probe-list" onScroll={pos => setOffset(pos.y)}>
          {ROWS.map(row => <ItemText key={row}>{t`Row ${row}`}</ItemText>)}
        </List>
      </Pad>
    </Page>
  );
};

render(<TouchpadProbe />);
