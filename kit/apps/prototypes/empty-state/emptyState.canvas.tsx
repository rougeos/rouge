// A pane with nothing in it (T951): two looks side by side, over Files, Notes and Messages, in wide
// panes and in narrow ones with long German words, and what a pane shows while it is loading.
import { useEffect, useState, type FC } from "react";
import { Button, Column, Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { entry } from "@rouge-kit/canvas";
import { folderOpen, history, messagesSquare, notebookPen, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { EmptyState, type EmptyStateLook } from "./emptyState.tsx";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

interface Example {
  readonly id: string;
  readonly app: string;
  readonly icon: IconData;
  readonly title: string;
  readonly description: string;
  readonly action: string | undefined;
}

//
// Constants.
//

const GROUP = "Components/Empty state";

const LOOKS: readonly { readonly look: EmptyStateLook; readonly caption: string }[] = [
  { look: "quiet", caption: "1. Quiet: a 14 pt title, a 32 pt icon" },
  { look: "titled", caption: "2. Titled: a 20 pt title, a 48 pt icon" },
];

const ENGLISH: readonly Example[] = [
  { id: "files", app: "Files", icon: folderOpen, title: "This Folder Is Empty", description: "Files you save or move to Projects show here.", action: undefined },
  { id: "notes", app: "Notes", icon: notebookPen, title: "No Notes Yet", description: "The notes you write are kept on this device.", action: "New Note" },
  { id: "messages", app: "Messages", icon: messagesSquare, title: "No Conversation Selected", description: "Choose a conversation from the list, or start a new one.", action: "New Conversation" },
];

const GERMAN: readonly Example[] = [
  { id: "files", app: "Dateien", icon: history, title: "Keine Wiederherstellungspunkte", description: "Frühere Fassungen dieser Datei erscheinen hier, sobald die erste Datensicherung abgeschlossen ist.", action: undefined },
  { id: "notes", app: "Notizen", icon: notebookPen, title: "Noch keine Notizen", description: "Ihre Notizen werden auf diesem Gerät gespeichert und erscheinen hier, sobald Sie die erste geschrieben haben.", action: "Neue Notiz" },
  { id: "messages", app: "Nachrichten", icon: messagesSquare, title: "Keine Unterhaltung ausgewählt", description: "Wählen Sie eine Unterhaltung aus der Liste aus, oder beginnen Sie eine neue mit jemandem aus Ihren Kontakten.", action: "Neue Unterhaltung" },
];

const WIDE = { w: 440, h: 300 };
const NARROW = { w: 220, h: 340 };

//
// Props.
//

interface PaneProps {
  readonly look: EmptyStateLook;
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
  const { look, example, size, testID } = props;
  return (
    <WindowFrame title={example.app} layout="unified" width={size.w} height={size.h} testID={`${testID}-window`}>
      <WindowContent isAlone testID={`${testID}-content`}>
        <EmptyState look={look} icon={example.icon} title={example.title} description={example.description} testID={testID}>
          {example.action !== undefined ? <Button onPress={() => {}}>{example.action}</Button> : undefined}
        </EmptyState>
      </WindowContent>
    </WindowFrame>
  );
};

const Wide: FC = () => (
  <Pair>
    {LOOKS.map(({ look, caption }) => (
      <Stack key={look}>
        <Caption>{caption}</Caption>
        <Panes>
          {ENGLISH.map((example) => <Pane key={example.id} look={look} example={example} size={WIDE} testID={`es-${look}-${example.id}`} />)}
        </Panes>
      </Stack>
    ))}
  </Pair>
);

const Narrow: FC = () => (
  <Page>
    {LOOKS.map(({ look, caption }) => (
      <Stack key={look}>
        <Caption>{caption}</Caption>
        <Pair>
          {GERMAN.map((example) => <Pane key={example.id} look={look} example={example} size={NARROW} testID={`esn-${look}-${example.id}`} />)}
        </Pair>
      </Stack>
    ))}
  </Page>
);

const Answer: FC<AnswerProps> = props => {
  const { after } = props;
  const [isLoading, setIsLoading] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsLoading(false), after);
    return () => clearTimeout(timer);
  }, [after]);
  const notes = ENGLISH[1]!;
  return (
    <EmptyState look="quiet" icon={notes.icon} title={notes.title} description={notes.description} isLoading={isLoading} testID="esl-live">
      <Button onPress={() => {}}>{notes.action}</Button>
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

export const EmptyStates = entry("Empty state (compare)", () => <Wide />, { group: GROUP, size: [952, 1100], padding: 24 });
export const EmptyStatesNarrow = entry("Empty state: narrow, long words (compare)", () => <Narrow />, { group: GROUP, size: [756, 870] });
export const EmptyStatesLoading = entry("Empty state: while loading", () => <Loading />, { group: GROUP, size: [936, 460], padding: 24, moving: true });
