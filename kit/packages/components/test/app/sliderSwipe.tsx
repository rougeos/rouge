// Sliders in a scrolling page, for two fingers swiped over them (test/slider_swipe.py; T2900). The
// first may be swiped, the second may not, the third is off; the last, which may, is further down,
// for a coasting page to carry under the pointer. Each says its value and what it was told.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Slider } from "../../src/index.ts";

//
// Constants.
//

const ROWS = Array.from({ length: 40 }, (_, i) => i);

//
// Props.
//

interface ProbeProps {
  readonly id: string;
  readonly isSwipeable: boolean;
  readonly isDisabled: boolean;
}

//
// Style.
//

const Page = tiwi.scroll`
  w-full
  h-full
  bg-surface-1
`;

const Content = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  shrink-0
`;

const Place = tiwi.view`
  flex
  flex-col
  w-[320px]
  shrink-0
`;

const Readout = tiwi.text`
  text-xs
`;

const Filler = tiwi.view`
  w-full
  h-[40px]
  shrink-0
`;

//
// Component.
//

const Probe: FC<ProbeProps> = props => {
  const { id, isSwipeable, isDisabled } = props;
  const [value, setValue] = useState(0.2);
  const [changes, setChanges] = useState(0);
  const [end, setEnd] = useState("none");
  const readout = `${value.toFixed(3)} ${changes} ${end}`;
  return (
    <Place>
      <Slider label={id} value={value} isSwipeable={isSwipeable} isDisabled={isDisabled} testID={id}
        onChange={(v) => { setValue(v); setChanges((n) => n + 1); }} onChangeEnd={(v) => setEnd(v.toFixed(3))} />
      <Readout testID={`${id}-says`} role="status" aria-label={readout}>{readout}</Readout>
    </Place>
  );
};

const App: FC = () => (
  <Page testID="page">
    <Content testID="content">
      <Filler />
      <Probe id="swiped" isSwipeable isDisabled={false} />
      <Probe id="plain" isSwipeable={false} isDisabled={false} />
      <Probe id="off" isSwipeable isDisabled />
      {ROWS.slice(0, 3).map(i => <Filler key={i} />)}
      <Probe id="far" isSwipeable isDisabled={false} />
      {ROWS.slice(3).map(i => <Filler key={i} />)}
    </Content>
  </Page>
);

render(<App />);
