// ZoomView: a view that zooms and pans what is in it: a picture, a page, a map (T1118; the owner,
// 2026-12-23, about Preview: "let's animate the zoom in/out. And make sure we properly support 2
// finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.").
//
// Two kinds of motion. The fingers are followed directly: a pinch about the point under them, a
// little past the limits and back; a pan in any direction, with the glide and the bounce of every
// scroll area. A command runs on the standard's Resize. The app is not asked while anything moves:
// the renderer scales what is already drawn, and `onSettled` comes once all of it is at rest, for
// sharper pixels.
//
// The child is laid out once, at `contentSize`, whatever the zoom. A side of it shorter than the
// view is centered and does not pan.
import { useImperativeHandle, useRef, type ReactNode, type Ref } from "react";
import { native, type HostNode, type Zoom, type ZoomOrWidth } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** What a view shows, to give back as its `initialPlace`. `W` is `"fit-width"` for a view that is
 *  given it, and nothing for the others, whose zoom is then `"fit"` or a number. Such a view takes
 *  `useRef<ZoomViewHandle<"fit-width">>` and tells `ZoomViewState<"fit-width">`. */
export interface ZoomViewPlace<W extends "fit-width" = never> {
  readonly zoom: Zoom | W;
  /** The content's point in the middle of the view, in points at 100%. */
  readonly center: { readonly x: number; readonly y: number };
}

export interface ZoomViewState<W extends "fit-width" = never> extends ZoomViewPlace<W> {
  /** Points of the view for one of the content's: what "fit" or "fit-width" came to, or the zoom. */
  readonly scale: number;
  /** The part of the content in view, in points at 100%. */
  readonly visible: { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
}

export interface ZoomViewHandle<W extends "fit-width" = never> {
  /** Zooms, animated, about a point of the view (`at`) or its middle. */
  readonly zoomTo: (zoom: Zoom | W, options?: { readonly at?: { readonly x: number; readonly y: number } }) => void;
  /** Brings a point of the content (points at 100%) to the top of the view at the zoom there is,
   *  as far as the edges let it; `x`, where given, to the left edge. Animated, unless told not to be
   *  or motion is reduced. Nothing before the view is first laid out (`initialPlace` opens
   *  elsewhere). With `insets`, the point comes to where the content's start rests. */
  readonly moveTo: (to: { readonly x?: number; readonly y: number }, options?: { readonly isAnimated?: boolean }) => void;
  /** Where the view is going, or stands: what a step counts from, also while a key repeats. */
  readonly target: () => { readonly zoom: Zoom | W; readonly scale: number };
}

//
// Props.
//

export interface ZoomViewProps<W extends "fit-width" = never> {
  /** What is zoomed: one element, which fills `contentSize`. */
  readonly children: ReactNode;
  /** The content's size at 100%, in points. */
  readonly contentSize: { readonly width: number; readonly height: number };
  /** All of the content in view (`"fit"`, whatever that comes to), all of its width from the top
   *  (`"fit-width"`), or a scale. Another value than the view has is a command; giving back what `onSettled` told moves nothing. */
  readonly zoom: Zoom | W;
  /** The limits of a pinch and of a command. Fit can be reached outside them. */
  readonly minZoom: number;
  readonly maxZoom: number;
  /** Where each part of the content begins, down it, and where one after the last would, for content
   *  made of parts whose sizes come late (a column's pages, `pageLayout`): a new size then keeps what
   *  is at the top of the view. */
  readonly parts?: readonly number[];
  /** Room kept around the content at every zoom, in points of the view. */
  readonly insets?: number;
  /** Where content taller than the view begins: at its center, unless said otherwise. */
  readonly startsAt?: "center" | "top";
  /** Where the view opens, instead of at `zoom`: what an earlier one told. */
  readonly initialPlace?: ZoomViewPlace<W>;
  /** One adjustment from the caller, such as a size. */
  readonly className?: string;
  readonly testID?: string;
  readonly ref?: Ref<ZoomViewHandle<W>>;
  /** All of it is at rest: once at the first layout, once at the end of each command and of each
   *  pinch or pan (of several in a row, the last), also when it ends where it began, and once after
   *  a change of the view's size that shows another part or scale. */
  readonly onSettled?: (state: ZoomViewState<W>) => void;
  /** The part in view while it moves, at most once a frame: what `onSettled` calls `visible`. */
  readonly onMoved?: (visible: ZoomViewState["visible"]) => void;
}

//
// Style.
//

const Viewport = tiwi.scroll`
  w-full
  h-full
  min-w-0
`;

//
// Component.
//

// Two signatures, and no type to work out: with one generic signature, a view that is not given
// "fit-width" was taken for one that is. The last is the one a `tiwi(ZoomView)` takes its props from.
export function ZoomView(props: ZoomViewProps<"fit-width">): ReactNode;
export function ZoomView(props: ZoomViewProps): ReactNode;
// The implementation's own type parameter is what the structure check asks of a function component.
export function ZoomView<P extends object>(props: P): ReactNode {
  const { children, contentSize, zoom, minZoom, maxZoom, insets = 0, startsAt = "center", initialPlace, parts, className, testID, ref, onSettled, onMoved } = props as ZoomViewProps<"fit-width">;
  const viewport = useRef<HostNode>(null);
  // Commands sent, and the last of them: one that the view has not taken up yet is where it is going.
  const sent = useRef<{ count: number; zoom: ZoomOrWidth }>({ count: 0, zoom });
  const opensAt = useRef(initialPlace);

  useImperativeHandle(ref, () => ({
    zoomTo: (next, options) => {
      if (!viewport.current) {
        return;
      }
      sent.current = { count: sent.current.count + 1, zoom: next };
      native.zoomTo(viewport.current, next, options?.at && [options.at.x, options.at.y]);
    },
    moveTo: (to, options) => {
      if (viewport.current) {
        native.zoomMove(viewport.current, to, options?.isAnimated ?? true);
      }
    },
    target: () => {
      const now = viewport.current && native.zoom(viewport.current);
      const asked = sent.current.zoom;
      if (!now) {
        return { zoom, scale: typeof zoom === "number" ? zoom : 1 };
      }
      if (now.commands >= sent.current.count) {
        return { zoom: now.zoom, scale: now.scale };
      }
      const scale = asked === "fit" ? now.fit : asked === "fit-width" ? now.fitWidth : Math.min(Math.max(asked, Math.min(minZoom, now.fit)), Math.max(maxZoom, now.fit));
      return { zoom: typeof asked === "number" ? scale : asked, scale };
    },
  }), [zoom, minZoom, maxZoom]);

  const place = opensAt.current;
  return (
    <Viewport
      ref={viewport}
      className={className}
      testID={testID}
      horizontal
      vertical
      panning="free"
      zoomable={{
        size: [contentSize.width, contentSize.height],
        zoom,
        min: minZoom,
        max: maxZoom,
        inset: insets,
        starts: startsAt,
        place: place && { zoom: place.zoom, center: [place.center.x, place.center.y] },
        parts,
        moves: onMoved !== undefined,
      }}
      onZoomMoved={onMoved && (([x, y, width, height]) => onMoved({ x, y, width, height }))}
      onZoomSettled={({ zoom, scale, visible: [x, y, width, height], center }) => onSettled?.({
        zoom: zoom as ZoomOrWidth,
        scale,
        visible: { x, y, width, height },
        center: { x: center[0], y: center[1] },
      })}
    >
      {children}
    </Viewport>
  );
}
