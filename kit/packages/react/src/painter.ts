// The desktop's painter (docs/painter.md): a process of the shell that draws the pieces of the
// desktop's look the compositor puts together for every window (the title bar's parts, its
// buttons and title, the shadow, the corner's mask, the cursor, the spinner). The compositor asks for a piece;
// `paint` answers with a tree, rendered off screen (docs/pictures.md) at exactly the size asked.
// Linux only, and only in a process the shell started as its painter.
import type { ReactElement, ReactNode } from "react";
import { batchOf } from "./reconciler.ts";
import { loadHost, takeShellDisplay } from "./platform.ts";

export type PieceKind = "barStart" | "barMiddle" | "barEnd" | "button" | "shadow" | "cornerMask" | "title" | "cursor" | "spinner";

/** A piece asked for. Sizes in points; the fields after `appearance` only for the pieces they
 *  describe. */
export interface PieceRequest {
  readonly piece: PieceKind;
  readonly width: number;
  readonly height: number;
  /** The size in pixels: the width and height times the scale. */
  readonly pixelWidth: number;
  readonly pixelHeight: number;
  readonly scale: number;
  readonly appearance: "light" | "dark";
  /** Bars, titles and shadows: whether the window is the active one. */
  readonly isActive?: boolean;
  readonly button?: "close" | "minimize" | "zoom";
  readonly look?: "normal" | "hover" | "pressed" | "inactive";
  /** Shadows and corner masks: the window's corner radius in points. */
  readonly radius?: number;
  /** Titles: the window's title. */
  readonly title?: string;
  /** Cursors: its name and the frame of its animation. */
  readonly cursor?: string;
  readonly frame?: number;
  /** The spinner: whether it is the one over a window whose app does not answer, which has no
   *  disc; the pointer's has one. */
  readonly isOverWindow?: boolean;
  /** The spinner: a square sheet of `columns` cells a row, the first `phases` of them one
   *  clockwise turn from twelve o'clock, left to right then top to bottom (the rest are not read). */
  readonly phases?: number;
  readonly columns?: number;
}

/** A piece with its numbers, in points. A shadow: `corner`, the nine-slice corner (at most half
 *  the smaller side), and `reach`, how far it reaches outside the window (at most `corner`). A
 *  cursor: its `hotspot`. */
export interface PieceAnswer {
  readonly element: ReactNode;
  readonly corner?: number;
  readonly reach?: number;
  readonly hotspot?: { readonly x: number; readonly y: number };
}

/** Why a piece was not handed over: a picture's kinds (`needsGpu`, `busy`, `failed`, ...), and
 *  `overBound` and `badNumbers` for a piece the compositor would refuse. The compositor draws its
 *  own in its place. */
export interface PieceFailure {
  readonly kind: string;
  readonly detail: string;
}

export interface ServeOptions {
  /** A piece that was not handed over. By default, written to standard error. */
  readonly onFailed?: (failure: PieceFailure) => void;
  /** The link to the compositor has ended. By default the process exits with status 1, and the
   *  shell starts the painter again. */
  readonly onEnded?: (reason: string) => void;
}

function isAnswer(x: unknown): x is PieceAnswer {
  return typeof x === "object" && x !== null && "element" in x && !("$$typeof" in x);
}

function failureOf(message: string): PieceFailure {
  const at = message.indexOf(": ");
  return at > 0 ? { kind: message.slice(0, at), detail: message.slice(at + 2) } : { kind: "failed", detail: message };
}

async function answer(serial: number, request: PieceRequest, paint: Paint): Promise<void> {
  const host = loadHost();
  try {
    const got = await paint(request);
    const a = isAnswer(got) ? got : { element: got as ReactNode };
    const [x, y] = request.piece === "cursor"
      ? [a.hotspot?.x ?? 0, a.hotspot?.y ?? 0]
      : [a.corner ?? 0, a.reach ?? 0];
    host.painterAnswer!(serial, batchOf(a.element, { scale: request.scale }), x, y, undefined);
  } catch (e) {
    host.painterAnswer!(serial, undefined, 0, 0, String((e as Error)?.stack ?? e).slice(0, 200));
  }
}

export type Paint = (request: PieceRequest) => ReactElement | PieceAnswer | Promise<ReactElement | PieceAnswer>;

/** Serves as the desktop's painter under the set `set` (1 to 64 letters, digits, '.', '_' or
 *  '-'): each piece the compositor asks for is drawn by `paint`. Throws when this process was not
 *  started as the shell's painter. */
function serve(set: string, paint: Paint, options: ServeOptions = {}): void {
  const host = loadHost();
  if (!host.painterServe) throw new Error("this native module cannot paint for the desktop");
  const onFailed = options.onFailed ?? ((f: PieceFailure) => process.stderr.write(`painter: a piece was not painted: ${f.kind}: ${f.detail}\n`));
  const onEnded = options.onEnded ?? ((reason: string) => {
    process.stderr.write(`painter: ${reason}\n`);
    process.exit(1);
  });
  host.painterServe(set, (json: string) => {
    const e = JSON.parse(json);
    if (e.kind === "request") {
      const { kind: _, serial, ...request } = e;
      void answer(serial, request as PieceRequest, paint);
    } else if (e.kind === "failed") {
      onFailed(failureOf(e.error));
    } else if (e.kind === "ended") {
      onEnded(e.reason);
    }
  }, takeShellDisplay());
}

/** Names another set while serving: the pieces of `set` are asked for. At most four sets in ten
 *  seconds, the first included. */
function use(set: string): void {
  const host = loadHost();
  if (!host.painterSet) throw new Error("this native module cannot paint for the desktop");
  host.painterSet(set);
}

/** Alpha of a compiled shadow color (`#rrggbbaa`, or `{l, d}` by appearance) in `appearance`. */
function alphaOf(color: unknown, appearance: "light" | "dark"): number {
  const c = typeof color === "object" && color !== null ? (color as Record<string, string>)[appearance === "dark" ? "d" : "l"] : color;
  if (typeof c !== "string" || !c.startsWith("#")) return 1;
  return c.length === 9 ? parseInt(c.slice(7, 9), 16) / 255 : 1;
}

/** How far, in points, the outer shadows in `element`'s styles reach outside the box that casts
 *  them, on its farthest side, in `appearance`: a shadow piece's reach, derived from the tokens
 *  its tree uses rather than written twice. Each layer reaches its blur and spread past the box,
 *  moved by its offset; a layer transparent in that appearance reaches nothing. */
function shadowReach(element: ReactNode, appearance: "light" | "dark"): number {
  let reach = 0;
  const visit = (v: unknown): void => {
    if (Array.isArray(v)) return v.forEach(visit);
    if (typeof v !== "object" || v === null) return;
    for (const [k, x] of Object.entries(v)) {
      if (k === "shadow" && Array.isArray(x)) {
        for (const layer of x) {
          if (!Array.isArray(layer) || layer[5] === true || alphaOf(layer[4], appearance) === 0) continue;
          const [dx, dy, blur, spread] = layer.map(Number);
          const out = (blur || 0) + (spread || 0);
          reach = Math.max(reach, out + Math.abs(dx || 0), out + Math.abs(dy || 0));
        }
      } else visit(x);
    }
  };
  // Read, never sent: its styles stay inline (batchOf's `isRead`).
  visit(JSON.parse(batchOf(element, { isRead: true })).ops);
  return reach;
}

export const painter = { serve, use, shadowReach };
