// What a member of JoinedButtons knows about its place in the shape (joinedButtons.tsx).
import { createContext } from "react";
import type { ControlSize } from "./scale.ts";

/** Where a member is in the shape. */
export type JoinedAt = "only" | "first" | "middle" | "last";

/** A member's place, the group's size for members given none, and whether it is in a toolbar
 *  (its ink dims in an inactive window). */
export const JoinedContext = createContext<{ at: JoinedAt; size?: ControlSize; isDim: boolean } | undefined>(undefined);

/** A member's corners: the shape's outer ones only (tl, tr, br, bl: the core's corners are
 *  physical; the reading direction is not mapped, Q86). */
export function joinedCorners(at: JoinedAt, r: number): { radius: number } | { corners: [number, number, number, number] } {
  if (at === "only") return { radius: r };
  if (at === "middle") return { radius: 0 };
  return { corners: at === "first" ? [r, 0, 0, r] : [0, r, r, 0] };
}
