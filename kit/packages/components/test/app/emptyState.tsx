// EmptyState in the panes it is checked in (test/empty_state.py, T951): a wide one; a table at the
// height Files' smallest window leaves it, and one lower than what it holds; a narrow one with
// long German words; and one that does not know yet whether it is empty. `PANE` picks which.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { folderLock } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, EmptyState, Table, Text, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Item {
  readonly name: string;
}

//
// Constants.
//

const PANE = process.env.PANE ?? "wide";
const COLUMNS: readonly TableColumn<Item>[] = [{ id: "name", title: "Name", value: item => item.name }];
const NO_ITEMS: readonly Item[] = [];

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi(Column)`
  ${{
    size: {
      wide: `
        w-[440px]
        h-[300px]
      `,
      smallest: `
        w-[480px]
        h-[270px]
      `,
      low: `
        w-[480px]
        h-[150px]
      `,
      narrow: `
        w-[220px]
        h-[400px]
      `,
    },
  }}
`;

// Drawn in the frame that mounts the empty state.
const Mark = tiwi.view`
  bg-fill-2
`;

//
// Component.
//

const Denied: FC = () => (
  <Table label="Files" rows={NO_ITEMS} rowKey={item => item.name} columns={COLUMNS} className="grow" testID="table" emptyContent={
    <EmptyState title={t`Can’t Open This Folder`} description={t`You don’t have permission to open this folder.`} icon={folderLock} testID="es">
      <Button testID="up" onPress={() => {}}><Tr>Go Up</Tr></Button>
      <Button testID="retry" variant="primary" onPress={() => {}}><Tr>Retry</Tr></Button>
    </EmptyState>
  } />
);

const Loading: FC = () => {
  const [state, setState] = useState<"before" | "loading" | "answered">("before");
  return (
    <Page>
      <Button testID="load" onPress={() => setState("loading")}>Load</Button>
      <Button testID="answer" onPress={() => setState("answered")}>Answer</Button>
      {state !== "before" && (
        <Pane $size="wide">
          <Mark testID="mark">
            <Text>Mounted</Text>
          </Mark>
          <EmptyState title="No Notes Yet" description="The notes you write are kept on this device." isLoading={state === "loading"} testID="es" />
        </Pane>
      )}
    </Page>
  );
};

const App: FC = () => {
  if (PANE === "loading") {
    return <Loading />;
  }
  return (
    <Page>
      {PANE === "wide" && (
        <Pane $size="wide" testID="pane">
          <EmptyState title="No Conversation Selected" description="Choose a conversation from the list, or start a new one." icon={folderLock} testID="es">
            <Button testID="start" onPress={() => {}}>New Conversation</Button>
          </EmptyState>
        </Pane>
      )}
      {PANE === "narrow" && (
        <Pane $size="narrow" testID="pane">
          <EmptyState title={"Keine Wiederherstellungs\u00adpunkte"} description="Wählen Sie eine Unterhaltung aus der Liste aus, oder beginnen Sie eine neue mit jemandem aus Ihren Kontakten." icon={folderLock} testID="es">
            <Button testID="up" onPress={() => {}}>Nach oben</Button>
            <Button testID="retry" variant="primary" onPress={() => {}}>Wiederholen</Button>
          </EmptyState>
        </Pane>
      )}
      {PANE === "smallest" && <Pane $size="smallest" testID="pane"><Denied /></Pane>}
      {PANE === "low" && <Pane $size="low" testID="pane"><Denied /></Pane>}
    </Page>
  );
};

render(<App />);
