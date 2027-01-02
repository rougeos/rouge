// What the menus share besides their list (menuList.tsx): a press, drag and release in one
// gesture (useHold), the handle a menu gives it (MenuDrive), and the key an overlay is placed
// against (useAnchorKey).
import { native, type TrackEvent } from "@rouge-kit/react";
import { useId, useRef, useState } from "react";

/** A point in window points. */
export type Pt = [number, number];

/** A menu's handle for a pointer held down since its trigger's press: the trigger has the press,
 *  so the menu hears its moves and its release from it, in window points (useHold). */
export interface MenuDrive {
  readonly move: (p: Pt) => void;
  /** Chose an item; or was released over the menu on no item (a separator, a disabled row, an
   *  item with a submenu); or over none of its levels. */
  readonly up: (p: Pt) => "chose" | "inside" | "none";
  /** The system shows the menu and has taken the press: the trigger is then told the press was
   *  canceled, and the menu stays open. */
  readonly isSystem: boolean;
}

/** Whether `p` is inside the rect `r` ([x, y, w, h], window points). */
export const isInside = (r: [number, number, number, number] | null | undefined, p: Pt) => !!r && p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3];

/** How far a held pointer may move from its press and still be a click (points). */
const CLICK_SLOP = 4;

/** A stable key for an element an overlay is placed against: the caller's test id, or ours. */
export function useAnchorKey(testID?: string) {
  const id = useId();
  return testID ?? `kit-anchor${id.replace(/[^a-zA-Z0-9]/g, "")}`;
}

/**
 * Press, drag and release in one gesture, as AppKit's menus take it: the trigger's press opens
 * the menu at once; while the button is held, the menu follows the pointer as if it were over it
 * (rows light, submenus open, the safe triangle holds), and the release decides:
 *   - on an item (at any level, one without a submenu): chooses it;
 *   - on the menu but on no item (a separator, a disabled row, an item with a submenu): the menu
 *     stays open;
 *   - with the pointer within CLICK_SLOP of the press (a click), or back on the trigger: the menu
 *     stays open, to be used by the pointer or the keys;
 *   - anywhere else: the menu closes.
 * The press stays with the trigger (the renderer ends a held press when a modal opens), so the
 * menu is not modal while the button is held, and becomes modal on the release if it stays open.
 * Its moves come as the trigger's travel from the press, made window points from the trigger's
 * drawn rect (`ref`, with `measure`).
 */
export function useHold(
  ref: { current: any },
  opts: { open: () => void; close: () => void; isOnTrigger?: (p: Pt) => boolean; moveExtra?: (p: Pt) => void },
  /** Of a group of menus (menu-group.ts), whose menus the one held pointer goes between: the group's own. */
  shared?: { readonly drive: { current: MenuDrive | null }; readonly isHeld: boolean; readonly setIsHeld: (isHeld: boolean) => void },
) {
  const ownDrive = useRef<MenuDrive | null>(null);
  const [isOwnHeld, setIsOwnHeld] = useState(false);
  const drive = shared?.drive ?? ownDrive;
  const isHeld = shared?.isHeld ?? isOwnHeld;
  const setIsHeld = shared?.setIsHeld ?? setIsOwnHeld;
  const g = useRef<{ start: Pt; hasMoved: boolean } | null>(null);
  const quiet = useRef(0);
  const onTrack = (e: TrackEvent) => {
    if (e.phase === "down") {
      const r = ref.current ? native.rect(ref.current) : null;
      g.current = { start: [(r ? r[0] : 0) + e.x, (r ? r[1] : 0) + e.y], hasMoved: false };
      quiet.current = Number.POSITIVE_INFINITY;
      setIsHeld(true);
      opts.open();
      return;
    }
    const s = g.current;
    if (!s) return;
    const p: Pt = [s.start[0] + e.dx, s.start[1] + e.dy];
    if (Math.hypot(e.dx, e.dy) > CLICK_SLOP) s.hasMoved = true;
    if (e.phase === "move") {
      if (!s.hasMoved) return;
      opts.moveExtra?.(p);
      drive.current?.move(p);
      return;
    }
    g.current = null;
    setIsHeld(false);
    // The trigger's own press runs on this release too (inside it): it is this gesture's.
    quiet.current = Date.now() + 300;
    if (e.canceled) {
      if (!drive.current?.isSystem) opts.close();
      return;
    }
    if (!s.hasMoved) return;
    const r = drive.current?.up(p) ?? "none";
    if (r === "none" && !(opts.isOnTrigger ?? (() => isInside(ref.current ? native.rect(ref.current) : null, p)))(p)) opts.close();
  };
  /** Whether a press of the trigger now is the gesture's own (and so does nothing more). */
  const isOurs = () => Date.now() < quiet.current;
  return { drive, isHeld, onTrack, isOurs };
}
