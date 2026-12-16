// Menus, context menus and selects: one list-like popup in the window's overlay layer
// (components.md, sections 10 to 12; docs/overlays.md).
//
// The popup appears complete and in place in the frame after the press that opens it, and is
// gone in the frame after it closes (D70): no motion. Items highlight under the pointer and with
// the keyboard (the one list-like place where the pointer changes anything); keys as on the Mac:
// Up and Down move, Home and End jump, typing a label's first letters moves to it, Return and
// Space choose, Escape, Tab and a press outside close. Focus goes into the popup when it opens
// and back to the trigger when it closes.
import { useId, useRef, useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type KeyDownEvent, type OverlaySpec } from "@rouge-kit/react";
import { check, chevronDown, chevronsUpDown, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext } from "./Icon.tsx";
import { pressable, type PressableProps } from "./Button.tsx";
import { useForced, useInPreview } from "./preview.tsx";
import { useMetrics, controlStyle, labelStyle, type ControlSize } from "./scale.ts";
import { formatShortcut } from "./shortcut-notation.ts";

/** One line of a menu: an item, a separator or a group's label. */
export type MenuEntry =
  | { value: string; label: string; icon?: IconData; shortcut?: string; disabled?: boolean; checked?: boolean; destructive?: boolean }
  | { separator: true }
  | { group: string };

type Item = Extract<MenuEntry, { value: string }>;
const isItem = (e: MenuEntry): e is Item => "value" in e;

// ---------------------------------------------------------------- the popup surface

// frosted-2 over the popup blur, a hairline, radius 12, the soft short shadow (the Shadows
// entry's candidate C), 4 pt above and below the rows.
const Surface = tiwi.view`
  flex flex-col py-1 min-w-40 rounded-xl corner-continuous bg-frosted-2 backdrop-blur-popup
  border-hairline border-line-1 dark:border-line-2
  shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]
`;
// Rows of 28 pt, inset 4 pt from the surface, 10 pt sides; radius 8 (the surface's 12 less the
// 4 pt inset, so the corners are concentric; ours, the design file says 10).
const Row = tiwi.view`
  flex flex-row items-center h-7 mx-1 ps-2.5 pe-2.5 rounded-lg corner-continuous text-primary
  highlighted:bg-fill-2 disabled:opacity-disabled
  ${{ tone: { normal: "", danger: "text-danger" } }}
`;
// The label keeps its own width; the spacer after it takes what is left (a growing label would
// count for nothing in the popup's width, which is its rows' widest).
const Label = tiwi.text`shrink-0`;
const Spacer = tiwi.view`grow`;
const Shortcut = tiwi.text`ms-8 shrink-0 text-secondary`;
const Slot = tiwi.view`flex items-center justify-center size-3.5 shrink-0 ${{ at: { lead: "me-2", trail: "ms-3 text-secondary" } }}`;
const Separator = tiwi.view`h-[0.5px] mx-3.5 my-1 bg-line-1`;
const GroupLabel = tiwi.text`ps-3.5 pe-3.5 pt-1.5 pb-1 text-tertiary`;

const TYPEAHEAD_MS = 1000;

interface ListProps {
  entries: MenuEntry[];
  /** The popup's accessible name. */
  label: string;
  role: "menu" | "listbox";
  overlay: OverlaySpec;
  /** The item highlighted when it opens. */
  initial?: string | null;
  /** A list box's chosen value: its row shows the check. */
  selected?: string;
  minWidth?: number;
  onPick: (value: string) => void;
  onClose: () => void;
  testID?: string;
}

