// The empty state in Files (T951, T866): a folder that could not be read, an empty one and a search
// with no matches, each under the table's headings. The quiet look, the look Files has now, and for
// the failure a third: quiet, with a firmer title and icon.
import type { FC, ReactNode } from "react";
import { Button, Column, Row, Table, WindowContent, WindowFrame, type TableColumn } from "@rouge-kit/components";
import { entry } from "@rouge-kit/canvas";
import { folderLock, folderOpen, searchX, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { EmptyState, type EmptyStateTone } from "./emptyState.tsx";
import { FolderStatus } from "./folderStatus.tsx";

//
// Types.
//

type Look = EmptyStateTone | "files";

interface Item {
  readonly name: string;
  readonly kind: string;
}

interface Case {
  readonly id: string;
  readonly folder: string;
  readonly icon: IconData;
  readonly title: string;
  readonly reason: string | undefined;
  readonly actions: readonly { readonly label: string; readonly isPrimary: boolean }[];
}

//
// Constants.
//

const COLUMNS: readonly TableColumn<Item>[] = [
  { id: "name", title: "Name", value: (item) => item.name, flex: 1, isSortable: true },
  { id: "kind", title: "Kind", value: (item) => item.kind, width: 110 },
];

const NO_ITEMS: readonly Item[] = [];

const CASES: readonly Case[] = [
  {
    id: "denied", folder: "Documents", icon: folderLock,
    title: "Can’t open this folder", reason: "You don’t have permission to open this folder.",
    actions: [{ label: "Go Up", isPrimary: false }, { label: "Retry", isPrimary: true }],
  },
  {
    id: "empty", folder: "Receipts", icon: folderOpen,
    title: "This folder is empty", reason: undefined,
    actions: [{ label: "Go Up", isPrimary: false }],
  },
  {
    id: "search", folder: "Documents", icon: searchX,
    title: "No matching items", reason: undefined,
    actions: [{ label: "Clear Search", isPrimary: false }],
  },
];

const LOOKS: readonly { readonly look: Look; readonly caption: string; readonly cases: readonly Case[] }[] = [
  { look: "quiet", caption: "1. Quiet, as in the other apps", cases: CASES },
  { look: "files", caption: "2. What Files has now", cases: CASES },
  { look: "firm", caption: "3. Quiet, firmer when something failed", cases: CASES.slice(0, 1) },
];

//
// Props.
//

interface FolderPaneProps {
  readonly look: Look;
  readonly example: Case;
  readonly testID: string;
}

//
// Style.
//

const Looks = tiwi(Row)`
  items-start
  gap-6
`;

const Stack = tiwi(Column)`
  gap-4
`;

// The panes stand clear of each other's shadows.
const Panes = tiwi(Column)`
  gap-10
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

//
// Component.
//

const FolderPane: FC<FolderPaneProps> = props => {
  const { look, example, testID } = props;
  const { folder, icon, title, reason, actions } = example;
  const buttons: ReactNode = (
    <Buttons role="none">
      {actions.map(({ label, isPrimary }) => (
        <Button key={label} variant={isPrimary ? "primary" : "base"} onPress={() => {}}>{label}</Button>
      ))}
    </Buttons>
  );
  return (
    <WindowFrame title={folder} layout="unified" width={440} height={300} testID={`${testID}-window`}>
      <WindowContent isAlone testID={`${testID}-content`}>
        <Table
          label={folder}
          rows={NO_ITEMS}
          rowKey={(item) => item.name}
          columns={COLUMNS}
          sort={{ column: "name", direction: "ascending" }}
          emptyContent={look === "files"
            ? <FolderStatus title={title} reason={reason} icon={icon} testID={testID}>{buttons}</FolderStatus>
            : <EmptyState spacing="roomier" tone={look} title={title} description={reason} icon={icon} testID={testID}>{buttons}</EmptyState>}
          testID={`${testID}-table`}
        />
      </WindowContent>
    </WindowFrame>
  );
};

const InFiles: FC = () => (
  <Looks>
    {LOOKS.map(({ look, caption, cases }) => (
      <Stack key={look}>
        <Caption>{caption}</Caption>
        <Panes>
          {cases.map((example) => <FolderPane key={example.id} look={look} example={example} testID={`esf-${look}-${example.id}`} />)}
        </Panes>
      </Stack>
    ))}
  </Looks>
);

export const EmptyStatesInFiles = entry("Empty state: in Files (compare)", () => <InFiles />, { group: "Components/Empty state", size: [1416, 1100], padding: 24 });
