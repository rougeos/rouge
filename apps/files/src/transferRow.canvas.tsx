// T797. The two pending choices use invented names and no file operations.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, CutTextTooltip, Preview, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TransferQueue, type QueuedTransfer } from "./transferQueue.ts";
import { TransferRow } from "./transferRow.tsx";
import { transferCount } from "./transferText.ts";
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

//
// Style.
//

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
  return (
    <WindowFrame
      title={transferCount(transfers.length)}
      isClosable={false}
      isMinimizable={false}
      layout="unified"
      width={428}
      height={182}
      testID="sample-transfers"
    >
      <CutTextTooltip isEnabled testID="sample-names">
        <Body role="none">
          {transfers.map(transfer => (
            <TransferRow
              key={transfer.id}
              transfer={transfer}
              isNew={false}
              canRetry={false}
              onAction={() => {}}
              onDismissNotice={() => {}}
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
  <Fakes fakes={[CONFLICTS]}><Preview><Sample /></Preview></Fakes>
), { group: "Apps/Files", size: [492, 246], padding: 32, background: "sunken" });
