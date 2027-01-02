// T3072. Copy and Paste of files over sample data: the item's menu, the menu beside the items, and
// the transfer window after a paste. No file is read or written.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, CutTextTooltip, List, Preview, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP } from "./commands.ts";
import { FilesMenu, type OpenActions } from "./filesMenu.tsx";
import type { FolderEntry } from "./folderCache.ts";
import { TransferQueue, type QueuedTransfer } from "./transferQueue.ts";
import { TransferRow } from "./transferRow.tsx";
import { TransferSidebar } from "./transferSidebar.tsx";
import { transferCount } from "./transferText.ts";
import { useTransfers } from "./useTransfers.ts";

//
// Constants.
//

const NAMES = ["Coast map.pdf", "Garden plan.pdf", "Reading list.txt"];
const FILES = new Map(NAMES.map((name): [string, FolderEntry] => [name, { name, kind: "file" }]));
const ITEMS = NAMES.map(name => ({ id: name, title: name }));

const QUEUE = new TransferQueue(async () => ({ kind: "unsupported" }));
const BASE = { source: "Downloads", destination: "Documents", operation: "copy", attempt: 1, isQueued: false, isCanceling: false,
  bytesPerSecond: undefined, fraction: undefined, conflict: undefined } as const;

const PASTED = fake(useTransfers, () => ({
  transfers: [
    {
      ...BASE, id: "work", name: "Field recordings.zip", targetName: "Field recordings.zip", phase: "copying", result: undefined,
      completedBytes: 1_100_000_000, totalBytes: 1_840_000_000, fraction: 0.6, bytesPerSecond: 210_000_000,
    },
    {
      ...BASE, id: "taken", name: "Reading list.txt", targetName: "Reading list.txt", phase: "conflict", completedBytes: 0,
      result: { kind: "exists", sizes: { incoming: 2100, existing: 1800 } },
      conflict: { id: "taken", targetLabel: "Reading list.txt", proposal: { key: "Reading list 2.txt", label: "Reading list 2.txt" } },
    },
    {
      ...BASE, id: "full", name: "Survey.pdf", targetName: "Survey.pdf", phase: "failed", completedBytes: 0,
      result: { kind: "noSpace", side: "to" },
    },
    {
      ...BASE, id: "done", name: "Coast map.pdf", targetName: "Coast map.pdf", phase: "completed", completedBytes: 2_170_000,
      result: { kind: "copied", completedBytes: 2_170_000, isShared: false },
    },
  ] satisfies QueuedTransfer[],
  bytesPerSecond: 210_000_000, isMeasuring: true, quit: undefined,
}));

// A folder's copies that are not whole, with names long enough to be cut.
const TRIP = "Photographs from the long walk along the north coast";
const ROWS: readonly QueuedTransfer[] = [
  {
    ...BASE, id: "stopped", name: TRIP, targetName: TRIP, phase: "canceled", completedBytes: 0,
    result: { kind: "canceled", folder: { copied: 80, total: 100, special: 0, failures: 0, missing: [] } },
  },
  {
    ...BASE, id: "partial", name: "Recordings", targetName: "Recordings", phase: "failed", completedBytes: 0,
    result: {
      kind: "failed",
      folder: {
        copied: 19_990, total: 20_000, special: 0, failures: 4,
        missing: [{ path: "Second week by the harbor/Dawn chorus from the old pier, take two.wav", reason: "EACCES" }],
      },
    },
  },
  {
    ...BASE, id: "space", name: TRIP, targetName: TRIP, phase: "failed", completedBytes: 0,
    result: { kind: "noSpace", side: "to", folder: { copied: 12_480, total: 20_000, special: 0, failures: 0, missing: [] } },
  },
];

const folderRows = (transfers: readonly QueuedTransfer[]) =>
  fake(useTransfers, () => ({ transfers, bytesPerSecond: undefined, isMeasuring: false, quit: undefined }));

// Whole, but on a disk that could not hold everything about it (T3079).
const FOLDERS = folderRows([...ROWS, {
  ...BASE, id: "plain", name: "Invoices", targetName: "Invoices", isFolder: true, phase: "completed", completedBytes: 0,
  result: { kind: "copied", completedBytes: 0, isShared: false, notKept: ["accessList"] },
}]);

// A folder copied on one disk, which shares its data: it goes by items (T3189).
const SHARED: QueuedTransfer = {
  ...BASE, id: "shared", name: "Photographs", targetName: "Photographs", isFolder: true, phase: "copying", result: undefined,
  completedBytes: 0, totalBytes: 12_000_000, items: { copied: 41_500, total: 120_000 },
  byItems: { fraction: 41_500 / 120_000 }, fraction: 41_500 / 120_000,
};

