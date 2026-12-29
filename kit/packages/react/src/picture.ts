// Off-screen pictures (docs/pictures.md): a tree rendered at a size, a scale and an appearance
// into pixels, with no window. The tree is rendered once with React, its operations go to the
// core in one batch, and the backend renders it on a thread of its own.
import type { ReactNode } from "react";
import { countPicture } from "./picturesAsked.ts";
import { batchOf } from "./reconciler.ts";
import { loadHost } from "./platform.ts";

export interface PictureSpec {
  /** Points. */
  readonly width: number;
  readonly height: number;
  /** Pixels per point. */
  readonly scale: number;
  readonly appearance?: "light" | "dark";
  /** `#rrggbb`: another accent than the person's, for a picture that shows one to choose. */
  readonly accent?: string;
}

export interface Picture {
  /** Pixels: the size in points times the scale, each side rounded up. */
  readonly width: number;
  readonly height: number;
  /** Four bytes a pixel, B, G, R, A in memory, premultiplied, row 0 at the top. */
  readonly pixels: Uint8Array;
}

/** `tooLarge` (over 8192 pixels a side), `needsGpu` (the tree uses something only a GPU
 *  draws, named in `detail`), `busy` (64 pictures were already waiting), `failed`. */
export type PictureErrorKind = "tooLarge" | "needsGpu" | "busy" | "failed";

export class PictureError extends Error {
  constructor(readonly kind: PictureErrorKind, readonly detail: string) {
    super(`${kind}: ${detail}`);
    this.name = "PictureError";
  }
}

const KINDS: readonly string[] = ["tooLarge", "needsGpu", "busy", "failed"];

/** Renders `element` off screen. Pictures render one at a time, in the order they are asked. */
export function renderPicture(element: ReactNode, spec: PictureSpec): Promise<Picture> {
  return countPicture(draw(element, spec));
}

async function draw(element: ReactNode, spec: PictureSpec): Promise<Picture> {
  const host = loadHost();
  if (!host.renderPicture) throw new PictureError("failed", "this native module cannot render pictures");
  // Asked from an effect, React is still committing: the tree is rendered once it has finished
  // (a microtask later), in the order the pictures were asked.
  await Promise.resolve();
  const batch = batchOf(element, { scale: spec.scale, accent: spec.accent });
  try {
    const p = await host.renderPicture(JSON.stringify({ appearance: "light", ...spec }), batch);
    return { width: p.width, height: p.height, pixels: new Uint8Array(p.pixels.buffer, p.pixels.byteOffset, p.pixels.byteLength) };
  } catch (e) {
    const message = String((e as Error)?.message ?? e);
    const at = message.indexOf(": ");
    const kind = message.slice(0, at);
    if (at > 0 && KINDS.includes(kind)) throw new PictureError(kind as PictureErrorKind, message.slice(at + 2));
    throw new PictureError("failed", message);
  }
}