/** The popup: a modal overlay with the rows, the highlight and the keys. */
function MenuList({ entries, label, role, overlay, initial, selected, minWidth, onPick, onClose, testID }: ListProps) {
  const items = entries.filter(isItem);
  const enabled = items.filter((i) => !i.disabled);
  const [hi, setHi] = useState<string | null>(initial ?? null);
  const typed = useRef({ text: "", at: 0 });
  const icons = items.some((i) => i.icon);
  const checks = role === "listbox" || items.some((i) => i.checked !== undefined);
  const preview = useInPreview();

  const move = (by: number) => {
    if (!enabled.length) return;
    const at = enabled.findIndex((i) => i.value === hi);
    const next = at < 0 ? (by > 0 ? 0 : enabled.length - 1) : Math.min(enabled.length - 1, Math.max(0, at + by));
    setHi(enabled[next].value);
  };
  const onKey = (e: KeyDownEvent) => {
    switch (e.key) {
      case "ArrowDown": return move(1);
      case "ArrowUp": return move(-1);
      case "Home": return enabled.length && setHi(enabled[0].value);
      case "End": return enabled.length && setHi(enabled[enabled.length - 1].value);
      case "Enter":
      case " ":
        if (hi && enabled.some((i) => i.value === hi)) onPick(hi);
        else onClose();
        return;
      case "Escape":
      case "Tab":
        return onClose();
    }
    // Typing selects: the next enabled item whose label starts with what was typed within a second.
    const now = Date.now();
    const t = typed.current;
    t.text = now - t.at < TYPEAHEAD_MS ? t.text + e.key.toLowerCase() : e.key.toLowerCase();
    t.at = now;
    const at = enabled.findIndex((i) => i.value === hi);
    const order = [...enabled.slice(at + (t.text.length === 1 ? 1 : 0)), ...enabled.slice(0, at + (t.text.length === 1 ? 1 : 0))];
    const found = order.find((i) => i.label.toLowerCase().startsWith(t.text));
    if (found) setHi(found.value);
  };

  return (
    <Surface overlay={preview ? { ...overlay, modal: false } : overlay} onDismiss={onClose} role={role} aria-label={label} testID={testID} style={minWidth ? { min_w: minWidth } : undefined}>
      <view focusable keys={["ArrowDown", "ArrowUp", "Home", "End", "Enter", " ", "Escape", "Tab", "*"]} onKeyDown={onKey} className="flex flex-col">
        <IconContext.Provider value={{ size: 14, stroke: 1.75 }}>
          {entries.map((e, k) => {
            if ("separator" in e) return <Separator key={`s${k}`} role="separator" />;
            if ("group" in e) return <GroupLabel key={`g${k}`} role="none">{e.group}</GroupLabel>;
            const on = role === "listbox" ? e.value === selected : !!e.checked;
            return (
              <Row
                key={e.value}
                $tone={e.destructive ? "danger" : "normal"}
                role={role === "menu" ? "menuitem" : "option"}
                aria-label={e.label}
                aria-selected={role === "listbox" ? on : undefined}
                aria-checked={role === "menu" && e.checked !== undefined ? on : undefined}
                highlighted={hi === e.value && !e.disabled}
                disabled={e.disabled}
                focusable={false}
                onHoverChange={(over: boolean) => {
                  if (over && !e.disabled) setHi(e.value);
                  else if (!over) setHi((h) => (h === e.value ? null : h));
                }}
                onPress={e.disabled ? undefined : () => onPick(e.value)}
                testID={testID && `${testID}-${e.value}`}
              >
                {icons ? <Slot $at="lead">{e.icon ? <Icon icon={e.icon} /> : null}</Slot> : null}
                <Label>{e.label}</Label>
                <Spacer />
                {e.shortcut ? <Shortcut>{formatShortcut(e.shortcut)}</Shortcut> : null}
                {checks ? <Slot $at="trail">{on ? <Icon icon={check} /> : null}</Slot> : null}
              </Row>
            );
          })}
        </IconContext.Provider>
      </view>
    </Surface>
  );
}

/** A stable key for an element an overlay is placed against: the caller's test id, or ours. */
function useAnchorKey(testID?: string) {
  const id = useId();
  return testID ?? `kit-anchor${id.replace(/[^a-zA-Z0-9]/g, "")}`;
}

// ---------------------------------------------------------------- Menu

export interface MenuProps {
  /** The trigger: given the props that open the menu, it renders a button with them. */
  trigger: (props: { onPress: () => void; open: boolean; popup: "menu"; testID: string }) => ReactNode;
  entries: MenuEntry[];
  /** The popup's accessible name (usually the trigger's). */
  label: string;
  onAction: (value: string) => void;
  /** Along the trigger's bottom edge: its start (default), centre or end. */
  align?: "start" | "center" | "end";
  /** Previews only: open. */
  defaultOpen?: boolean;
  testID?: string;
}

/** A button that opens a menu of actions below it. */
export function Menu({ trigger, entries, label, onAction, align = "start", defaultOpen, testID }: MenuProps) {
  const [open, setOpen] = useState(!!defaultOpen);
  const key = useAnchorKey(testID);
  return (
    <>
      {trigger({ onPress: () => setOpen(true), open, popup: "menu", testID: key })}
      {open ? (
        <MenuList
          entries={entries}
          label={label}
          role="menu"
          overlay={{ anchor: key, side: "bottom", align, gap: 2, modal: true, fit: true }}
          onPick={(v) => { setOpen(false); onAction(v); }}
          onClose={() => setOpen(false)}
          testID={`${key}-menu`}
        />
      ) : null}
    </>
  );
}

// ---------------------------------------------------------------- ContextMenu

export interface ContextMenuProps {
  entries: MenuEntry[];
  label: string;
  onAction: (value: string) => void;
  children: ReactNode;
  /** Previews only: open at this point in the window. */
  defaultAt?: [number, number];
  testID?: string;
}

/** A menu that opens at the pointer on a secondary press (right-click, Control-click) over its children. */
export function ContextMenu({ entries, label, onAction, children, defaultAt, testID }: ContextMenuProps) {
  const [at, setAt] = useState<[number, number] | null>(defaultAt ?? null);
  return (
    <view className="flex flex-col" onContextMenu={(p: { x: number; y: number }) => setAt([p.x, p.y])} testID={testID}>
      {children}
      {at ? (
        <MenuList
          entries={entries}
          label={label}
          role="menu"
          overlay={{ at, side: "end", align: "start", gap: 0, modal: true, restore: false }}
          onPick={(v) => { setAt(null); onAction(v); }}
          onClose={() => setAt(null)}
          testID={testID && `${testID}-menu`}
        />
      ) : null}
    </view>
  );
}

