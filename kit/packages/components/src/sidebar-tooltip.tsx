// The tooltip of a sidebar's row (`SidebarItem.tooltip`). The rows are no React component's, so as
// CutTextTooltip does, one listener stands for all of them: once the pointer has rested, the row under
// it is worked out from where the list is and how far it is scrolled, its rows being of one height.
// A sidebar with no tooltip has no listener, and nothing here runs.
//
// Where the name is drawn cut, the renderer says so (`cutText`) and the tooltip says the name too.
// The delay, the warm window, the panel and its place are Tooltip's.
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { useEffect, useRef, useState, type ReactNode, type RefObject } from "react";
import { noteTooltipClosed, tooltipDelay } from "./tooltip.tsx";
import { TooltipPanel } from "./tooltipPanel.tsx";

//
// Types.
//

/** What the tooltip has to know of a row. */
export interface SidebarTooltipRow {
  readonly key: string;
  readonly name: string;
  readonly tooltip: string;
  /** How far in the row is nested. */
  readonly indent: number;
  /** How many buttons are at its end. */
  readonly buttons: number;
}

interface Shown extends SidebarTooltipRow {
  readonly isCut: boolean;
}

//
// Constants.
//

// The row's own measures (sidebar.tsx: `Outer`, `Pill`, `IconCell`, `Label` and `Action`).
const PILL_INSET = 10;
const PILL_PADDING = 3;
const NAME_START = PILL_PADDING + 22 + 3;
const BUTTON = 22;
/** How often an open tooltip's row is looked at again: a scroll or a change moves rows under a still
 *  pointer. */
const RECHECK_MS = 200;

//
// Component.
//

export function useSidebarTooltip(options: {
  readonly list: RefObject<HostNode | null>;
  /** What is around the list, as wide as the sidebar: its place in the window is known. */
  readonly holder: RefObject<HostNode | null>;
  /** The rows reach over the pane's margin, and end at the sidebar's edge (`Outer`, `Rows`). */
  readonly hasPaneMargin: boolean;
  /** The row at this place in the list, when it has a tooltip. */
  readonly rowAt: (index: number) => SidebarTooltipRow | undefined;
  readonly rowHeight: number;
  readonly topInset: number;
  /** A menu is open: no tooltip. */
  readonly isOff: boolean;
  /** The sidebar's: a row's element is `${testID}-${key}`. */
  readonly testID: string;
}): {
  readonly move: (at: { readonly x: number; readonly y: number }) => void;
  readonly hoverChange: (isOver: boolean) => void;
  readonly hide: () => void;
  readonly panel: ReactNode;
} {
  const { list, holder, hasPaneMargin, rowAt, rowHeight, topInset, isOff, testID } = options;
  const isRtl = useLocale().direction === "rtl";
  const [shown, setShown] = useState<Shown | undefined>(undefined);
  const open = useRef<Shown | undefined>(undefined);
  const pointer = useRef<{ readonly x: number; readonly y: number }>({ x: 0, y: 0 });
  const rest = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const recheck = useRef<ReturnType<typeof setInterval> | undefined>(undefined);
  // Counts the pointer's rests: an answer to an earlier one is dropped.
  const rests = useRef(0);
  // The timers reach the rows as they are now.
  const rows = useRef(rowAt);
  rows.current = rowAt;

  const hide = () => {
    clearTimeout(rest.current);
    clearInterval(recheck.current);
    rests.current += 1;
    if (open.current) {
      noteTooltipClosed();
      open.current = undefined;
      setShown(undefined);
    }
  };
  /** The row under the pointer that has a tooltip, and where its name starts; nothing over the list's
   *  margins or over one of the row's buttons. */
  const under = () => {
    const box = holder.current ? native.rect(holder.current) : null;
    const scrolled = list.current ? native.scroll(list.current) : null;
    if (!box) {
      return undefined;
    }
    const [left, top, width, height] = box;
    const { x, y } = pointer.current;
    const content = y - top - topInset + (scrolled?.[1] ?? 0);
    const index = Math.floor(content / rowHeight);
    const row = y >= top && y < top + height && content >= 0 ? rows.current(index) : undefined;
    if (!row) {
      return undefined;
    }
    // From the row's start edge, whichever side that is.
    const along = isRtl ? left + width - PILL_INSET - x : x - left - PILL_INSET;
    const length = width - PILL_INSET - (hasPaneMargin ? 0 : PILL_INSET);
    const buttonsEnd = length - PILL_PADDING;
    if (along < 0 || along >= length || (along >= buttonsEnd - row.buttons * BUTTON && along < buttonsEnd)) {
      return undefined;
    }
    const nameAlong = NAME_START + row.indent + 1;
    return {
      row,
      name: [
        isRtl ? left + width - PILL_INSET - nameAlong : left + PILL_INSET + nameAlong,
        y - content + (index + 0.5) * rowHeight,
      ] as const,
    };
  };
  const look = async () => {
    const asked = rests.current;
    const found = under();
    const cut = found && holder.current ? await native.cutText(holder.current, found.name) : undefined;
    if (asked !== rests.current) {
      return;
    }
    if (!found) {
      hide();
      return;
    }
    const next: Shown = { ...found.row, isCut: cut?.text === found.row.name };
    if (!open.current) {
      recheck.current = setInterval(look, RECHECK_MS);
    }
    // The same answer is the same tooltip: nothing is rendered again.
    if (JSON.stringify(open.current) !== JSON.stringify(next)) {
      open.current = next;
      setShown(next);
    }
  };
  const move = (at: { readonly x: number; readonly y: number }) => {
    pointer.current = at;
    if (open.current && under()?.row.key === open.current.key) {
      return;
    }
    hide();
    if (!isOff) {
      rest.current = setTimeout(look, tooltipDelay());
    }
  };

  useEffect(() => () => {
    clearTimeout(rest.current);
    clearInterval(recheck.current);
  }, []);
  useEffect(() => {
    if (isOff) {
      hide();
    }
  }, [isOff]);

  const label: Text | undefined = shown?.isCut ? t`${shown.name}: ${shown.tooltip}` : shown?.tooltip;
  return {
    move,
    hoverChange: isOver => {
      if (!isOver) {
        hide();
      }
    },
    hide,
    panel: shown && label !== undefined && !isOff ? (
      <TooltipPanel
        label={label}
        shortcut={undefined}
        place={{ anchor: `${testID}-${shown.key}`, side: "top", align: "center" }}
        testID={`${testID}-row-tip`}
      />
    ) : undefined,
  };
}
