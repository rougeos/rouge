// What an element that the user drags declares (docs/drags.md; D233): how the pointer holds it and
// where it may go. All of it is plain data: the interface thread reads it, in Rust
// (crates/core/src/drag.rs), to draw the element in the frame of each pointer input, before the app
// has answered.
import type { RefObject } from "react";
import type { HostNode } from "./reconciler.ts";

/** Points, or a share of the room the element has to move in: its parent's size less its own. A
 *  slider's tenth step is `"10%"` whatever its width. */
export type DragLength = number | `${number}%`;

/** A place in the parent: from its start edge, then from its top. */
export type DragPlace = readonly [x: DragLength, y: DragLength];

/** Limits of the element's place along each axis, in points; `undefined` leaves an end open. */
export interface DragLimits {
  readonly x?: readonly [min: number | undefined, max: number | undefined];
  readonly y?: readonly [min: number | undefined, max: number | undefined];
}

export interface DragPadding {
  readonly start?: number;
  readonly end?: number;
  readonly top?: number;
  readonly bottom?: number;
}

/** One constraint of a list, made by `axis`, `step`, `stops` or `within`. Each is given the place
 *  the one before it gave, so where two disagree the last one wins. */
export type DragConstraint =
  | { readonly kind: "axis"; readonly axis: "x" | "y" }
  | { readonly kind: "step"; readonly size: DragLength; readonly from?: DragLength }
  | { readonly kind: "stops"; readonly places: readonly DragLength[]; readonly distance?: number; readonly measure?: "placed" | "pointer" }
  | { readonly kind: "within"; readonly area: "parent" | DragLimits; readonly padding?: DragPadding };

/** Moves along one axis only: the other stays where it was at the press, whatever the constraints
 *  after this one say. */
export function axis(axis: "x" | "y"): DragConstraint {
  return { kind: "axis", axis };
}

export interface StepOptions {
  /** The place the steps are counted from. Default: the parent's start edge and top. */
  readonly from?: DragLength;
}

/** Moves by whole steps. */
export function step(size: DragLength, options: StepOptions = {}): DragConstraint {
  return { kind: "step", size, from: options.from };
}

export interface StopsOptions {
  /** Only a stop at most this many points away is taken. Default: the nearest, however far. */
  readonly distance?: number;
  /** What the distance is measured from: the place the constraints before this one gave (the
   *  default), or the place the pointer asks for, which reaches a stop outside a limit (a pane that
   *  collapses once the pointer is well past its smallest width). */
  readonly measure?: "placed" | "pointer";
}

/** Goes to the nearest of `places` along the axis it moves on (x, when it moves on both). */
export function stops(places: readonly DragLength[], options: StopsOptions = {}): DragConstraint {
  return { kind: "stops", places, distance: options.distance, measure: options.measure };
}

export interface WithinOptions {
  /** Taken off the area on each side, in points. */
  readonly padding?: number | DragPadding;
}

/** Stays inside its parent, or between limits of its place. Where the area is smaller than the
 *  element, its start edge and top win. */
export function within(area: "parent" | DragLimits, options: WithinOptions = {}): DragConstraint {
  const p = options.padding;
  return { kind: "within", area, padding: typeof p === "number" ? { start: p, end: p, top: p, bottom: p } : p };
}

/** A shared value that moves with the element, for what must be drawn with it in the same frame
 *  through `bind` (a slider's fill). */
export interface DragDrives {
  readonly name: string;
  /** Its value at rest, where the app has the element now. The interface thread adds the distance
   *  the element is drawn ahead of the app, along the axis it moves on (x, when on both). */
  readonly at: number;
}

/** The `draggable` prop. */
export interface DraggableSpec {
  /** The element whose press drags this one, wherever it is in the window; it drags one element
   *  only. Default: the element itself. While the ref is empty, nothing drags it. */
  readonly handle?: RefObject<HostNode | null>;
  /** `where-pressed` (the default): it moves by the pointer's travel. `center`: a press beside it
   *  brings its center to the pointer, a press on it holds it where it was taken. */
  readonly grab?: "where-pressed" | "center";
  readonly constraints?: readonly DragConstraint[];
  readonly drives?: DragDrives;
}

export interface DragEvent {
  readonly phase: "down" | "move" | "up";
  /** The place the constraints gave, in points. When the drag was taken away, the place at the
   *  press: an app that always takes it is right in every case. */
  readonly placed: readonly [x: number, y: number];
  /** How far the element can go in its parent, in points: the parent's size less its own. */
  readonly room: readonly [x: number, y: number];
  /** On `up`: the drag was taken away (Escape, or the window lost it) and did not end where the
   *  pointer is. */
  readonly isCanceled: boolean;
}
