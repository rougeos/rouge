import { createContext, useCallback, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type FC, type ReactNode } from "react";
import { PASTE_WINDOW_DELAY } from "./pasteDelay.ts";
import { isConfirmed, type QueuedTransfer, type TransferQueue } from "./transferQueue.ts";
import { TransferSidebar } from "./transferSidebar.tsx";
import { notKeptText } from "./transferText.ts";
import { TransferWindow } from "./transferWindow.tsx";
import { useIsTransferWindowDue } from "./useIsTransferWindowDue.ts";
import { useTransferWindow } from "./useTransferWindow.ts";
import { useShowCopied, type ShowCopied } from "./useShowCopied.ts";
import { useTransfers } from "./useTransfers.ts";
import type { FilesWindows } from "./windowState.ts";

//
// Constants.
//

const FINISHED_MS = 3000;
export const TransferFooter = createContext<ReactNode>(undefined);

//
// Props.
//

interface TransfersProps {
  readonly queue: TransferQueue;
  readonly browsers: readonly ReturnType<FilesWindows["open"]>[];
  readonly children: ReactNode;
  readonly onShow: ShowCopied;
}

//
// Component.
//

export const Transfers: FC<TransfersProps> = props => {
  const { queue, browsers, children, onShow } = props;
  const subscribe = useCallback((notify: () => void) => {
    const stops = browsers.map(browser => browser.sidebar.subscribe(notify));
    return () => stops.forEach(stop => stop());
  }, [browsers]);
  const canDock = useSyncExternalStore(subscribe, () =>
    browsers.some(browser => browser.isOpen && !browser.sidebar.get().isCollapsed));
  const { reason, act, clearFinished, dismissNotice, answerQuit } = useTransferWindow(queue, canDock);
  const { transfers, evidence, bytesPerSecond, quit } = useTransfers(queue);
  const { lost, showCopied } = useShowCopied(onShow);
  // Of an earlier run, only a folder left half copied is said (T3072). Nothing is replayed, and the
  // rest stays in the database, unseen, until its notice is designed (T1689).
  const notices = useMemo(() => evidence?.filter(record => record.isCutFolder) ?? [], [evidence]);
  const [isDocked, setDocked] = useState(false);
  const [revision, setRevision] = useState(0);
  const count = transfers.length + notices.length;
  const hasRows = count > 0 && quit?.phase !== "ended";
  const inSidebar = hasRows && canDock && isDocked && !quit;
  const hasBrowser = browsers.some(browser => browser.isOpen);
  const isDue = useIsTransferWindowDue(transfers, hasBrowser, !!quit || notices.length > 0, PASTE_WINDOW_DELAY);
  useLayoutEffect(() => {
    if (!inSidebar) setDocked(false);
  }, [inSidebar]);

  // One deadline per batch. A progress tick, a new transfer or switching
  // between the sidebar and window must not restart another row's pause.
  const deadlines = useRef(new Map<QueuedTransfer, number>());
  useLayoutEffect(() => {
    if (quit?.phase === "ended") return;
    const pending = new Map<QueuedTransfer, number>();
    const now = performance.now();
    let earliest = Infinity;
    // What could not be kept is said once for all: by the last such row, which stays.
    const said = transfers.findLast(row => notKeptText(row.result));
    for (const row of transfers) {
      if (row.conflict && !row.conflict.proposal) act(row, "suggest");
      if (!isConfirmed(row.result) && (row === said || !notKeptText(row.result))) continue;
      const until = deadlines.current.get(row) ?? now + FINISHED_MS;
      pending.set(row, until);
      earliest = Math.min(earliest, until);
    }
    deadlines.current = pending;
    if (!pending.size) return;
    const timer = setTimeout(() => {
      const elapsed = Math.max(earliest, performance.now());
      const ready: QueuedTransfer[] = [];
      for (const [row, until] of pending) {
        if (until <= elapsed) ready.push(row);
      }
      clearFinished(ready);
    }, Math.max(0, Math.ceil(earliest - now)));
    return () => clearTimeout(timer);
  }, [transfers, act, clearFinished, quit]);

  const close = () => {
    if (canDock) {
      setDocked(true);
    } else if (reason !== "work") {
      transfers.filter(row => !isConfirmed(row.result)).forEach(row => act(row, "dismiss"));
      clearFinished(transfers);
    }
    // A native Close consumes its Window. A simultaneous last browser
    // close or new admission may still need a fresh one in this commit.
    setRevision(current => current + 1);
  };

  return (
    <TransferFooter.Provider value={inSidebar ? (
      <TransferSidebar
        transfers={transfers}
        notices={notices}
        bytesPerSecond={bytesPerSecond}
        testID="files-transfers"
        onShow={() => setDocked(false)}
      />
    ) : undefined}>
      {children}
      {hasRows && isDue && !inSidebar && (
        <TransferWindow
          key={revision}
          transfers={transfers}
          notices={notices}
          lost={lost}
          bytesPerSecond={bytesPerSecond}
          quit={quit}
          canClose={!quit && (canDock || reason !== "work")}
          canMinimize={!quit && canDock}
          testID="files-transfer-window"
          onAction={act}
          onDismissNotice={dismissNotice}
          onShow={showCopied}
          onAnswerQuit={answerQuit}
          onClose={close}
        />
      )}
    </TransferFooter.Provider>
  );
};
