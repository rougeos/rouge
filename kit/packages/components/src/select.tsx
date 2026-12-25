// A pop-up button (menuList.tsx has how its list behaves, as every menu's).
import { chevronsUpDown } from "@rouge-kit/icons";
import { native } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useRef, useState, type FC } from "react";
import { PressableContext, usePressable } from "./usePressable.ts";
import { Icon } from "./icon.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { useAnchorKey, useHold } from "./menu-hold.ts";
import { MenuList } from "./menuList.tsx";
import type { ForcedState } from "./preview.tsx";
import { controlStyle, labelStyle, useControlSize, useMetrics, type ControlSize } from "./scale.ts";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

export interface SelectOption {
  readonly value: string;
  readonly label: Text;
  readonly isDisabled?: boolean;
}

//
// Constants.
//

/** The list starts 4.5 pt into the surface: its 0.5 pt edge and 4 pt of padding (menuList.tsx,
 *  Surface and Row); rows and group labels are the size's height, a separator 8.5 pt. */
const LIST_PAD = 4.5;
/** From the surface's outer edge to a row's label: the 0.5 pt edge, the row's inset and side padding. */
const LABEL_INSET = 0.5 + 4 + 10;
/** What an overlay keeps from the window's edges (docs/overlays.md). */
const ROOM_MARGIN = 8;

//
// Props.
//

export interface SelectProps {
  /** The accessible name (a visible label is the caller's). */
  readonly label: Text;
  readonly options: (SelectOption | { readonly separator: true } | { readonly group: string })[];
  readonly value?: string;
  readonly defaultValue?: string;
  /** The trigger's size; the list's rows take it too. */
  readonly size?: ControlSize;
  /** A fixed width for the trigger; by default it fits its label. */
  readonly width?: number;
  /** Takes no input, is skipped by Tab, and fades. */
  readonly isDisabled?: boolean;
  /** Previews only: open. */
  readonly isInitiallyOpen?: boolean;
  /** Previews only: paint as pressed, keyboard focused or open (see preview.tsx). */
  readonly forceState?: ForcedState[];
  readonly testID?: string;
  readonly onChange?: (value: string) => void;
}

//
// Style.
//

// The trigger: the base button's fill and state ladder, the chosen label, and a chevron.
const Trigger = tiwi.view`
  relative
  flex
  flex-row
  items-center
  justify-between
  min-w-0
  corner-continuous
  text-primary
  bg-fill-2
  active:bg-fill-4
  open:bg-fill-4
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled
`;

const Value = tiwi.text`
  truncate
`;

const Chevron = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  text-secondary
`;

// Where the list goes when it opens (a zero-size point the overlay is placed against): the chosen
// row's label over the trigger's label. It is there only while the list is open: another choice
// moves the row it stands for, and a list that is leaving stays where it was once its point is gone.
const Point = tiwi.view`
  absolute
  size-0
`;

//
// Component.
//

/**
 * A pop-up button: the chosen value, and a list that opens over it, as AppKit's does. The chosen
 * row lies over the trigger, its label exactly where the trigger's is, and the list goes on above
 * and below it; its rows are the trigger's size and text. Where the window has no room above or
 * below, the list shifts to stay inside it, and the chosen row is then no longer over the trigger
 * (AppKit moves a pop-up menu onto the screen the same way; it also scrolls a list taller than
 * the screen, which ours cannot yet: docs/overlays.md).
 */
export const Select: FC<SelectProps> = props => {
  const { label, options, value, defaultValue, size: sizeGiven, width, isDisabled, isInitiallyOpen, forceState, testID, onChange } = props;
  const size = useControlSize(sizeGiven);
  const m = useMetrics(size);
  const [own, setOwn] = useState(defaultValue ?? value ?? "");
  const current = value ?? own;
  const [open, setOpen] = useState<{ width: number; y?: number } | undefined>(isInitiallyOpen ? { width: width ?? 0 } : undefined);
  const key = useAnchorKey(testID);
  const ref = useRef<any>(null);
  const items = options.filter((o): o is SelectOption => "value" in o);
  const chosen = items.find((o) => o.value === current);

  // Opening needs the trigger's width (the list is at least as wide), read before the list is
  // drawn so its first frame is the right size (D70).
  const show = () => {
    const r = ref.current ? native.rect(ref.current) : null;
    setOpen({ width: r ? r[2] : width ?? 0, y: r?.[1] });
  };
  const hold = useHold(ref, { open: () => show(), close: () => setOpen(undefined) });
  const pick = (v: string) => {
    setOpen(undefined);
    if (value === undefined) setOwn(v);
    onChange?.(v);
  };

  // The chosen row's centre on the trigger's centre (rows are the trigger's height), its label on
  // the trigger's label. Counts the rows above, separators and group labels included.
  let above = 0;
  for (const o of options) {
    if ("value" in o && o.value === current) break;
    above += "separator" in o ? 8.5 : m.height;
  }
  const at = { abs: [m.pad - LABEL_INSET, -(LIST_PAD + above)] };
  // A list longer than its room starts at the room's top, scrolled so that the chosen row is still
  // over the trigger, and clear of the strip there. One that fits takes no scroll, whatever is
  // asked (the core holds the offset to what there is to scroll).
  const top = ROOM_MARGIN + LIST_PAD;
  const scrolled = open?.y === undefined ? undefined : Math.max(0, top + above - Math.max(open.y, top + m.height));
  const host = usePressable({
    label, isDisabled, forceState, testID, popup: "listbox", isOpen: !!open,
    onPress: () => { if (!hold.isOurs()) show(); }, onTrack: hold.onTrack,
  });

  return (
    <>
      <Trigger
        ref={ref}
        measure
        style={{ ...controlStyle(m), ...(width ? { w: width } : {}) }}
        {...host}
        testID={key}
      >
        <PressableContext.Provider value={undefined}>
          <Value style={labelStyle(m)}>{chosen?.label ?? ""}</Value>
        </PressableContext.Provider>
        <Chevron><Icon icon={chevronsUpDown} size={m.icon} stroke={1.75} /></Chevron>
        {open ? <Point style={at} testID={`${key}-at`} role="none" /> : undefined}
      </Trigger>
      {open ? (
        <MenuList
          label={label}
          entries={options as MenuEntry[]}
          role="listbox"
          control={key}
          overlay={{ anchor: `${key}-at`, side: "end", align: "start", gap: 0, modal: !hold.isHeld, restore: false }}
          initial={current || undefined}
          selected={current}
          initialScroll={scrolled}
          minWidth={open.width + 2 * (LABEL_INSET - m.pad)}
          size={size}
          openedAt={hold.openedAt}
          drive={hold.drive}
          testID={`${key}-list`}
          onPick={pick}
          onClose={() => setOpen(undefined)}
        />
      ) : undefined}
    </>
  );
};
