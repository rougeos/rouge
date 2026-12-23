// One window of the resize areas entry (T448): our window frame, at our radius, moved by its bar
// and resized from wherever the compositor's rule (grips.ts) says a press resizes it. Over the
// window lies its hit area, `out` larger than the window on every side, as the compositor's band
// reaches past the frame: it takes every press and hover of the window, asks the rule what the
// point is, shows that resize's cursor (cursor.rs's), and starts the resize from there. Inside
// the window, a press in the band resizes, as the compositor gives the band before the app; past
// it, a press in the bar moves the window and one in the content only raises it.
//
// A drag moves the edges at the press by the pointer's travel (`dx`, `dy`), in the desk's points:
// the travel is in the canvas window's points, so the canvas's zoom (the hit area's drawn size
// over its own) is taken out of it.
import { useRef, useState, type FC, type ReactNode } from "react";
import { native, type Cursor, type HostNode, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WindowFrame } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { windowPart } from "./cornerTips.ts";
import { cursorFor, type Grips, type Rect } from "./grips.ts";
import { GripTint } from "./gripTint.tsx";
import { WINDOW_RADIUS, moved, resized } from "./windows.ts";

//
// Types.
//

/** What a press started: a resize from some edges or a move, from the window's place then. */
type Drag = { readonly edges: number | undefined; readonly from: Rect; readonly zoom: number };

//
// Props.
//

interface ResizableWindowProps {
  readonly title: Text;
  /** Its place on the desk, in whole points. */
  readonly rect: Rect;
  readonly grips: Grips;
  /** Its corners' areas have their square tips (cornerTips.ts). */
  readonly hasTips: boolean;
  /** The height of its bar, which moves it. */
  readonly barHeight: number;
  readonly isActive: boolean;
  /** Its resize areas are tinted. */
  readonly isShown: boolean;
  readonly testID: string;
  /** Its toolbar, joined with its title bar, if it has one. */
  readonly toolbar: ReactNode | undefined;
  readonly children: ReactNode;
  readonly onPlace: (rect: Rect) => void;
  readonly onRaise: () => void;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

const FramePlace = tiwi.view`
  absolute
`;

const HitArea = tiwi.view`
  absolute
`;

//
// Component.
//

export const ResizableWindow: FC<ResizableWindowProps> = props => {
  const { title, rect, grips, hasTips, barHeight, isActive, isShown, testID, toolbar, children, onPlace, onRaise } = props;
  const hit = useRef<HostNode | null>(null);
  const [cursor, setCursor] = useState<Cursor>("default");
  // Read by the next event at once, before any render.
  const drag = useRef<Drag | undefined>(undefined);
  const out = grips.out;
  const [boxW, boxH] = [rect.w + 2 * out, rect.h + 2 * out];

  // What a point of the hit area (its own points) is, by the compositor's rule.
  const partAt = (x: number, y: number) => windowPart(grips, rect.w, rect.h, WINDOW_RADIUS, hasTips, x - out, y - out);
  // The canvas's zoom: the hit area as drawn, in the window's points, over its own size.
  const zoomOf = (w: number) => {
    const drawn = hit.current ? native.rect(hit.current) : undefined;
    return drawn && drawn[2] > 0 && w > 0 ? drawn[2] / w : 1;
  };

  const onPointerMove = (at: { x: number; y: number }) => {
    const drawn = hit.current ? native.rect(hit.current) : undefined;
    if (drag.current || !drawn || drawn[2] <= 0) {
      return;
    }
    const zoom = drawn[2] / boxW;
    const part = partAt((at.x - drawn[0]) / zoom, (at.y - drawn[1]) / zoom);
    const next: Cursor = part?.kind === "edges" ? cursorFor(part.edges) : "default";
    if (next !== cursor) {
      setCursor(next);
    }
  };

  const onTrack = (e: TrackEvent) => {
    if (e.phase === "down") {
      onRaise();
      const part = partAt(e.x, e.y);
      const [wx, wy] = [e.x - out, e.y - out];
      const isInBar = wx >= 0 && wx < rect.w && wy >= 0 && wy < barHeight;
      if (part?.kind === "edges") {
        drag.current = { edges: part.edges, from: rect, zoom: zoomOf(e.w) };
        setCursor(cursorFor(part.edges));
      } else if (isInBar) {
        drag.current = { edges: undefined, from: rect, zoom: zoomOf(e.w) };
      }
      return;
    }
    const d = drag.current;
    if (!d) {
      return;
    }
    if (e.canceled) {
      onPlace(d.from);
    } else {
      const [dx, dy] = [e.dx / d.zoom, e.dy / d.zoom];
      onPlace(d.edges === undefined ? moved(d.from, dx, dy) : resized(d.from, d.edges, dx, dy));
    }
    if (e.phase === "up") {
      drag.current = undefined;
    }
  };

  return (
    <Layout testID={testID} style={{ abs: [rect.x - out, rect.y - out], w: boxW, h: boxH }}>
      <FramePlace style={{ abs: [out, out] }}>
        <WindowFrame title={title} isActive={isActive} width={rect.w} height={rect.h} toolbar={toolbar} testID={`${testID}-frame`}>
          {children}
        </WindowFrame>
      </FramePlace>
      {isShown ? <GripTint grips={grips} w={rect.w} h={rect.h} radius={WINDOW_RADIUS} hasTips={hasTips} /> : undefined}
      <HitArea ref={hit} measure cursor={cursor} testID={`${testID}-hit`} style={{ abs: [0, 0], w: boxW, h: boxH }}
        onPointerMove={onPointerMove} onTrack={onTrack} />
    </Layout>
  );
};