// ---------------------------------------------------------------- Select

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
}

export interface SelectProps extends Omit<PressableProps, "onPress" | "popup" | "isDefault" | "isCancel"> {
  /** The accessible name (a visible label is the caller's). */
  label: string;
  options: (SelectOption | { separator: true } | { group: string })[];
  value?: string;
  defaultValue?: string;
  onChange?: (value: string) => void;
  /** Where the list opens: below the trigger (default), or over it with the chosen item where
   *  the trigger's label is, as macOS's pop-up button does. Both are shown in the canvas for the
   *  owner to choose. */
  placement?: "below" | "over";
  size?: ControlSize;
  /** A fixed width for the trigger; by default it fits its label. */
  width?: number;
  /** Previews only: open. */
  defaultOpen?: boolean;
}

// The trigger: the base button's fill and state ladder, the chosen label, and a chevron.
const Trigger = tiwi.view`
  relative flex flex-row items-center justify-between min-w-0 corner-continuous
  text-primary bg-fill-2 active:bg-fill-4 open:bg-fill-4
  focus-visible:ring-2 ring-focus-ring disabled:opacity-disabled
`;
const Value = tiwi.text`truncate`;
const Chevron = tiwi.view`flex items-center justify-center shrink-0 text-secondary`;
// Where the list goes when it opens over the trigger (a zero-size point the overlay is placed
// against): the chosen row's label over the trigger's label.
const Point = tiwi.view`absolute size-0`;

/** Rows are 28 pt and the list starts 4.5 pt into the surface: its 0.5 pt edge and 4 pt of
 *  padding (Surface, Row above). */
const ROW = 28;
const LIST_PAD = 4.5;
/** From the surface's outer edge to a row's label: the 0.5 pt edge, the row's inset and side padding. */
const LABEL_INSET = 0.5 + 4 + 10;

export function Select({ label, options, value, defaultValue, onChange, placement = "below", size = "regular", width, defaultOpen, ...p }: SelectProps) {
  const forced = useForced(p.forceState);
  const m = useMetrics(size);
  const [own, setOwn] = useState(defaultValue ?? value ?? "");
  const current = value ?? own;
  const [open, setOpen] = useState<{ width: number } | null>(defaultOpen ? { width: width ?? 0 } : null);
  const key = useAnchorKey(p.testID);
  const ref = useRef<any>(null);
  const items = options.filter((o): o is SelectOption => "value" in o);
  const chosen = items.find((o) => o.value === current);

  // Opening needs the trigger's width (the list is at least as wide), read before the list is
  // drawn so its first frame is the right size (D70).
  const show = async () => {
    const r = ref.current ? await native.rect(ref.current) : null;
    setOpen({ width: r ? r[2] : width ?? 0 });
  };
  const pick = (v: string) => {
    setOpen(null);
    if (value === undefined) setOwn(v);
    onChange?.(v);
  };

  // Over the trigger: the chosen row's centre on the trigger's centre, its label on the
  // trigger's label. The index counts the rows above, separators and group labels included.
  let above = 0;
  for (const o of options) {
    if ("value" in o && o.value === current) break;
    above += "separator" in o ? 8.5 : "group" in o ? 28 : ROW;
  }
  const over = placement === "over";
  const at = { abs: [m.pad - LABEL_INSET, (m.height - ROW) / 2 - (LIST_PAD + above)] };

  return (
    <>
      <Trigger
        ref={ref}
        style={{ ...controlStyle(m), ...(width ? { w: width } : {}) }}
        {...pressable({ ...p, label, popup: "listbox", open: !!open || forced.open, onPress: show }, forced)}
        testID={key}
      >
        <Value style={labelStyle(m)}>{chosen?.label ?? ""}</Value>
        <Chevron><Icon icon={over ? chevronsUpDown : chevronDown} size={m.icon} stroke={1.75} /></Chevron>
        {over ? <Point style={at} testID={`${key}-at`} role="none" /> : null}
      </Trigger>
      {open ? (
        <MenuList
          entries={options as MenuEntry[]}
          label={label}
          role="listbox"
          selected={current}
          initial={current || null}
          minWidth={over ? open.width + 2 * (LABEL_INSET - m.pad) : open.width}
          overlay={over
            ? { anchor: `${key}-at`, side: "end", align: "start", gap: 0, modal: true, restore: false }
            : { anchor: key, side: "bottom", align: "start", gap: 2, modal: true, fit: true }}
          onPick={pick}
          onClose={() => setOpen(null)}
          testID={`${key}-list`}
        />
      ) : null}
    </>
  );
}
