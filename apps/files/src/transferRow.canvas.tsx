// T797. The pending choices and the copy use sample data and no file operations.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, CutTextTooltip, Preview, ToolbarSpace, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TransferQueue, type QueuedTransfer } from "./transferQueue.ts";
import { TransferRow } from "./transferRow.tsx";
import { transferCount, transferTitle } from "./transferText.ts";
import { useTransfers } from "./useTransfers.ts";

//
// Constants.
//

const QUEUE = new TransferQueue(async () => ({ kind: "unsupported" }));
const NAME = "Same.txt";
const OFFER = "Same 2.txt";
const PAIR = [
  { id: "first", source: "North", operation: "copy" },
  { id: "second", source: "South", operation: "move" },
] as const;

const CONFLICTS = fake(useTransfers, () => ({
  transfers: PAIR.map(({ id, source, operation }): QueuedTransfer => ({
    id, source, operation, destination: "Target", name: NAME, targetName: NAME, attempt: 1,
    phase: "conflict", isQueued: false, isCanceling: false,
    completedBytes: 0, fraction: undefined, bytesPerSecond: undefined,
    result: operation === "copy" ? { kind: "exists", sizes: { incoming: 5, existing: 5 } } : { kind: "exists" },
    conflict: { id, targetLabel: NAME, proposal: { key: OFFER, label: OFFER } },
  })),
  bytesPerSecond: undefined, isMeasuring: false, quit: undefined,
}));

const COPY = fake(useTransfers, () => ({
  transfers: [{
    id: "copy", source: "North", destination: "Target", operation: "copy", name: "Survey.pdf", targetName: "Survey.pdf",
    attempt: 1, phase: "copying", isQueued: false, isCanceling: false, result: undefined, conflict: undefined,
    completedBytes: 48_000_000, totalBytes: 80_000_000, fraction: 0.6, bytesPerSecond: 12_000_000,
  } satisfies QueuedTransfer],
  bytesPerSecond: 12_000_000, isMeasuring: true, quit: undefined,
}));

//
// Style.
//

const Comparison = tiwi(Column)`
  gap-6
`;

const Body = tiwi(Column)`
  px-4
  pb-3
  gap-3
`;

//
// Component.
//

const Sample: FC = () => {
  const { transfers } = useTransfers(QUEUE);
  const isSingle = transfers.length === 1;
  const testID = isSingle ? "sample-copy" : "sample-transfers";
  return (
    <WindowFrame
      title={isSingle ? transferTitle(transfers[0]) : transferCount(transfers.length)}
      toolbar={isSingle ? <ToolbarSpace /> : undefined}
      toolbarSize="small"
      isClosable={false}
      isMinimizable={false}
      layout="unified"
      width={428}
      height={isSingle ? 108 : 182}
      testID={testID}
    >
      <CutTextTooltip isEnabled testID={`${testID}-names`}>
        <Body role="none">
          {transfers.map(transfer => (
            <TransferRow
              key={transfer.id}
              transfer={transfer}
              isNew={false}
              canRetry={false}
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

export const Conflicts = entry("Same name in two folders", () => (
  <Preview>
    <Comparison role="none">
      <Fakes fakes={[CONFLICTS]}><Sample /></Fakes>
      <Fakes fakes={[COPY]}><Sample /></Fakes>
    </Comparison>
  </Preview>
), { group: "Apps/Files", size: [492, 378], padding: 32, background: "sunken" });
