// Tooltip, Popover and Dialog: overlays in the window's overlay layer (components.md, sections 4
// and 13; docs/overlays.md). None of them moves in or out: each is complete in the frame it
// appears and gone in the frame after it closes (D70).
import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./Button.tsx";
import { Shortcut } from "./Shortcut.tsx";
import { strings } from "./strings.ts";
import { useInPreview } from "./preview.tsx";
import { useMetrics } from "./scale.ts";

// ---------------------------------------------------------------- Tooltip

// surface-1 (dark: surface-2), a hairline, at most 288 pt wide, the faint shadow; its height,
// corner, text and side padding a regular control's (tipStyle: 24 pt, radius 9, 13 / 18, 8 pt;
// the owner, 2026-12-18, T125; it was 27 pt, radius 10, 8 by 4 pt). The shortcut's key caps keep
// their own size. Pointer and keyboard pass through it.
const Tip = tiwi.view`
  flex flex-row items-center gap-2 max-w-72 corner-continuous
  bg-surface-1 dark:bg-surface-2 text-primary border-hairline border-line-1 dark:border-line-2 shadow-xs
`;
/** A one-line tooltip is a regular control's height: the line, then what is left above and
 *  below it less the 0.5 pt edge. More lines make it taller by a line each. */
function tipStyle(m: { height: number; radius: number; text: number; line: number; pad: number }) {
  const py = (m.height - m.line) / 2 - 0.5;
  return { min_h: m.height, radius: m.radius, size: m.text, lh: m.line, pl: m.pad - 0.5, pr: m.pad - 0.5, pt: py, pb: py };
}
const TipText = tiwi.text`whitespace-normal`;

/** How long the pointer rests on a trigger before its tooltip opens; after one has shown,
 *  another opens at once if the pointer reaches its trigger within `WARM_MS`. */
export const TOOLTIP_DELAY_MS = 700;
const WARM_MS = 400;
let lastClosed = 0;

export interface TooltipProps {
  /** The text. */
  label: string;
  /** A shortcut shown after the text. */
  shortcut?: string;
  side?: "top" | "bottom" | "start" | "end";
  children: ReactNode;
  /** Previews only: shown. */
  defaultOpen?: boolean;
  testID?: string;
}

/** A short label shown after the pointer rests on its children. It closes when the pointer
 *  leaves or presses. The wrapper listens for the pointer, so a disabled control gets one too. */
export function Tooltip({ label, shortcut, side = "top", children, defaultOpen, testID }: TooltipProps) {
  const [open, setOpen] = useState(!!defaultOpen);
  const m = useMetrics("regular");
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const id = useId();
  const key = testID ?? `kit-tip${id.replace(/[^a-zA-Z0-9]/g, "")}`;
  const clear = () => { if (timer.current) clearTimeout(timer.current); timer.current = null; };
  useEffect(() => clear, []);
  const hover = (over: boolean) => {
    clear();
    if (over) {
      const warm = Date.now() - lastClosed < WARM_MS;
      if (warm) setOpen(true);
      else timer.current = setTimeout(() => setOpen(true), TOOLTIP_DELAY_MS);
    } else {
      if (open) lastClosed = Date.now();
      setOpen(false);
    }
  };
  return (
    <view className="flex flex-row" onHoverChange={hover} testID={key}>
      {children}
      {open ? (
        <Tip overlay={{ anchor: key, side, align: "center", gap: 2, passive: true }} style={tipStyle(m)} role="tooltip" aria-label={label} testID={`${key}-tip`}>
          <TipText>{label}</TipText>
          {shortcut ? <Shortcut shortcut={shortcut} /> : null}
        </Tip>
      ) : null}
    </view>
  );
}

// ---------------------------------------------------------------- Popover

// surface-1 (dark: surface-2), a hairline, radius 12, 12 pt inside, the soft short shadow.
const PopoverSurface = tiwi.view`
  flex flex-col p-3 rounded-xl corner-continuous bg-surface-1 dark:bg-surface-2 text-primary
  border-hairline border-line-1 dark:border-line-2
  shadow-[0_4px_12px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.08)]
`;

