// A pane with nothing in it (T951): in Notes, in Messages and in the cases of Files, in narrow
// panes with long German words, and what a pane shows while it is not known yet.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { folderLock, folderOpen, history, messagesSquare, notebookPen, searchX } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { EmptyState } from "./emptyState.tsx";
import { Row } from "./row.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

interface Item {
  readonly name: string;
  readonly kind: string;
}

//
// Constants.
//

const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: item => item.name, flex: 1, isSortable: true },
  { id: "kind", title: "Kind", value: item => item.kind, width: 110 },
];

const NO_ITEMS: readonly Item[] = [];

const GROUP = "Components/Empty state";

//
// Props.
//

interface AnswerProps {
  /** How long the pane waits before it knows that it is empty. */
  readonly after: number;
}

//
// Style.
//

const Pair = tiwi(Row)`
  items-start
  gap-10
`;

const Panes = tiwi(Column)`
  gap-10
`;

const Note = tiwi.text`
  w-[440px]

  text-xs
  text-secondary
  whitespace-normal
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Stack = tiwi(Column)`
  gap-4
`;

//
// Component.
//

const Apps: FC = () => (
  <Pair>
    <Panes>
      <WindowFrame title="Notes" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <EmptyState title="No Notes Yet" description="The notes you write are kept on this device." icon={notebookPen} testID="es-notes">
            <Button onPress={() => {}}>New Note</Button>
          </EmptyState>
        </WindowContent>
      </WindowFrame>
      <WindowFrame title="Messages" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <EmptyState title="No Conversation Selected" description="Choose a conversation from the list, or start a new one." icon={messagesSquare} testID="es-messages">
            <Button onPress={() => {}}>New Conversation</Button>
          </EmptyState>
        </WindowContent>
      </WindowFrame>
    </Panes>
    <Panes>
      <WindowFrame title="Documents" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <Table label="Documents" rows={NO_ITEMS} rowKey={item => item.name} columns={COLUMNS} sort={{ column: "name", direction: "ascending" }} emptyContent={
            <EmptyState title="Can’t Open This Folder" description="You don’t have permission to open this folder." icon={folderLock} testID="es-denied">
              <Button onPress={() => {}}>Go Up</Button>
              <Button variant="primary" onPress={() => {}}>Retry</Button>
            </EmptyState>
          } />
        </WindowContent>
      </WindowFrame>
      <WindowFrame title="Receipts" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <Table label="Receipts" rows={NO_ITEMS} rowKey={item => item.name} columns={COLUMNS} sort={{ column: "name", direction: "ascending" }} emptyContent={
            <EmptyState title="This Folder Is Empty" icon={folderOpen} testID="es-empty">
              <Button onPress={() => {}}>Go Up</Button>
            </EmptyState>
          } />
        </WindowContent>
      </WindowFrame>
      <WindowFrame title="Documents" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <EmptyState title="No Matching Items" icon={searchX} testID="es-search">
            <Button onPress={() => {}}>Clear Search</Button>
          </EmptyState>
        </WindowContent>
      </WindowFrame>
    </Panes>
  </Pair>
);

// The last pane is lower than what it holds: it scrolls, from its title down.
const Narrow: FC = () => (
  <Pair>
    <WindowFrame title="Dateien" layout="unified" width={220} height={340}>
      <WindowContent isAlone>
        <EmptyState title={"Keine Wiederherstellungs\u00adpunkte"} description="Frühere Fassungen dieser Datei erscheinen hier, sobald die erste Datensicherung abgeschlossen ist." icon={history} testID="esn-files" />
      </WindowContent>
    </WindowFrame>
    <WindowFrame title="Notizen" layout="unified" width={220} height={340}>
      <WindowContent isAlone>
        <EmptyState title="Noch keine Notizen" description="Ihre Notizen werden auf diesem Gerät gespeichert und erscheinen hier, sobald Sie die erste geschrieben haben." icon={notebookPen} testID="esn-notes">
          <Button onPress={() => {}}>Neue Notiz</Button>
        </EmptyState>
      </WindowContent>
    </WindowFrame>
    <WindowFrame title="Nachrichten" layout="unified" width={220} height={340}>
      <WindowContent isAlone>
        <EmptyState title="Keine Unterhaltung ausgewählt" description="Wählen Sie eine Unterhaltung aus der Liste aus, oder beginnen Sie eine neue mit jemandem aus Ihren Kontakten." icon={messagesSquare} testID="esn-messages">
          <Button onPress={() => {}}>Neue Unterhaltung</Button>
        </EmptyState>
      </WindowContent>
    </WindowFrame>
    <WindowFrame title="Dokumente" layout="unified" width={220} height={180}>
      <WindowContent isAlone>
        <EmptyState title="Dieser Ordner kann nicht geöffnet werden" description="Sie haben keine Berechtigung, diesen Ordner zu öffnen." icon={folderLock} testID="esn-low">
          <Button onPress={() => {}}>Nach oben</Button>
          <Button variant="primary" onPress={() => {}}>Wiederholen</Button>
        </EmptyState>
      </WindowContent>
    </WindowFrame>
  </Pair>
);

const Answer: FC<AnswerProps> = props => {
  const { after } = props;
  const [isLoading, setIsLoading] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsLoading(false), after);
    return () => clearTimeout(timer);
  }, [after]);

  return (
    <EmptyState title="No Notes Yet" description="The notes you write are kept on this device." icon={notebookPen} isLoading={isLoading} testID="esl-live">
      <Button onPress={() => {}}>New Note</Button>
    </EmptyState>
  );
};

const Loading: FC = () => {
  const [run, setRun] = useState({ count: 0, after: 0 });
  const start = (after: number) => setRun(last => ({ count: last.count + 1, after }));

  return (
    <Stack>
      <Note>Nothing for 0.3 s, then the spinner; never the texts before the answer is known.</Note>
      {/* Above the window, clear of its shadow. */}
      <Buttons>
        <Button testID="esl-quick" onPress={() => start(200)}>Answer in 0.2 s</Button>
        <Button testID="esl-slow" onPress={() => start(2000)}>Answer in 2 s</Button>
      </Buttons>
      <WindowFrame title="Notes" layout="unified" width={440} height={300}>
        <WindowContent isAlone>
          <Answer key={run.count} after={run.after} />
        </WindowContent>
      </WindowFrame>
    </Stack>
  );
};

export const EmptyStates = entry("Empty state", () => <Apps />, { group: GROUP, size: [968, 1028], padding: 24 });
export const EmptyStatesNarrow = entry("Empty state: narrow, long words", () => <Narrow />, { group: GROUP, size: [1048, 388], padding: 24 });
export const EmptyStatesLoading = entry("Empty state: while loading", () => <Loading />, { group: GROUP, size: [488, 436], padding: 24, moving: true });
