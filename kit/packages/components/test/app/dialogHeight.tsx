// Dialogs in a window too low for them (test/dialog_height.py, T860): real ones, over the window. A
// button opens each. Two fit; five ask which app opens a file, with six choices, nine, nine in long
// German words, and nine with the last one chosen, or the third; one has a field that asks for the
// focus below a long description, one a checkbox there that does not ask, one a checkbox below a long
// text of the app's own, and one is only a long text; two hold a red block, one that fits and one that
// does not, for the pictures. A list that scrolls is behind them all, at the bottom left.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Checkbox, Dialog, RadioGroup, Row, Text, TextInput } from "../../src/index.ts";

//
// Constants.
//

const APPS = ["Text Editor", "Files", "Web", "Terminal", "Notes", "Pictures", "Music", "Mail", "Calendar"];
const GERMAN = [
  "Textverarbeitungsprogramm mit Rechtschreibprüfung und Silbentrennung",
  "Tabellenkalkulationsanwendung für Haushaltsplanung und Steuererklärungen",
  "Donaudampfschifffahrtsgesellschaftskapitänsmützenverwaltungsprogramm",
  "Bildbearbeitung", "Dateiverwaltung", "Webbrowser", "Terminal", "Notizen", "Kalender",
];
const KINDS = ["bare", "short", "six", "nine", "german", "chosen", "chosenNear", "field", "agree", "ownText", "text", "block", "blockFits"] as const;
const LONG_DESCRIPTION = Array.from({ length: 40 }, () => "This sentence is one of many, and all of them have to be read.").join(" ");

type Kind = (typeof KINDS)[number];

//
// Props.
//

interface OneProps {
  readonly kind: Kind;
  readonly onClose: () => void;
}

interface OpenWithProps {
  readonly names: readonly string[];
  readonly remember: string;
  readonly initialApp?: number;
  readonly onClose: () => void;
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

// At a corner of the window, clear of the panel.
const Behind = tiwi.scroll`
  absolute
  start-2
  bottom-2
  w-24
  h-32
  bg-fill-1
`;

const BehindContent = tiwi.view`
  shrink-0
  w-full
  h-[900px]
  bg-fill-2
`;

const OwnText = tiwi(Text)`
  whitespace-normal
`;

const Block = tiwi.view`
  w-full
  bg-[#e02020]

  ${{
    height: {
      fits: "h-10",
      tall: "h-[600px]",
    },
  }}
`;

//
// Component.
//

const OpenWith: FC<OpenWithProps> = props => {
  const { names, remember, initialApp = 0, onClose } = props;
  return (
    <Dialog title="Open With" description="Choose an app for “Quarterly Report.txt”." confirmLabel="Open Once" onConfirm={onClose} onCancel={onClose} testID="dialog">
      <Text $tone="secondary" testID="first">Plain text document</Text>
      <RadioGroup label="App" options={names.map((label, i) => ({ value: String(i), label }))} defaultValue={String(initialApp)} testID="app" />
      <Checkbox testID="last">{remember}</Checkbox>
    </Dialog>
  );
};

const One: FC<OneProps> = props => {
  const { kind, onClose } = props;
  if (kind === "six" || kind === "nine") {
    return <OpenWith names={APPS.slice(0, kind === "six" ? 6 : 9)} remember="Always use this app" onClose={onClose} />;
  }
  if (kind === "german") {
    return <OpenWith names={GERMAN} remember="Diese Anwendung künftig für alle Textdokumente dieser Art verwenden" onClose={onClose} />;
  }
  if (kind === "chosen" || kind === "chosenNear") {
    return <OpenWith names={APPS} remember="Always use this app" initialApp={kind === "chosen" ? 8 : 2} onClose={onClose} />;
  }
  if (kind === "bare") return <Dialog title="Empty the Trash?" onConfirm={onClose} onCancel={onClose} testID="dialog" />;
  if (kind === "agree") {
    return (
      <Dialog title="Terms" description={LONG_DESCRIPTION} onConfirm={onClose} onCancel={onClose} testID="dialog">
        <Checkbox testID="first">I have read this</Checkbox>
      </Dialog>
    );
  }
  if (kind === "ownText") {
    return (
      <Dialog title="Terms" onConfirm={onClose} onCancel={onClose} testID="dialog">
        <OwnText>{LONG_DESCRIPTION}</OwnText>
        <Checkbox testID="first">I have read this</Checkbox>
      </Dialog>
    );
  }
  if (kind === "text") return <Dialog title="Terms" description={LONG_DESCRIPTION} onConfirm={onClose} onCancel={onClose} testID="dialog" />;
  if (kind === "short" || kind === "field") {
    return (
      <Dialog title="Rename" description={kind === "short" ? "Names may use any character but a slash." : LONG_DESCRIPTION} onConfirm={onClose} onCancel={onClose} testID="dialog">
        <TextInput label="Name" defaultValue="Report" shouldAutoFocus={kind === "field"} testID="first" />
        <Checkbox testID="last">Keep the extension</Checkbox>
      </Dialog>
    );
  }
  return (
    <Dialog title="Block" onConfirm={onClose} onCancel={onClose} testID="dialog">
      <Block $height={kind === "block" ? "tall" : "fits"} testID="first" />
    </Dialog>
  );
};

const App: FC = () => {
  const [open, setOpen] = useState<Kind | undefined>(undefined);
  return (
    <Page>
      {KINDS.map((kind) => <Button key={kind} onPress={() => setOpen(kind)} testID={`open-${kind}`}>{kind}</Button>)}
      <Behind testID="behind"><BehindContent testID="behind-content" /></Behind>
      {open ? <One kind={open} onClose={() => setOpen(undefined)} /> : undefined}
    </Page>
  );
};

render(<App />);
