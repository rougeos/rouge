// Control with a letter in a surface that is not a window (test/command_key.py, T1796): a field in a
// popover's popup, or in a piece of the shell, each with a chord of the app's own, Control+J.
import { useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Popover } from "../../src/index.ts";

//
// Props.
//

interface ChordFieldProps {
  readonly id: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  gap-2
  p-2
  bg-surface-1
`;

const Field = tiwi.input`
  w-60
  h-8
  bg-fill-2
`;

const Out = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const ChordField: FC<ChordFieldProps> = props => {
  const { id } = props;
  const [count, setCount] = useState(0);
  return (
    <>
      <Field testID={id} aria-label="Field" keys={["j"]} onKeyDown={e => { if (e.ctrl) setCount(n => n + 1); }} />
      <Out testID={`${id}-own`} aria-label={`${id}-own=${count}`}>{count}</Out>
    </>
  );
};

const Window: FC = () => {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Page>
      <Button testID="open" onPress={() => setIsOpen(true)}>Open</Button>
      {isOpen ? (
        <Popover anchor="open" label="Details" onClose={() => setIsOpen(false)} testID="pop">
          <ChordField id="popup" />
        </Popover>
      ) : undefined}
    </Page>
  );
};

const Piece: FC = () => (
  <ShellSurface name="chords-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={70} keyboard="onPress">
    <Page>
      <ChordField id="layer" />
    </Page>
  </ShellSurface>
);

render(process.env.CHORDS_MODE === "window" ? <Window /> : <Piece />);
