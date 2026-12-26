// The laid-out size of an element, as a value a component renders with (`useViewSize`). The host
// tells it when it changes (docs/protocol.md, `size`); who follows which element is in
// reconciler.ts.
import { type RefObject, useLayoutEffect, useRef, useState } from "react";
import { controller } from "./fakes.tsx";
import { followSize, type HostNode, sizeOf, type ViewSize } from "./reconciler.ts";

export type { ViewSize } from "./reconciler.ts";

export interface ViewSizeOptions {
  /** `settled`: a change is given once the size has stayed the same for 200 ms, so that a window's
   *  edge dragged gives one new size, when the drag rests. The first size is given at once. */
  readonly when: "settled";
}

/** How long a size has to stay the same to be settled (as an image's box, crates/core/src/image.rs). */
const SETTLE_MS = 200;

const isSame = (a: ViewSize | undefined, b: ViewSize | undefined) => a?.width === b?.width && a?.height === b?.height;

/**
 * The size of the element that `ref` names, in points: one that the same component draws. The
 * component renders again when it changes, whatever changed it: the window's edge, a panel beside
 * it, its own content. For a layout that a style can express, use the style: it is right in the
 * same frame. This is for what needs the number, such as a picture made at the size it is shown:
 *
 * ```tsx
 * const box = useRef<HostNode>(null);
 * const size = useViewSize(box, { when: "settled" });
 * const scale = useDisplayScale();
 * const width = size && Math.round(size.width * scale);
 * ```
 *
 * - `undefined` means one thing: not laid out yet. So it is in the first render, and the real size
 *   follows in one more. An off-screen picture is rendered once, before its layout: always there.
 * - In a `<Window isLoading>` that is not shown yet, the size comes before the first frame, the one
 *   the window opens at: what is made for it within the window's wait is in that frame.
 * - It is the size the layout gives, borders included: not where a motion is on its way there, and
 *   not in pixels, so another display's scale alone changes nothing. A move or a scroll is no
 *   change.
 * - A hidden element (an `<Activity>`, the `hidden` class) keeps its last size, with no render; if
 *   it is another when shown again, that is a change. An element with no size at all, 0 by 0, counts
 *   as hidden.
 * - At most one new size a frame, and only the newest for an app that is behind.
 */
export const useViewSize = controller(function useViewSize(ref: RefObject<HostNode | null>, options?: ViewSizeOptions): ViewSize | undefined {
  const isSettled = options?.when === "settled";
  const [size, setSize] = useState<ViewSize>();
  /** The element and the size last given. */
  const given = useRef<{ readonly node: HostNode; readonly size: ViewSize | undefined }>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

  // At every commit: the ref may name another element than at the last.
  useLayoutEffect(() => {
    const node = ref.current;
    if (!node) return;

    const stopTimer = () => {
      clearTimeout(timer.current);
      timer.current = undefined;
    };
    const give = () => {
      stopTimer();
      const now = sizeOf(node);
      const isNew = !isSame(given.current?.size, now);
      given.current = { node, size: now };
      if (isNew) setSize(now);
    };
    const changed = () => {
      if (!isSettled || given.current?.node !== node) return give();
      stopTimer();
      timer.current = setTimeout(give, SETTLE_MS);
    };

    // Known already: another component follows it, or it changed as this one was hidden.
    const known = sizeOf(node);
    if (given.current?.node !== node) stopTimer();
    if (known && timer.current === undefined && !(given.current?.node === node && isSame(given.current.size, known))) changed();
    return followSize(node, changed);
  });
  useLayoutEffect(
    () => () => {
      clearTimeout(timer.current);
      timer.current = undefined;
    },
    [],
  );
  return size;
});
