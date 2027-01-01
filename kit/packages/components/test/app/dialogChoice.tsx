// A dialog's second choice (test/dialog_choice.py, T1664): real dialogs over a window of 680 by
// 480. Each kind has a button that opens it and one that opens the same without the second choice,
// whose focus at the opening is what the first is held to. The presses that reach a handler are
// written at the top; every press closes the dialog.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { t, type Text as Message } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, RadioGroup, Row, Text, TextInput } from "../../src/index.ts";

//
// Types.
//

type Body = "choices" | "field" | "text" | "none";

interface Kind {
  readonly alternate: Message;
  readonly confirm: Message;
  readonly cancel?: Message;
  readonly body: Body;
  readonly loss?: "chosen" | "warned";
  readonly isAlternateDisabled?: boolean;
  readonly isConfirmDisabled?: boolean;
  readonly hasNoCancel?: boolean;
}

//
// Constants.
//

const SHORT = { alternate: t`Always Open`, confirm: t`Open Once` };

const KINDS: Readonly<Record<string, Kind>> = {
  fits: { ...SHORT, body: "none" },
  choices: { ...SHORT, body: "choices" },
  field: { ...SHORT, body: "field" },
  text: { ...SHORT, body: "text" },
  wraps: { alternate: "Immer mit dieser App öffnen", confirm: "Einmal öffnen", cancel: "Abbrechen", body: "none" },
  cut: { alternate: "Alle Textdokumente dieser Art künftig immer mit dieser Anwendung öffnen", confirm: "Einmal öffnen", body: "none" },
  stacks: { alternate: "Immer mit dieser App öffnen", confirm: "Mit dieser Anwendung einmal öffnen", cancel: "Öffnen doch lieber abbrechen", body: "none" },
  chosen: { ...SHORT, body: "none", loss: "chosen" },
  warned: { ...SHORT, body: "none", loss: "warned" },
  noAlternate: { ...SHORT, body: "none", isAlternateDisabled: true },
  noConfirm: { ...SHORT, body: "none", isConfirmDisabled: true },
  oneButton: { ...SHORT, body: "none", hasNoCancel: true },
  oneButtonDisabled: { ...SHORT, body: "none", hasNoCancel: true, isConfirmDisabled: true },
  oneButtonChosen: { ...SHORT, body: "none", hasNoCancel: true, loss: "chosen" },
  oneButtonWarned: { ...SHORT, body: "none", hasNoCancel: true, loss: "warned" },
};

//
// Props.
//

interface OneProps {
  readonly kind: Kind;
  readonly hasAlternate: boolean;
  readonly onPress: (name: string) => void;
}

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

const One: FC<OneProps> = props => {
  const { kind, hasAlternate, onPress } = props;
  const { alternate, confirm, cancel, body, loss, isAlternateDisabled, isConfirmDisabled } = kind;
  return (
    <Dialog
      title="Open With"
      description="Choose an app for “Quarterly Report.txt”."
      confirmLabel={confirm}
      cancelLabel={cancel}
      loss={loss}
      isConfirmDisabled={isConfirmDisabled}
      alternate={hasAlternate ? { label: alternate, isDisabled: isAlternateDisabled, onPress: () => onPress("alternate") } : undefined}
      onConfirm={() => onPress("confirm")}
      onCancel={kind.hasNoCancel ? undefined : () => onPress("cancel")}
      testID="dialog"
    >
      {body === "choices" ? <RadioGroup label="App" options={[{ value: "a", label: "Text Editor" }, { value: "b", label: "Files" }]} defaultValue="a" testID="app" /> : undefined}
      {body === "field" ? <TextInput label="Name" defaultValue="Report" testID="name" /> : undefined}
      {body === "text" ? <Text $tone="secondary">Plain text document</Text> : undefined}
    </Dialog>
  );
};

const App: FC = () => {
  const [open, setOpen] = useState<{ readonly name: string; readonly hasAlternate: boolean } | undefined>(undefined);
  const [presses, setPresses] = useState<readonly string[]>([]);
  const press = (name: string) => {
    setPresses(all => [...all, name]);
    setOpen(undefined);
  };
  return (
    <Page>
      <Text testID="presses">{`presses:${presses.join(",")}`}</Text>
      <Button onPress={() => setPresses([])} testID="clear">Clear</Button>
      {Object.keys(KINDS).map(name => <Button key={name} onPress={() => setOpen({ name, hasAlternate: true })} testID={`open-${name}`}>{name}</Button>)}
      {Object.keys(KINDS).map(name => <Button key={name} onPress={() => setOpen({ name, hasAlternate: false })} testID={`plain-${name}`}>{name}</Button>)}
      {open ? <One kind={KINDS[open.name]!} hasAlternate={open.hasAlternate} onPress={press} /> : undefined}
    </Page>
  );
};

render(<App />);
