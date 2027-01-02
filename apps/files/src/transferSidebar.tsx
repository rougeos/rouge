import type { FC } from "react";
import { Icon, Pressable, ProgressBar, Row } from "@rouge-kit/components";
import { chevronUp } from "@rouge-kit/icons";
import { currentLanguage, languageTag, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { TransferEvidence } from "./useTransfers.ts";
import { isConfirmed, type QueuedTransfer } from "./transferQueue.ts";
import { displayName, formatRate, briefOutcome, notKeptText, transferCount } from "./transferText.ts";

//
// Constants.
//

const percent = new Intl.NumberFormat(languageTag(currentLanguage()), { style: "percent", roundingMode: "floor" });

//
// Props.
//

interface TransferSidebarProps {
  readonly transfers: readonly QueuedTransfer[];
  readonly notices: readonly TransferEvidence[];
  readonly bytesPerSecond: number | undefined;
  readonly testID: string;
  readonly onShow: () => void;
}

//
// Style.
//

const Dock = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  shrink-0
  gap-2
  ms-2.5
  mb-2.5
  p-2
  rounded-lg
  corner-continuous
  active:bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Line = tiwi(Row)`
  items-center
  gap-1
`;

const Name = tiwi.text`
  flex-1
  min-w-0
  truncate-middle
  text-xs
  text-primary
  font-medium
`;

const StoppedSpace = tiwi.view`
  h-1.5
`;

const Amount = tiwi.text`
  flex-1
  min-w-0
  truncate-fade
  text-secondary-material
  text-xs
`;

const Rate = tiwi.text`
  shrink-0
  text-primary
  text-xs
`;

//
// Component.
//

export const TransferSidebar: FC<TransferSidebarProps> = props => {
  const { transfers, notices, bytesPerSecond, testID, onShow } = props;
  const count = transfers.length + notices.length;
  const single = count === 1 ? transfers[0] : undefined;
  const name = single ? displayName(single.targetName) : undefined;
  const title = !single || !name ? transferCount(count) : single.result ? name
    : single.operation === "copy" ? t`Copying ${name}` : t`Moving ${name}`;
  const needsReview = notices.length > 0 || transfers.some(row => row.result && !isConfirmed(row.result));
  const isDone = transfers.every(row => row.result);
  const copies = transfers.filter(row => row.operation === "copy" && (!row.result || isConfirmed(row.result)));
  const written = copies.reduce((sum, row) => sum + row.completedBytes, 0);
  const total = copies.reduce((sum, row) => sum + (row.totalBytes ?? 0), 0);
  const isPreparing = transfers.some(row => row.phase === "discovering");
  // A copy by items has no bytes to add to the others': alone it shows its own bar, among others none.
  const isByItems = copies.some(row => row.byItems && !row.result);
  const share = isByItems ? single?.fraction : written < total ? written / total : undefined;
  const isDeterminate = !isPreparing && share !== undefined
    && (isByItems || copies.every(row => row.totalBytes !== undefined));
  const text = single?.isCanceling ? t`Stopping…`
    // "Finished" alone would pass over what was not kept, and the sentence does not fit here.
    : single?.result && !notKeptText(single.result) ? briefOutcome(single.result, single.operation)
    : needsReview ? t`Review transfers`
    : isDone ? t`Finished` : isDeterminate ? percent.format(share)
    : isPreparing ? t`Preparing…` : single?.phase === "renaming" ? t`Renaming…`
    : transfers.some(row => row.phase === "copying") ? t`Copying…` : t`Finishing…`;
  return (
    <Dock label={t`Show Transfers`} description={title} testID={`${testID}-show`} onPress={onShow}>
      <Line role="none">
        <Name>{title}</Name>
        <Icon icon={chevronUp} size={20} />
      </Line>
      {isDone && needsReview ? <StoppedSpace role="none" /> : (
        <ProgressBar label={title} value={isDone ? 1 : isDeterminate ? share : undefined} testID={`${testID}-progress`} />
      )}
      <Line role="none">
        <Amount>{text}</Amount>
        {bytesPerSecond !== undefined && <Rate>{formatRate(bytesPerSecond)}</Rate>}
      </Line>
    </Dock>
  );
};