const MENU = { group: "Apps/Files", size: [460, 300], padding: 24, background: "sunken" } as const;

//
// Style.
//

const Listing = tiwi(Column)`
  w-full
  h-full
  bg-surface
`;

const Dock = tiwi(Column)`
  w-[200px]
  gap-3
`;

const Comparison = tiwi(Column)`
  gap-4
`;

const Body = tiwi(Column)`
  px-4
  pb-3
  gap-3
`;

//
// Component.
//

const Sample: FC<{ readonly rows: readonly string[]; readonly open?: OpenActions }> = props => {
  const { rows, open } = props;
  const registry = useCommandRegistry(FILES_KEYMAP);
  return (
    <Preview>
      <CommandWindow registry={registry} isActive={false}>
        <FilesMenu
          byName={FILES}
          clipboard={{ selection: rows, canPaste: true, canCopy: keys => keys.length > 0, onCopy: () => {}, onPaste: () => {} }}
          hasListFocus
          dock={undefined}
          open={open}
          testID="sample-menu"
          onRename={undefined}
          onRenameSelection={undefined}
          defaultAt={rows.length ? [150, 60] : [150, 150]}
          defaultRows={rows}
        >
          <Listing role="none">
            <List label="Documents" items={ITEMS} selected={[...rows]} testID="sample-list" />
          </Listing>
        </FilesMenu>
      </CommandWindow>
    </Preview>
  );
};

const Pasted: FC<{ readonly height?: number }> = props => {
  const { height = 330 } = props;
  const { transfers } = useTransfers(QUEUE);
  return (
    <WindowFrame
      title={transferCount(transfers.length)}
      toolbarSize="small"
      isClosable={false}
      isMinimizable={false}
      layout="unified"
      width={428}
      height={height}
      testID="sample-pasted"
    >
      <CutTextTooltip isEnabled testID="sample-pasted-names">
        <Body role="none">
          {transfers.map(transfer => (
            <TransferRow
              key={transfer.id}
              transfer={transfer}
              isNew={false}
              canRetry={transfer.phase === "failed"}
              isLost={false}
              isNotKeptSaid
              onAction={() => {}}
              onDismissNotice={() => {}}
              onShow={() => {}}
            />
          ))}
        </Body>
      </CutTextTooltip>
    </WindowFrame>
  );
};

//
// Entries.
//

export const OpenMenu = entry("Open and Open With in a file’s menu", () => (
  <Sample
    rows={["Coast map.pdf"]}
    open={{ selection: ["Coast map.pdf"], canOpen: () => true, onOpen: () => {}, canOpenWith: () => true, onOpenWith: () => {} }}
  />
), MENU);

export const CopyMenu = entry("Copy in an item’s menu", () => <Sample rows={["Coast map.pdf"]} />, MENU);

export const PasteMenu = entry("Paste beside the items", () => <Sample rows={[]} />, MENU);

export const PasteWindow = entry("A paste in work, with a conflict and a failure", () => (
  <Preview>
    <Fakes fakes={[PASTED]}><Pasted /></Fakes>
  </Preview>
), { group: "Apps/Files", size: [492, 394], padding: 32, background: "sunken" });

export const FolderRows = entry("A folder stopped, incomplete and out of space", () => (
  <Preview>
    <Fakes fakes={[FOLDERS]}><Pasted height={360} /></Fakes>
  </Preview>
), { group: "Apps/Files", size: [492, 424], padding: 32, background: "sunken" });

export const SharedFolder = entry("A large folder copied on one disk", () => (
  <Preview>
    <Comparison role="none">
      <Fakes fakes={[folderRows([SHARED])]}><Pasted height={108} /></Fakes>
      <Dock role="none">
        <TransferSidebar transfers={[SHARED]} notices={[]} bytesPerSecond={undefined} testID="dock-shared" onShow={() => {}} />
      </Dock>
    </Comparison>
  </Preview>
), { group: "Apps/Files", size: [492, 250], padding: 32, background: "sunken" });

export const FolderSidebar = entry("The sidebar’s summary of a folder that is not whole", () => (
  <Preview>
    <Dock role="none">
      {ROWS.map(row => (
        <TransferSidebar key={row.id} transfers={[row]} notices={[]} bytesPerSecond={undefined} testID={`dock-${row.id}`} onShow={() => {}} />
      ))}
    </Dock>
  </Preview>
), { group: "Apps/Files", size: [232, 300], padding: 16, background: "sunken" });
