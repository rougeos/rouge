// A pane with nothing in it (T951): the icon and the texts at rising strengths, the quiet style in
// Notes, Messages and Files, narrow panes with long German words, and what a pane shows while it is
// loading.
import { useEffect, useState, type FC, type ReactNode } from "react";
import { Button, Column, Row, Table, WindowContent, WindowFrame, type TableColumn } from "@rouge-kit/components";
import { entry } from "@rouge-kit/canvas";
import { folderLock, folderOpen, history, messagesSquare, notebookPen, searchX, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { EmptyState, type EmptyStateStrength } from "./emptyState.tsx";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

interface Example {
  readonly id: string;
  readonly window: string;
  readonly icon: IconData;
  readonly title: string;
  readonly description: string | undefined;
  /** The narrowest line that keeps the sentence's number of lines, from the font's letter widths. */
  readonly balancedWidth: number | undefined;
  /** The buttons' labels; the last of two is the primary one. */
  readonly actions: readonly string[];
  /** Under a table's headings, as in Files. */
  readonly isInTable?: boolean;
}

interface Item {
  readonly name: string;
  readonly kind: string;
}

//
// Constants.
//

const GROUP = "Components/Empty state";

const NOTES: Example = { id: "notes", window: "Notes", icon: notebookPen, title: "No Notes Yet", description: "The notes you write are kept on this device.", balancedWidth: undefined, actions: ["New Note"] };

const MESSAGES: Example = { id: "messages", window: "Messages", icon: messagesSquare, title: "No Conversation Selected", description: "Choose a conversation from the list, or start a new one.", balancedWidth: 176, actions: ["New Conversation"] };

const DENIED: Example = { id: "denied", window: "Documents", icon: folderLock, title: "Can’t Open This Folder", description: "You don’t have permission to open this folder.", balancedWidth: undefined, actions: ["Go Up", "Retry"], isInTable: true };

const EMPTY: Example = { id: "empty", window: "Receipts", icon: folderOpen, title: "This Folder Is Empty", description: undefined, balancedWidth: undefined, actions: ["Go Up"], isInTable: true };

const SEARCH: Example = { id: "search", window: "Documents", icon: searchX, title: "No Matching Items", description: undefined, balancedWidth: undefined, actions: ["Clear Search"], isInTable: true };

// Two steps to a row, read from left to right.
const SCALE: readonly (readonly { readonly strength: EmptyStateStrength; readonly caption: string }[])[] = [
  [
    { strength: "1", caption: "Icon 42%, text 58% (iteration 4)" },
    { strength: "2", caption: "Icon 54%, text 66%" },
  ],
  [
    { strength: "3", caption: "Icon 65%, text 75%" },
    { strength: "4", caption: "Icon 77%, text 83%" },
  ],
  [
    { strength: "5", caption: "Icon 88%, text 92%" },
    { strength: "6", caption: "Icon 100%, text 100%" },
  ],
];

// The first title holds a soft hyphen, where a translator would allow its long word to be cut.
const GERMAN: readonly Example[] = [
  { id: "files", window: "Dateien", icon: history, title: "Keine Wiederherstellungs\u00ADpunkte", description: "Frühere Fassungen dieser Datei erscheinen hier, sobald die erste Datensicherung abgeschlossen ist.", balancedWidth: 147, actions: [] },
  { id: "notes", window: "Notizen", icon: notebookPen, title: "Noch keine Notizen", description: "Ihre Notizen werden auf diesem Gerät gespeichert und erscheinen hier, sobald Sie die erste geschrieben haben.", balancedWidth: 160, actions: ["Neue Notiz"] },
  { id: "messages", window: "Nachrichten", icon: messagesSquare, title: "Keine Unterhaltung ausgewählt", description: "Wählen Sie eine Unterhaltung aus der Liste aus, oder beginnen Sie eine neue mit jemandem aus Ihren Kontakten.", balancedWidth: 164, actions: ["Neue Unterhaltung"] },
];

// The loading entry's pane is narrower than the wide ones, so its sentence takes two lines there.
const NOTES_LINE = 145;

const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: (item) => item.name, flex: 1, isSortable: true },
  { id: "kind", title: "Kind", value: (item) => item.kind, width: 110 },
];

const NO_ITEMS: readonly Item[] = [];

const WIDE = { w: 440, h: 300 };
const NARROW = { w: 220, h: 340 };
// The scale's panes are smaller than the others, so that all six steps are in one view.
const STEP = { w: 360, h: 270 };

//
// Props.
//

interface PaneProps {
  readonly strength?: EmptyStateStrength;
  readonly example: Example;
  readonly size: { readonly w: number; readonly h: number };
  readonly testID: string;
}

