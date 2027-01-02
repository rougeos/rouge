import type { FC } from "react";
import { Button, Column, FileIcon, FolderIcon, IconButton, ProgressBar, Row } from "@rouge-kit/components";
import { folderSearch, x } from "@rouge-kit/icons";
import { select, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isNameKey } from "./byteNames.ts";
import { fileKind } from "./fileIcon.ts";
import type { TransferAction } from "./useTransferWindow.ts";
import type { TransferEvidence } from "./useTransfers.ts";
import { isConfirmed, type QueuedTransfer } from "./transferQueue.ts";
import { activeTransferTitle, copiedItems, displayName, formatRate, location, missingText, moreMissingText, notKeptText, outcome, transferred, transferTitle } from "./transferText.ts";

//
// Props.
//

interface TransferRowProps {
  readonly transfer: QueuedTransfer | TransferEvidence;
  readonly isNew: boolean;
  readonly canRetry: boolean;
  /** Show in Files was pressed and the folder this copy made was not found. */
  readonly isLost: boolean;
  /** This row says what could not be kept: one row says it for a whole paste. */
  readonly isNotKeptSaid: boolean;
  readonly onAction: (transfer: QueuedTransfer, action: TransferAction) => void;
  readonly onDismissNotice: (notice: TransferEvidence) => void;
  readonly onShow: (transfer: QueuedTransfer | TransferEvidence) => void;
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

