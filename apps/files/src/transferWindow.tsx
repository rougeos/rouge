import { useLayoutEffect, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import {
  barMetrics, Button, Column, CutTextTooltip, Row, TITLE_BAR_HEIGHT, ToolbarSpace, useMetrics, WindowFrame,
} from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { bringForward, VirtualList, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FILES_KEYMAP, FILES_MENUS } from "./commands.ts";
import type { QueuedTransfer, QueueSnapshot } from "./transferQueue.ts";
import { TransferRow } from "./transferRow.tsx";
import { formatRate, notKeptText, transferCount, transferTitle } from "./transferText.ts";
import type { TransferEvidence } from "./useTransfers.ts";
import type { TransferAction, QuitChoice } from "./useTransferWindow.ts";

//
// Constants.
//

const WIDTH = 428;
const WINDOW_ID = "transfers";
const MAX_ROWS = 6;
// A row and the space under it.
const ROW_HEIGHT = 72;
// Above this many rows, only those on screen are drawn: a paste of thousands of files has one each.
const DRAWN_ROWS = 50;

//
// Props.
//

interface TransferWindowProps {
  readonly transfers: readonly QueuedTransfer[];
  readonly notices: readonly TransferEvidence[];
  /** Rows whose folder Show in Files did not find. */
  readonly lost: ReadonlySet<string>;
  readonly bytesPerSecond: number | undefined;
  readonly quit: QueueSnapshot["quit"];
  readonly canClose: boolean;
  readonly canMinimize: boolean;
  readonly testID: string;
  readonly onAction: (transfer: QueuedTransfer, action: TransferAction) => void;
  readonly onDismissNotice: (notice: TransferEvidence) => void;
  readonly onShow: (transfer: QueuedTransfer | TransferEvidence) => void;
  readonly onAnswerQuit: (shown: NonNullable<QueueSnapshot["quit"]>, choice: QuitChoice) => void;
  readonly onClose: () => void;
}

//
// Style.
//

const CutNames = tiwi(CutTextTooltip)`
  grow
  min-h-0
`;

const Scroll = tiwi.scroll`
  grow
  min-h-0
`;

const Seen = tiwi(VirtualList<QueuedTransfer | TransferEvidence>)`
  grow
  min-h-0
`;

const Slot = tiwi(Column)`
  px-4
`;

const Body = tiwi(Column)`
  px-4
  pb-3
  gap-3
`;

const Question = tiwi(Row)`
  shrink-0
  items-center
  justify-end
  px-4
  gap-2
  h-10
`;

const rowID = (row: QueuedTransfer | TransferEvidence) => "request" in row ? row.request.id : row.id;

//
// Component.
//

export const TransferWindow: FC<TransferWindowProps> = props => {
  const { transfers, notices, bytesPerSecond, quit, canClose, canMinimize, testID, onAction, onDismissNotice, onShow, onAnswerQuit, onClose, lost } = props;
  const registry = useCommandRegistry(FILES_KEYMAP, FILES_MENUS);
  const wasMinimizable = useRef(canMinimize);
  useLayoutEffect(() => {
    // Closing the last browser must also restore an already minimized group.
    if (wasMinimizable.current && !canMinimize) bringForward(WINDOW_ID);
    wasMinimizable.current = canMinimize;
  }, [canMinimize]);

  const rows = [...transfers, ...notices];
  const notKeptRow = transfers.findLast(row => notKeptText(row.result));
  const [initialIds] = useState(() => new Set(rows.map(rowID)));
  const count = rows.length;
  const jobs = transferCount(count);
  const speed = bytesPerSecond === undefined ? undefined : formatRate(bytesPerSecond);
  const title = count === 1 ? transferTitle(rows[0]) : speed ? t`${jobs} · ${speed}` : jobs;
  const controls = barMetrics(useMetrics("small").height);
  const bar = count === 1 ? controls.height : TITLE_BAR_HEIGHT.regular;
  const hasQuestion = quit?.phase === "question" || quit?.phase === "finish";
  const height = bar + Math.min(count, MAX_ROWS) * (18 + 24 + 18 + 12) + (hasQuestion ? 40 : 0);

  const draw = (transfer: QueuedTransfer | TransferEvidence, isNew: boolean) => (
    <TransferRow
      key={rowID(transfer)}
      transfer={transfer}
      isNew={isNew}
      canRetry={!quit}
      isLost={lost.has(rowID(transfer))}
      isNotKeptSaid={transfer === notKeptRow}
      onAction={onAction}
      onDismissNotice={onDismissNotice}
      onShow={onShow}
    />
  );

  return (
    <Window
      id={WINDOW_ID}
      title={title}
      size={{ width: WIDTH, height }}
      shouldAnimateResize
      minSize={{ width: WIDTH, height: bar + 72 + (hasQuestion ? 40 : 0) }}
      isRestorable={false}
      isClosable={canClose}
      isMinimizable={canMinimize}
      onClose={onClose}
    >
      <CommandWindow registry={registry}>
        <WindowFrame
          title={title}
          isAppWindow
          toolbar={count === 1 ? <ToolbarSpace /> : undefined}
          toolbarSize="small"
          layout="unified"
          testID={testID}
        >
          {hasQuestion && (
            <Question role="none">
              <Button size="regular" testID="cancel-quit" onPress={() => onAnswerQuit(quit, "cancel")}>
                {quit.phase === "question" ? <Tr>Cancel</Tr> : <Tr>Cancel Finish</Tr>}
              </Button>
              {quit.phase === "question" && (
                <>
                  <Button size="regular" isDestructive testID="stop-quit" onPress={() => onAnswerQuit(quit, "stop")}>
                    <Tr>Stop and Quit</Tr>
                  </Button>
                  <Button size="regular" testID="finish-quit" onPress={() => onAnswerQuit(quit, "finish")}>
                    <Tr>Finish and Quit</Tr>
                  </Button>
                </>
              )}
            </Question>
          )}
          <CutNames isEnabled testID={`${testID}-names`}>
            {rows.length > DRAWN_ROWS ? (
              <Seen
                testID={`${testID}-scroll`}
                items={rows}
                rowHeight={ROW_HEIGHT}
                getKey={rowID}
                renderRow={transfer => <Slot role="none">{draw(transfer, false)}</Slot>}
              />
            ) : (
              <Scroll testID={`${testID}-scroll`}>
                <Body role="none">
                  {rows.map(transfer => draw(transfer, !initialIds.has(rowID(transfer))))}
                </Body>
              </Scroll>
            )}
          </CutNames>
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};
