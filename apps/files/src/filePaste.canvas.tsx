// T3072. Copy and Paste of files over sample data: the item's menu, the menu beside the items, and
// the transfer window after a paste. No file is read or written.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, CutTextTooltip, List, Preview, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP } from "./commands.ts";
import { FilesMenu } from "./filesMenu.tsx";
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
  ...BASE, id: "plain", name: "Invoices", targetName: "Invoices", phase: "completed", completedBytes: 0,
  result: { kind: "copied", completedBytes: 0, isShared: false, notKept: ["accessList"] },
}]);

const MENU = { group: "Apps/Files", size: [460, 300], padding: 24, background: "sunken" } as const;

// Sentences proposed for a refusal of the clipboard (T3076), for the owner's look. None is in the
// app yet: until one is approved, a refusal is said in the words of a change that failed.
const PROPOSED = [
  ["Copy was refused", "Files couldn’t copy these items. Try again."],
  ["More was copied than can be read", "Too much was copied to paste at once. Copy fewer items and try again."],
  ["A copied name is not text", "One of the copied names can’t be read, so nothing was pasted."],
  ["The app that copied did not answer", "The app you copied from didn’t answer. Copy again, then paste."],
] as const;

//
// Style.
//

const Listing = tiwi(Column)`
  w-full
  h-full
  bg-surface
`;

const Proposal = tiwi(Column)`
  gap-1
`;

const Case = tiwi.text`
  text-sm
  text-secondary
`;

const Sentence = tiwi.text`
  text-primary
`;

const Sheet = tiwi(Column)`
  gap-5
`;

const Dock = tiwi(Column)`
  w-[200px]
  gap-3
`;

const Body = tiwi(Column)`
  px-4
  pb-3
  gap-3
`;

//
// Component.
//

const Sample: FC<{ readonly rows: readonly string[] }> = props => {
  const { rows } = props;
  const registry = useCommandRegistry(FILES_KEYMAP);
  return (
    <Preview>
      <CommandWindow registry={registry} isActive={false}>
        <FilesMenu
          byName={FILES}
          clipboard={{ selection: rows, canPaste: true, canCopy: keys => keys.length > 0, onCopy: () => {}, onPaste: () => {} }}
          hasListFocus
          dock={undefined}
          open={undefined}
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

export const CopyMenu = entry("Copy in an item’s menu", () => <Sample rows={["Coast map.pdf"]} />, MENU);

export const PasteMenu = entry("Paste beside the items", () => <Sample rows={[]} />, MENU);

export const PasteWindow = entry("A paste in work, with a conflict and a failure", () => (
  <Preview>
    <Fakes fakes={[PASTED]}><Pasted /></Fakes>
  </Preview>
), { group: "Apps/Files", size: [492, 394], padding: 32, background: "sunken" });

export const ProposedSentences = entry("Proposed: when the clipboard refuses", () => (
  <Preview>
    <Sheet role="none">
      {PROPOSED.map(([when, sentence]) => (
        <Proposal key={when} role="none">
          <Case>{when}</Case>
          <Sentence>{sentence}</Sentence>
        </Proposal>
      ))}
    </Sheet>
  </Preview>
), MENU);

export const FolderRows = entry("A folder stopped, incomplete and out of space", () => (
  <Preview>
    <Fakes fakes={[FOLDERS]}><Pasted height={360} /></Fakes>
  </Preview>
), { group: "Apps/Files", size: [492, 324], padding: 32, background: "sunken" });

export const FolderSidebar = entry("The sidebar’s summary of a folder that is not whole", () => (
  <Preview>
    <Dock role="none">
      {ROWS.map(row => (
        <TransferSidebar key={row.id} transfers={[row]} notices={[]} bytesPerSecond={undefined} testID={`dock-${row.id}`} onShow={() => {}} />
      ))}
    </Dock>
  </Preview>
), { group: "Apps/Files", size: [232, 300], padding: 16, background: "sunken" });