interface AnswerProps {
  /** How long the pane waits before it knows that it is empty. */
  readonly after: number;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
`;

const Pair = tiwi(Row)`
  items-start
  gap-6
`;

// Two steps side by side stand further apart than the two panes of one step.
const Steps = tiwi(Row)`
  items-start
  gap-10
`;

// The panes stand clear of each other's shadows.
const Panes = tiwi(Column)`
  gap-10
`;

const Stack = tiwi(Column)`
  gap-4
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Note = tiwi.text`
  max-w-[720px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const Pane: FC<PaneProps> = props => {
  const { strength, example, size, testID } = props;
  const { window, icon, title, description, balancedWidth, actions, isInTable } = example;
  const state: ReactNode = (
    <EmptyState strength={strength} title={title} description={description} balancedWidth={balancedWidth} icon={icon} testID={testID}>
      {actions.length > 0 ? (
        <Buttons role="none">
          {actions.map((label, i) => <Button key={label} variant={i > 0 ? "primary" : "base"} onPress={() => {}}>{label}</Button>)}
        </Buttons>
      ) : undefined}
    </EmptyState>
  );
  return (
    <WindowFrame title={window} layout="unified" width={size.w} height={size.h} testID={`${testID}-window`}>
      <WindowContent isAlone testID={`${testID}-content`}>
        {isInTable ? (
          <Table
            label={window}
            rows={NO_ITEMS}
            rowKey={(item) => item.name}
            columns={COLUMNS}
            sort={{ column: "name", direction: "ascending" }}
            emptyContent={state}
            testID={`${testID}-table`}
          />
        ) : state}
      </WindowContent>
    </WindowFrame>
  );
};

const Apps: FC = () => (
  <Pair>
    <Panes>
      {[NOTES, MESSAGES].map((example) => <Pane key={example.id} example={example} size={WIDE} testID={`es-${example.id}`} />)}
    </Panes>
    <Panes>
      {[DENIED, EMPTY, SEARCH].map((example) => <Pane key={example.id} example={example} size={WIDE} testID={`es-${example.id}`} />)}
    </Panes>
  </Pair>
);

const Scale: FC = () => (
  <Page>
    {SCALE.map((steps) => (
      <Steps key={steps[0]?.strength}>
        {steps.map(({ strength, caption }) => (
          <Stack key={strength}>
            <Caption>{caption}</Caption>
            <Pair>
              {[NOTES, DENIED].map((example) => <Pane key={example.id} strength={strength} example={example} size={STEP} testID={`ess-${strength}-${example.id}`} />)}
            </Pair>
          </Stack>
        ))}
      </Steps>
    ))}
  </Page>
);

const Narrow: FC = () => (
  <Pair>
    {GERMAN.map((example) => <Pane key={example.id} example={example} size={NARROW} testID={`esn-${example.id}`} />)}
  </Pair>
);

const Answer: FC<AnswerProps> = props => {
  const { after } = props;
  const [isLoading, setIsLoading] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsLoading(false), after);
    return () => clearTimeout(timer);
  }, [after]);
  const notes = NOTES;
  return (
    <EmptyState title={notes.title} description={notes.description} balancedWidth={NOTES_LINE} icon={notes.icon} isLoading={isLoading} testID="esl-live">
      <Button onPress={() => {}}>{notes.actions[0]}</Button>
    </EmptyState>
  );
};

const Loading: FC = () => {
  const [run, setRun] = useState({ count: 0, after: 0 });
  const start = (after: number) => setRun((r) => ({ count: r.count + 1, after }));
  return (
    <Page>
      <Note>A pane that does not know yet whether it is empty shows nothing for the first 0.3 s, then a small busy sign. It never shows the empty state before the answer is known. When the answer comes, it takes the place of the sign at once.</Note>
      <Pair>
        <Stack>
          <Caption>Until 0.3 s</Caption>
          <WindowFrame title="Notes" layout="unified" width={280} height={260}><WindowContent isAlone>{undefined}</WindowContent></WindowFrame>
        </Stack>
        <Stack>
          <Caption>From 0.3 s</Caption>
          <WindowFrame title="Notes" layout="unified" width={280} height={260}>
            <WindowContent isAlone><PaneLoading shouldWait={false} testID="esl-sign" /></WindowContent>
          </WindowFrame>
        </Stack>
        <Stack>
          <Caption>Try it</Caption>
          <WindowFrame title="Notes" layout="unified" width={280} height={260}>
            <WindowContent isAlone testID="esl-content"><Answer key={run.count} after={run.after} /></WindowContent>
          </WindowFrame>
          <Buttons>
            <Button testID="esl-quick" onPress={() => start(200)}>Answer in 0.2 s</Button>
            <Button testID="esl-slow" onPress={() => start(2000)}>Answer in 2 s</Button>
          </Buttons>
        </Stack>
      </Pair>
    </Page>
  );
};

export const EmptyStatesScale = entry("Empty state: the scale", () => <Scale />, { group: GROUP, size: [1576, 1024], padding: 24 });
export const EmptyStates = entry("Empty state", () => <Apps />, { group: GROUP, size: [952, 1064], padding: 24 });
export const EmptyStatesNarrow = entry("Empty state: narrow, long words", () => <Narrow />, { group: GROUP, size: [756, 440] });
export const EmptyStatesLoading = entry("Empty state: while loading", () => <Loading />, { group: GROUP, size: [936, 460], padding: 24, moving: true });
