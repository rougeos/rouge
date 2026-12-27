// The size of an element as a component reads it (test/view_size.py, T865). Two boxes share the
// window's width, one read at every change and one settled; a third, of a size of its own, moves,
// is hidden and is made wider by the buttons' actions. Each reader writes a line to VIEW_SIZE_OUT
// at every render, and so does a reader of the display's scale, by which the check knows that the
// app has it.
import { appendFileSync } from "node:fs";
import { Activity, type FC, useRef, useState } from "react";
import { type HostNode, render, useDisplayScale, useViewSize, type ViewSize, type ViewSizeOptions } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.VIEW_SIZE_OUT ?? "";
const SETTLED: ViewSizeOptions = { when: "settled" };

const note = (who: string, size: ViewSize | undefined) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ who, at: Date.now(), size: size ? [size.width, size.height] : null }) + "\n");
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Buttons = tiwi.view`
  flex
  flex-row
  h-[24px]
`;

const Button = tiwi.view`
  w-[40px]
  h-[24px]
`;

const Boxes = tiwi.view`
  flex
  flex-row
  flex-1
`;

const Box = tiwi.view`
  flex-1
  h-full
`;

const Low = tiwi.view`
  h-[30px]
`;

const Holder = tiwi.view`
  w-[100px]
  h-[40px]
  ${{
    wide: "w-[150px]",
    gone: "hidden",
  }}
`;

const Full = tiwi.view`
  w-full
  h-full
`;

//
// Component.
//

const Now: FC = () => {
  const box = useRef<HostNode>(null);
  note("now", useViewSize(box));
  return <Box testID="now" ref={box} />;
};

const Settled: FC = () => {
  const box = useRef<HostNode>(null);
  note("settled", useViewSize(box, SETTLED));
  return <Box testID="settled" ref={box} />;
};

const Beside: FC = () => {
  const box = useRef<HostNode>(null);
  note("beside", useViewSize(box));
  return <Full testID="beside" ref={box} />;
};

const Scale: FC = () => {
  const scale = useDisplayScale();
  if (OUT) appendFileSync(OUT, JSON.stringify({ who: "scale", at: Date.now(), size: scale }) + "\n");
  return null;
};

// The same elements at every render, so that a reader renders for its own size alone.
const BOXES = (
  <>
    <Now />
    <Settled />
    <Scale />
  </>
);
const BESIDE = <Beside />;

const App: FC = () => {
  const [hasBeside, setHasBeside] = useState(false);
  const [isLow, setIsLow] = useState(false);
  const [isWide, setIsWide] = useState(false);
  const [isGone, setIsGone] = useState(false);
  const [isAway, setIsAway] = useState(false);
  return (
    <Page>
      <Buttons>
        <Button testID="add" onPress={() => setHasBeside(true)} />
        <Button testID="move" onPress={() => setIsLow(on => !on)} />
        <Button testID="widen" onPress={() => setIsWide(on => !on)} />
        <Button testID="hide" onPress={() => setIsGone(on => !on)} />
        <Button testID="away" onPress={() => setIsAway(on => !on)} />
      </Buttons>
      {isLow && <Low />}
      {hasBeside && (
        <Holder testID="holder" $wide={isWide} $gone={isGone}>
          <Activity mode={isAway ? "hidden" : "visible"}>{BESIDE}</Activity>
        </Holder>
      )}
      <Boxes>{BOXES}</Boxes>
    </Page>
  );
};

render(<App />);