export interface PopoverProps {
  /** The key (test id) of the element it opens from. */
  anchor: string;
  /** Asked to close: a press outside, or Escape. */
  onClose: () => void;
  side?: "top" | "bottom" | "start" | "end";
  align?: "start" | "center" | "end";
  /** The accessible name. */
  label: string;
  children: ReactNode;
  testID?: string;
}

/** Content beside the element it opens from, closed by a press outside or Escape. Render it
 *  while open. Focus goes inside, and back to the element when it closes. */
export function Popover({ anchor, onClose, side = "bottom", align = "center", label, children, testID }: PopoverProps) {
  const preview = useInPreview();
  return (
    <PopoverSurface overlay={{ anchor, side, align, gap: 4, modal: !preview }} onDismiss={onClose} role="dialog" aria-label={label} testID={testID}>
      {children}
    </PopoverSurface>
  );
}

// ---------------------------------------------------------------- Dialog

// The scrim over the window, centring the panel.
const Scrim = tiwi.view`absolute inset-0 flex items-center justify-center bg-scrim`;
// surface-1 (dark: surface-2), a 0.5 pt line-2 edge, radius 20, the dialog shadow; 16 pt sides
// and bottom, 14 pt top.
const Panel = tiwi.view`
  flex flex-col pt-3.5 ps-4 pe-4 pb-4 rounded-[20px] corner-continuous
  bg-surface-1 dark:bg-surface-2 text-primary border-hairline border-line-2 shadow-dialog
  ${{ width: { regular: "w-96", wide: "w-[512px]" } }}
`;
const Title = tiwi.text`text-xl font-semibold whitespace-normal`;
const Description = tiwi.text`mt-2 text-sm text-secondary whitespace-normal`;
const Body = tiwi.view`flex flex-col gap-2 mt-3`;
const Actions = tiwi.view`flex flex-row justify-end gap-2 mt-4`;

export interface DialogProps {
  title: string;
  description?: string;
  children?: ReactNode;
  /** The default button's label (strings.ts: "OK"); Return presses it. */
  confirmLabel?: string;
  /** The cancel button's label (strings.ts: "Cancel"); Escape presses it. */
  cancelLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
  /** The default button cannot be pressed (an incomplete form). */
  confirmDisabled?: boolean;
  /** A destructive confirmation: the default button is then Cancel, as the Mac's guidelines ask. */
  destructive?: boolean;
  wide?: boolean;
  testID?: string;
}

/** A modal question: the window behind is dimmed and inert until it is answered. Render it while
 *  open. Focus goes to its first control and stays inside; Return presses the default button,
 *  Escape the cancel button; focus goes back to where it was when it closes. In a preview it
 *  draws in place, over its container, and is not modal. */
export function Dialog({ title, description, children, confirmLabel = strings.ok, cancelLabel = strings.cancel, onConfirm, onCancel, confirmDisabled, destructive, wide, testID }: DialogProps) {
  const preview = useInPreview();
  return (
    <Scrim overlay={preview ? undefined : { modal: true, outside: false }} onDismiss={onCancel} testID={testID && `${testID}-scrim`}>
      <Panel $width={wide ? "wide" : "regular"} role="dialog" aria-label={title} testID={testID}>
        <Title>{title}</Title>
        {description ? <Description>{description}</Description> : null}
        {children ? <Body>{children}</Body> : null}
        <Actions>
          <Button size="large" isCancel isDefault={destructive} onPress={onCancel} testID={testID && `${testID}-cancel`}>{cancelLabel}</Button>
          <Button size="large" variant={destructive ? "base" : "primary"} isDefault={!destructive} disabled={confirmDisabled} onPress={onConfirm} testID={testID && `${testID}-confirm`}>{confirmLabel}</Button>
        </Actions>
      </Panel>
    </Scrim>
  );
}
