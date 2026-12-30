import type { FC } from "react";
import { Button, Column, FileIcon, IconButton, ProgressBar, Row } from "@rouge-kit/components";
import { x } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isNameKey } from "./byteNames.ts";
import { fileKind } from "./fileIcon.ts";
import type { TransferAction } from "./useTransferWindow.ts";
import type { TransferEvidence } from "./useTransfers.ts";
import { isConfirmed, type QueuedTransfer } from "./transferQueue.ts";
import { compareSizes, displayName, formatRate, location, outcome, transferred, transferTitle } from "./transferText.ts";

//
// Props.
//

interface TransferRowProps {
  readonly transfer: QueuedTransfer | TransferEvidence;
  readonly isNew: boolean;
  readonly canRetry: boolean;
  readonly onAction: (transfer: QueuedTransfer, action: TransferAction) => void;
  readonly onDismissNotice: (notice: TransferEvidence) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  w-full
  shrink-0
  items-center
  gap-2
  exit-standard-blur

  ${{
    enter: `enter-standard-blur`,
  }}
`;

const Content = tiwi(Column)`
  flex-1
`;

const Name = tiwi.text`
  flex-1
  min-w-0
  text-xs
  font-medium
  text-primary
  truncate-middle
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const Track = tiwi(Column)`
  flex-1
`;

const StopSlot = tiwi(Column)`
  w-6
  h-6
  shrink-0
  items-center
  justify-center
`;

// Leave room for the 24 pt stop button and its 8 pt gap.
const Details = tiwi(Row)`
  items-center
  gap-2
  h-[18px]
  pe-8
`;

const Amount = tiwi.text`
  flex-1
  min-w-0
  truncate
  text-secondary-material
  text-xs
`;

const Speed = tiwi.text`
  text-xs
  text-primary
  font-medium
  shrink-0
`;

//
// Component.
//

export const TransferRow: FC<TransferRowProps> = props => {
  const { transfer, isNew, canRetry, onAction, onDismissNotice } = props;
  const notice = "request" in transfer ? transfer : undefined;
  const row = "request" in transfer ? undefined : transfer;
  const { id, name, source, operation } = "request" in transfer ? transfer.request : transfer;
  const { result } = transfer;
  const title = transferTitle(transfer);
  const kind = isNameKey(name) ? fileKind(name) : "file";
  const file = displayName(name);
  const conflict = row?.conflict;
  const alternative = conflict?.proposal && displayName(conflict.proposal.key);
  const isStopped = result?.kind === "canceled" && !result.isSkipped;
  const original = location(source);
  const sizes = result?.kind === "exists" && result.sizes;
  const action = operation === "move" ? t`Stop Moving ${file}` : t`Stop Copying ${file}`;
  const detail = row?.isCanceling ? t`Stopping…`
    : result ? outcome(result)
    : row?.phase === "finalizing" ? t`Finishing…`
    : row?.phase === "discovering" ? t`Preparing…`
    : row?.phase === "renaming" ? t`Renaming…`
    : row ? transferred(row.completedBytes, row.totalBytes) : undefined;
  const canStop = !result && (row?.isQueued || operation === "copy");

  return (
    <Layout role="none" $enter={isNew} testID={`transfer-${id}`}>
      <FileIcon kind={kind === "file" ? undefined : kind} size={40} testID={`item-${id}`} />
      <Content role="none">
        <Details role="none"><Name>{title}</Name></Details>
        {row && (!result || isConfirmed(result)) ? (
          <>
            <Line role="none">
              <Track role="none">
                <ProgressBar label={title} value={result ? 1 : row.fraction} testID={`progress-${id}`} />
              </Track>
              <StopSlot role="none">
                {canStop && (
                  <IconButton
                    label={action}
                    icon={x}
                    size="regular"
                    isRound
                    isDestructive
                    isDisabled={row.isCanceling}
                    testID={`stop-${id}`}
                    onPress={() => onAction(row, "stop")}
                  />
                )}
              </StopSlot>
            </Line>
            <Details role="none">
              <Amount>{detail}</Amount>
              {row.bytesPerSecond !== undefined && <Speed>{formatRate(row.bytesPerSecond)}</Speed>}
            </Details>
          </>
        ) : (
          <>
            <Line role="none">
              <Name role="status">
                {notice?.status === "unstarted" ? t`Not started`
                  : notice?.status === "uncertain" ? t`Result unknown` : detail}
              </Name>
              {row && conflict ? (
                <>
                  <Button size="regular" testID={`skip-${id}`} onPress={() => onAction(row, "skip")}>
                    <Tr>Skip</Tr>
                  </Button>
                  <Button size="regular" isDisabled={!alternative} testID={`keep-${id}`} onPress={() => onAction(row, "keepBoth")}>
                    <Tr>Keep Both</Tr>
                  </Button>
                </>
              ) : (
                <>
                  {row?.phase === "failed" && (
                    <Button size="regular" isDisabled={!canRetry} testID={`retry-${id}`} onPress={() => onAction(row, "retry")}>
                      <Tr>Retry</Tr>
                    </Button>
                  )}
                  <IconButton
                    label={t`Dismiss ${file}`}
                    icon={x}
                    size="regular"
                    isRound
                    testID={`dismiss-${id}`}
                    onPress={() => {
                      if (row) onAction(row, "dismiss");
                      else if (notice) onDismissNotice(notice);
                    }}
                  />
                </>
              )}
            </Line>
            <Details role="none">
              <Amount>
                {alternative ? t`Keep both as ${alternative}`
                  : isStopped ? t`The original file is unchanged.` : t`From ${original}/${file}`}
              </Amount>
              {sizes && <Speed>{compareSizes(sizes.incoming, sizes.existing)}</Speed>}
            </Details>
          </>
        )}
      </Content>
    </Layout>
  );
};
