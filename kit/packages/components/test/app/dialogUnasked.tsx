// A dialog that comes by itself and one with no default button (test/dialog_unasked.py, T2538). Each
// button opens one; the presses that reach a handler are written at the top, and each closes the dialog.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, Row, Text } from "../../src/index.ts";

//
// Types.
//

interface Kind {
  readonly isUnasked?: boolean;
  readonly hasNoDefaultButton?: boolean;
  readonly loss?: "chosen" | "warned";
}

//
// Constants.
//

const KINDS: Readonly<Record<string, Kind>> = {
  plain: {},
  noDefault: { hasNoDefaultButton: true },
  noDefaultChosen: { hasNoDefaultButton: true, loss: "chosen" },
  warned: { loss: "warned" },
  unasked: { isUnasked: true },
  unaskedNoDefault: { isUnasked: true, hasNoDefaultButton: true },
};

//
// Style.
//

const Page = tiwi(Row)`
  flex-wrap
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => {
  const [open, setOpen] = useState<string | undefined>(undefined);
  const [presses, setPresses] = useState("");
  const pressed = (name: string) => {
    setPresses((before) => `${before}${name};`);
    setOpen(undefined);
  };
  return (
    <Page>
      <Text testID="presses" aria-label={`presses:${presses}`}>{presses}</Text>
      {Object.keys(KINDS).map((name) => (
        <Button key={name} testID={`open-${name}`} onPress={() => setOpen(name)}>{name}</Button>
      ))}
      <Button testID="clear" onPress={() => setPresses("")}>Clear</Button>
      {open !== undefined ? (
        <Dialog title="Pair This Device?" description="A device wants to connect." confirmLabel="Pair" isUnasked={KINDS[open]!.isUnasked}
          hasNoDefaultButton={KINDS[open]!.hasNoDefaultButton} loss={KINDS[open]!.loss} testID="dialog"
          onConfirm={() => pressed("confirm")} onCancel={() => pressed("cancel")} />
      ) : null}
    </Page>
  );
};

render(<App />);