  ${{
    failed: `text-danger`,
  }}
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const Track = tiwi(Column)`
  flex-1
`;

// A row that has ended or asks something: its text, then its buttons in a column of their own.
const Ended = tiwi(Row)`
  items-start
  gap-2
`;

const Texts = tiwi(Column)`
  flex-1
  min-w-0
`;

const Below = tiwi(Row)`
  items-center
  h-[18px]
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
  truncate-fade
  text-secondary-material
  text-xs

  ${{
    proposal: "truncate-middle",
    // A long path loses its middle, and the name and the count stay.
    missing: "truncate-middle",
  }}
`;

const More = tiwi.text`
  shrink-0
  ms-2
  text-secondary-material
  text-xs
`;

const Speed = tiwi.text`
  text-xs
  text-primary
  font-medium
  shrink-0
`;

// Show the root only when a child called Home would be ambiguous.
// A focused button always describes both full paths.
function conflictFolder(folder: string) {
  const home = t.string`Files`;
  const path = location(folder);
  const full = folder.startsWith("/") ? path : folder ? `${home}/${path}` : home;
  return { full, short: path === home || path.startsWith(`${home}/`) ? full : path };
}

// Let Kit isolate a right-to-left stem separately so the new number
// and extension stay together. Only the displayed proposal is split.
function keepBothLabel(alternative: string) {
  const suffix = / [0-9]+(?:\.[^.]*)?$/u.exec(alternative)?.[0] ?? "";
  const stem = alternative.slice(0, alternative.length - suffix.length);
  return t`Keep both as ${stem}${suffix}`;
}

function conflictText(row: QueuedTransfer, file: string, alternative: string | undefined) {
  const { operation } = row;
  const from = conflictFolder(row.source);
  const to = conflictFolder(row.destination);
  const target = displayName(row.targetName);
  const source = `${from.short}/${file}`;
  const original = `${from.full}/${file}`;
  const existing = `${to.full}/${target}`;
  const proposed = alternative && `${to.full}/${alternative}`;
  const destination = `${to.short}/${target}`;
  return {
    title: activeTransferTitle(operation, source, to.short),
    status: t`${destination} already exists`,
    skip: t`Skip ${select(operation, { move: "moving", other: "copying" })} ${original} to ${existing}`,
    keep: proposed && t`${select(operation, { move: "Move", other: "Copy" })} ${original} to ${proposed}`,
  };
}

//
// Component.
//

export const TransferRow: FC<TransferRowProps> = props => {
  const { transfer, isNew, canRetry, isLost, isNotKeptSaid, onAction, onDismissNotice, onShow } = props;
  const notice = "request" in transfer ? transfer : undefined;
  const row = "request" in transfer ? undefined : transfer;
  const { id, name, source, operation } = "request" in transfer ? transfer.request : transfer;
  const { result } = transfer;
  const title = transferTitle(transfer);
  const kind = isNameKey(name) ? fileKind(name) : "file";
  const file = displayName(name);
  const conflict = row?.conflict;
  const alternative = conflict?.proposal && displayName(conflict.proposal.key);
  const choice = row && conflict && conflictText(row, file, alternative);
  const isStopped = result?.kind === "canceled" && !result.isSkipped;
  const missing = missingText(result) ?? (isNotKeptSaid ? notKeptText(result) : undefined);
  const more = moreMissingText(result);
  // Red where something is not there that should be. A stop that the person asked for is not that.
  const isFailed = row?.phase === "failed" || !!result?.folder?.failures;
  const original = location(source);
  const shown = "request" in transfer ? transfer.request : transfer;
  const isFolder = !!result?.folder || !!shown.isFolder;
  const unchanged = !isFolder ? t`The original file is unchanged.`
    : result?.folder ? t`The original folder is unchanged.` : t`Nothing was copied.`;
  const action = operation === "move" ? t`Stop Moving ${file}` : t`Stop Copying ${file}`;
  const detail = row?.isCanceling ? t`Stopping…`
    : result ? outcome(result, operation)
    : row?.phase === "finalizing" ? t`Finishing…`
    : row?.phase === "discovering" ? t`Preparing…`
    : row?.phase === "renaming" ? t`Renaming…`
    : row?.byItems && row.items ? copiedItems(row.items.copied, row.items.total)
    : row ? transferred(row.completedBytes, row.totalBytes) : undefined;
  const canStop = !result && (row?.isQueued || operation === "copy");

  return (
    <Layout role="none" $enter={isNew} testID={`transfer-${id}`}>
      {isFolder ? <FolderIcon size={40} testID={`item-${id}`} />
        : <FileIcon kind={kind === "file" ? undefined : kind} size={40} testID={`item-${id}`} />}
      <Content role="none">
        <Details role="none"><Name>{choice?.title ?? title}</Name></Details>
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
          <Ended role="none">
            <Texts role="none">
              <Line role="none">
                <Name $failed={isFailed} role="status" aria-description={choice?.title}>
                  {notice?.status === "unstarted" ? t`Not started`
                    : notice?.status === "uncertain" && !result ? t`Result unknown` : choice?.status ?? detail}
                </Name>
              </Line>
              <Below role="none">
                <Amount $proposal={!!alternative} $missing={!!result?.folder?.missing.length} role={isLost ? "status" : undefined}>
                  {alternative ? keepBothLabel(alternative)
                    : isLost ? t`The copied folder couldn’t be located.`
                      : missing ?? (!isStopped ? t`From ${original}/${file}` : unchanged)}
                </Amount>
                {more && !alternative && !isLost && <More>{more}</More>}
              </Below>
              {result?.folder?.isNotKept && (
                <Below role="none">
                  <Amount><Tr>Not all permissions and details were kept</Tr></Amount>
                </Below>
              )}
            </Texts>
            <Line role="none">
              {row && choice ? (
                <>
                  <Button size="regular" description={choice.skip} testID={`skip-${id}`} onPress={() => onAction(row, "skip")}>
                    <Tr>Skip</Tr>
                  </Button>
                  <Button
                    size="regular"
                    description={choice.keep}
                    isDisabled={!alternative}
                    testID={`keep-${id}`}
                    onPress={() => onAction(row, "keepBoth")}
                  >
                    <Tr>Keep Both</Tr>
                  </Button>
                </>
              ) : (
                <>
                  {/* What there is of a folder that is not whole is there to be seen (D549). A symbol, not
                      the words: the counts beside it must be read whole. */}
                  {result?.folder && result.kind !== "copied" && (
                    <IconButton
                      label={t`Show in Files`}
                      icon={folderSearch}
                      size="regular"
                      isRound
                      testID={`show-${id}`}
                      onPress={() => onShow(transfer)}
                    />
                  )}
                  {/* A folder that was made stays: it is not copied over again. */}
                  {row?.phase === "failed" && !result?.folder && (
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
          </Ended>
        )}
      </Content>
    </Layout>
  );
};
