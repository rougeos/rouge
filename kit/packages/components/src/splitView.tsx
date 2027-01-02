// The split view: panels side by side, with a sidebar before them, and between each two a divider
// that the user drags. For a window of the unified layout (windowFrame.tsx).
//
//   <SplitView
//     panes={[
//       { id: "places", label: t`Sidebar`, width: sizes.places, minWidth: 160, isSidebar: true, isCollapsible: true, isCollapsed: isHidden, content: <Sidebar … /> },
//       { id: "files", label: t`Files`, minWidth: 260, content: <Table … /> },
//       { id: "preview", label: t`Preview`, width: sizes.preview, minWidth: 200, content: <Preview … /> },
//     ]}
//     onResize={(pane, size) => setSize(pane, size)}
//     onCollapsedChange={(pane, isCollapsed) => setHidden(pane, isCollapsed)}
//   />
//
// What a pane keeps when the window's width changes is the app's to say (the owner, 2026-12-28,
// T822): its `width`, or its `share` of the room that the widths leave. Exactly one pane says
// neither, and takes what is left; the panes with shares stand beside it, in one run. A divider
// changes one pane's one number, the pane beside it on the side away from that one; between two
// panes with shares it changes both, and the others stay. The app is told once, at the release: it
// keeps what it hears and gives it back at the next start (D501). In a window too narrow the panes
// are drawn narrower (split-widths.ts), and what is kept stays.
//
// A double press on a divider, or Return with it focused, hides its pane if it can be hidden.
// Between two panes by share (the one that takes the rest among them) that cannot, it gives each
// half of what the two have together (T3163). Beside a pane with a width it does nothing more.
//
// Every pane but a sidebar is on a panel, as `WindowContent` draws it: rounded, inset from the
// window's edges. The inset at the window's start, where no sidebar stands before the first panel, is
// the split view's own room and not that pane's, so that panes of equal shares have equal panels
// (T3163). The 8 pt between two panels are the divider: it draws nothing but the focus's
// ring. A sidebar lies on the window's material, and its divider is the 10 pt between its items and
// the panel beside it. Its scroll bar is in that room too, so a divider lies under the content of
// the pane before it: the wheel and a bar that shows are the list's, and the rest of the room is the
// divider's. The pane itself keeps that room free of its content, whatever the content is; only a
// Sidebar's and a List's own scroller goes on over it, for its bar (PaneMarginContext).
//
// Elements paint in tree order and Tab goes in tree order, so Tab reaches a divider just before the
// content of the pane before it: the same for each one.
//
// Hidden or shown by a key, a double press on its divider or the app, a pane slides: its neighbors
// move over it, or away from it, on the standard's Resize. A drag has already moved them.
//
// A pane's width is bound to a value that a Draggable drives (docs/drags.md), so that it follows
// the pointer in the frame of the input. As in the table, what is dragged draws nothing (WidthMark):
// its place is where the divider is, and its handle is the divider.
import { axis, native, stops, useViewSize, within, type AdjustEvent, type DragEvent, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Activity, createRef, useEffect, useId, useLayoutEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { Column } from "./column.tsx";
import { Draggable } from "./draggable.tsx";
import { Row } from "./row.tsx";
import { drawnWidths, evenSizes, keptSize, otherSizes, partnerOf, restIndex, weights, widthLimits, type KeptSizes, type WidthLimits } from "./split-widths.ts";
import { PaneMarginContext, TOOLBAR_INSET, useWindowLayout } from "./window-context.ts";
import { WindowContent } from "./windowContent.tsx";

//
// Types.
//

interface PaneContent {
  readonly id: string;
  /** Names the divider after it for assistive technology ("Files Width"). Never drawn. */
  readonly label: Text;
  readonly minWidth: number;
  /** Lies on the window's material, not on a panel. */
  readonly isSidebar?: boolean;
  readonly content: ReactNode;
}

interface PaneHiding {
  /** Dragged to less than half of its least width, or with a double press or Return on its divider, it is hidden. */
  readonly isCollapsible?: boolean;
  readonly isCollapsed?: boolean;
}

/** Keeps its width, in points: the one the person prefers. */
interface PaneWithWidth extends PaneContent, PaneHiding {
  readonly width: number;
  readonly maxWidth?: number;
  readonly share?: undefined;
  readonly focusTarget?: undefined;
}

/** Keeps its share, from 0 to 1, of the room that the widths leave to the panes with shares and the one that takes the rest. */
interface PaneWithShare extends PaneContent, PaneHiding {
  readonly share: number;
  readonly width?: undefined;
  readonly maxWidth?: undefined;
  readonly focusTarget?: undefined;
}

/** Takes the room that is left, so it is always there. Exactly one pane does. */
interface PaneWithRest extends PaneContent {
  /** An element in this pane's content, such as the list that is active: when a pane that has the focus is hidden, the focus goes to it or to the first thing in it. Without one, it goes to the first thing in the pane. */
  readonly focusTarget?: RefObject<HostNode | null>;
  readonly width?: undefined;
  readonly maxWidth?: undefined;
  readonly share?: undefined;
  readonly isCollapsible?: undefined;
  readonly isCollapsed?: undefined;
}

export type SplitViewPane = PaneWithWidth | PaneWithShare | PaneWithRest;

/** A drag under way: the pane whose size it changes, its width as drawn at the press, now and at its
 *  limits, and the mark's place for a width of 0. */
interface Held extends WidthLimits {
  readonly pane: string;
  readonly start: number;
  readonly origin: number;
  /** Where other panes have shares too: the pane on the other side of the divider, which takes
   *  exactly what this one gives, so that those stay. `total`: what the two have together. */
  readonly partner?: { readonly pane: string; readonly total: number };
}

/** Which panes are hidden, by their ids. */
type Hidden = Readonly<Record<string, boolean>>;

interface PaneNodes {
  readonly content: RefObject<HostNode | null>;
  readonly divider: RefObject<HostNode | null>;
}

//
// Constants.
//

/** How much more readily each pane gives way than the one before it, in a window too narrow. */
const GIVES_WAY = 1000;

/** What a whole share is in the layout's `grow`: factors that add up to less than 1 leave a part of
 *  the room empty, as the rest's own does while the pane with the share is hidden or dragged. */
const WHOLE = 1000;

/** On a divider: hides its pane, or makes the two beside it equally wide. */
const DIVIDER_KEYS = ["Enter"];

/** After this a slide is at rest: 1.5 times the 0.3 s of Resize (docs/motion.md), and a little. Only
 *  then does a pane that left stop being drawn; later than needed is not seen. */
const SLIDE_MS = 500;

const isInside = (node: HostNode, area: HostNode | null): boolean => node === area || (node.parent !== null && isInside(node.parent, area));

const hiddenOf = (panes: readonly SplitViewPane[]): Hidden => Object.fromEntries(panes.map((p) => [p.id, !!p.isCollapsed]));

//
// Props.
//

export interface SplitViewProps {
  readonly panes: readonly SplitViewPane[];
  readonly testID?: string;
  /** The person gave a pane another size, once at the release, at each key and at a double press: its
   *  `width` in whole points, or its `share`. `also`: where the same change gave other panes another
   *  size, theirs by their ids. */
  readonly onResize?: (pane: string, size: number, also?: Readonly<Record<string, number>>) => void;
  /** The person hid a pane with its divider. */
  readonly onCollapsedChange?: (pane: string, isCollapsed: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  relative
  w-full
  h-full
  min-h-0
`;

const Frame = tiwi.view`
  relative
  h-full

  ${{
    slides: `motion-resize`,
  }}
`;

// The window's inset before the first panel, where no sidebar stands there. It comes and goes with
// the sidebar's slide.
const Edge = tiwi.view`
  h-full
  shrink-0

  ${{
    slides: `motion-resize`,
  }}
`;

// A pane narrower than its least width is being hidden: its content keeps that width and is cut.
const Clip = tiwi(Row)`
  w-full
  h-full
  overflow-hidden
`;

const Content = tiwi(Column)`
  grow
  h-full
  shrink-0

  ${{
    // The divider's room (Divider).
    sidebar: `pe-2.5`,
  }}
`;

// The room at the end of the pane it is in, as tall as a panel. The focus's ring is inside it:
// beside a panel there is no more room.
const Divider = tiwi.view`
  absolute
  top-0
  bottom-2
  end-0
  rounded-full
  corner-continuous
  cursor-col-resize
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    after: {
      panel: `w-2`,
      sidebar: `w-2.5`,
    },
  }}
`;

// A point in size, since what has none is not drawn, and has no place.
const WidthMark = tiwi(Draggable)`
  size-px
`;

//
// Component.
//

export const SplitView: FC<SplitViewProps> = props => {
  const { panes, testID, onResize, onCollapsedChange } = props;
  const name = `split${useId()}`;
  const rest = restIndex(panes);
  const layout = useRef<HostNode>(null);
  const isUnified = useWindowLayout() === "unified";
  const nodes = useRef(new Map<string, PaneNodes>()).current;
  const [held, setHeld] = useState<Held | undefined>(undefined);
  const isGone = (pane: SplitViewPane) => (held?.pane === pane.id ? held.width === 0 : !!pane.isCollapsed);
  // The first pane on a panel. With every sidebar before it gone, the window's edge stands there
  // (Edge), and the panes have that much less room.
  const firstPanel = panes.findIndex((p) => !p.isSidebar);
  const edgeOf = (all: readonly SplitViewPane[]) => (isUnified && firstPanel >= 0 && all.slice(0, firstPanel).every(isGone) ? TOOLBAR_INSET : 0);
  const edge = edgeOf(panes);
  // What the layout does by itself at every width of the window is only said anew once it rests: a
  // divider's place, value and limits. A press and a key ask for the room as it is then.
  const settledWidth = useViewSize(layout, { when: "settled" })?.width ?? 0;
  const roomIn = (width: number, taken: number) => Math.max(0, width - taken);
  const settledRoom = roomIn(settledWidth, edge);
  const roomNow = () => roomIn((layout.current && native.rect(layout.current)?.[2]) || settledWidth, edge);

  // Which panes were hidden at the last render, and the slide that a change of it starts. A drag's
  // release says its own change here, so nothing slides after it.
  const [hidden, setHidden] = useState(() => hiddenOf(panes));
  const [sliding, setSliding] = useState<readonly string[]>([]);
  const changed = panes.filter((p) => !!p.isCollapsed !== !!hidden[p.id]).map((p) => p.id);
  if (!held && changed.length > 0) {
    setHidden(hiddenOf(panes));
    setSliding(changed);
  }
  useEffect(() => {
    if (sliding.length > 0) {
      const timer = setTimeout(() => setSliding([]), SLIDE_MS);
      return () => clearTimeout(timer);
    }
  }, [sliding]);

  const nodesOf = (pane: SplitViewPane): PaneNodes => {
    const known = nodes.get(pane.id) ?? { content: createRef<HostNode>(), divider: createRef<HostNode>() };
    nodes.set(pane.id, known);
    return known;
  };

  // The pane that has the keyboard's focus in it, and the one whose divider has it. When that pane is
  // hidden, the focus goes to the pane that takes the rest: to the element that the app names there,
  // or else to the first thing that takes it.
  const focusedPane = useRef<string | undefined>(undefined);
  const focusedDivider = useRef<string | undefined>(undefined);
  useLayoutEffect(() => {
    const had = focusedDivider.current ?? focusedPane.current;
    if (!held && panes.some((p) => p.id === had && p.isCollapsed)) {
      focusedPane.current = undefined;
      focusedDivider.current = undefined;
      const { content } = nodesOf(panes[rest]), target = panes[rest].focusTarget?.current;
      const isNamed = !!target && isInside(target, content.current);
      void native.focusFirst(isNamed ? target : content).then((isFound) => isFound || !isNamed || native.focusFirst(content));
    }
  }, [panes, held]);

  // A pane before the one that takes the rest has its divider at its end, and one after it at its
  // start: the mark that is dragged goes with the pane's width, or against it.
  const isShown = (pane: SplitViewPane) => !pane.isCollapsed || held?.pane === pane.id;
  const way = (index: number) => (index < rest ? 1 : -1);
  const limitsOf = (index: number, room: number) => (held?.pane === panes[index].id ? held : widthLimits(panes, index, room));

  const settle = (index: number, width: number, room: number) => {
    const pane = panes[index], isCollapsed = width === 0;
    if (isCollapsed !== !!pane.isCollapsed) {
      onCollapsedChange?.(pane.id, isCollapsed);
    }
    if (!isCollapsed) {
      tell(pane.id, keptSize(panes, index, room, width), otherSizes(panes, index, room, width));
    }
  };
  const tell = (pane: string, size: number, others: KeptSizes) => {
    const also = Object.entries(others).map(([i, s]) => [panes[Number(i)].id, s] as const);
    onResize?.(pane, size, also.length > 0 ? Object.fromEntries(also) : undefined);
  };
  const even = (index: number, before: number) => {
    const sizes = evenSizes(panes, before, roomNow());
    const places = Object.keys(sizes).map(Number);
    if (places.length === 0) {
      return;
    }
    const first = places.includes(index) ? index : places[0];
    const { [first]: size, ...others } = sizes;
    // They move there as a hidden one does (motion-resize; at once under Reduce Motion).
    setSliding(places.map((i) => panes[i].id));
    tell(panes[first].id, size, others);
  };
  const onDrag = (index: number, e: DragEvent) => {
    if (e.phase === "down") {
      const room = roomNow(), limits = widthLimits(panes, index, room);
      const isAmongShares = panes[index].share !== undefined && panes.filter((p) => p.share !== undefined).length > 1;
      const beside = isAmongShares ? partnerOf(panes, index) : undefined;
      const partner = beside === undefined ? undefined : { pane: panes[beside].id, total: limits.width + drawnWidths(panes, room)[beside] };
      setSliding([]);
      setHeld({ ...limits, pane: panes[index].id, start: limits.width, origin: e.placed[0] - way(index) * limits.width, partner });
      return;
    }
    if (!held) {
      return;
    }
    const width = Math.max(0, way(index) * (e.placed[0] - held.origin));
    if (e.phase === "move") {
      setHeld({ ...held, width });
      return;
    }
    setHeld(undefined);
    // Back where it began is no change: in a narrow window the width kept is another one.
    if (!e.isCanceled && Math.round(width) !== Math.round(held.start)) {
      // Hidden from among shares, the others divide its room anew: that slides.
      if (!held.partner || width > 0) {
        setHidden((all) => ({ ...all, [panes[index].id]: width === 0 }));
      }
      settle(index, width, roomNow());
    }
  };

  // A divider says the width of the pane before it, whichever of the two it changes: the keys toward
  // the end move it that way, and the number goes up.
  const said = (index: number, before: number, room: number) => {
    const { width, min, max } = limitsOf(index, room), drawn = drawnWidths(panes, room);
    const v = index === before ? width : drawn[before] - (width - drawn[index]);
    const [back, on] = index === before ? [width - min, max - width] : [max - width, width - min];
    return { v, min: Math.min(v, v - back), max: Math.max(v, v + on) };
  };
  const onAdjust = (index: number, before: number, e: AdjustEvent) => {
    const room = roomNow(), { v, min, max } = said(index, before, room);
    const asked = e.limit === "min" ? min : e.limit === "max" ? max : e.value ?? v + (e.step ?? 0);
    const travel = Math.min(max, Math.max(min, asked)) - v;
    // What moves nothing says nothing, as with a drag.
    if (travel !== 0) {
      settle(index, widthLimits(panes, index, room).width + way(index) * travel, room);
    }
  };

  // What the user drags to change a pane's width.
  const mark = (index: number) => {
    const pane = panes[index], isHeld = held?.pane === pane.id;
    const { width, min, max } = limitsOf(index, settledRoom);
    const place = (w: number) => (isHeld ? held.origin : index < rest ? 0 : settledRoom) + way(index) * w;
    return (
      <WidthMark
        key={`${pane.id}-mark`}
        place={[place(width), 0]}
        handle={nodesOf(pane).divider}
        constraints={[
          axis("x"),
          within({ x: index < rest ? [place(min), place(max)] : [place(max), place(min)] }),
          ...(pane.isCollapsible ? [stops([place(0)], { distance: pane.minWidth / 2, measure: "pointer" })] : []),
        ]}
        drives={{ name: `${name}-${pane.id}`, at: way(index) * (isHeld ? width : pane.isCollapsed ? 0 : pane.width ?? width) }}
        onDrag={(e) => onDrag(index, e)}
      />
    );
  };

  // The divider at the end of the pane `before`: that pane's own, or past the pane that takes the
  // rest, the next one's that is shown.
  const divider = (before: number) => {
    const index = before < rest ? before : panes.findIndex((p, i) => i > before && isShown(p));
    if (index < 0 || !isShown(panes[before])) {
      return undefined;
    }
    const pane = panes[index], { label: title } = panes[before];
    const { v, min, max } = said(index, before, settledRoom);
    const hide = pane.isCollapsible ? () => onCollapsedChange?.(pane.id, true) : undefined;
    // Two panes by share, the one that takes the rest among them.
    const beside = panes.find((p, i) => i > before && isShown(p));
    const isBetweenShares = panes[before].width === undefined && !!beside && beside.width === undefined;
    const press = hide ?? (isBetweenShares ? () => even(index, before) : undefined);
    return (
      <Divider
        key={`${pane.id}-divider`}
        ref={nodesOf(pane).divider}
        role="separator"
        aria-label={t`${title} Width`}
        $after={panes[before].isSidebar ? "sidebar" : "panel"}
        range={{ v: Math.round(v), min: Math.round(min), max: Math.round(max) }}
        onAdjust={(e: AdjustEvent) => onAdjust(index, before, e)}
        keys={press && DIVIDER_KEYS}
        onKeyDown={(e: KeyDownEvent) => {
          if (e.key === "Enter") {
            press?.();
          }
        }}
        onDoublePress={press}
        onFocus={() => { focusedDivider.current = pane.id; }}
        onBlur={() => { focusedDivider.current = undefined; }}
        testID={testID && `${testID}-divider-${pane.id}`}
      />
    );
  };

  const of = weights(panes);
  const sizeStyle = (pane: SplitViewPane, index: number) => {
    if (held?.pane === pane.id) {
      return { w: held.width, shrink: 0, min_w: 0 };
    }
    if (held?.partner?.pane === pane.id) {
      return { w: held.partner.total - held.width, shrink: 0, min_w: 0 };
    }
    if (pane.isCollapsed) {
      return { w: 0, min_w: 0 };
    }
    return pane.width === undefined
      ? { w: 0, grow: WHOLE * of[index], min_w: pane.minWidth }
      : { w: pane.width, shrink: GIVES_WAY ** index, min_w: pane.minWidth };
  };

  return (
    <Layout ref={layout} role="none" testID={testID}>
      {panes.flatMap((pane, i) => {
        const isHeld = held?.pane === pane.id;
        const isSliding = sliding.includes(pane.id);
        const isLeaving = isSliding && !!pane.isCollapsed;
        // One that leaves keeps the width it had, and is cut.
        const before = isLeaving ? panes.map((p) => (p === pane ? { ...p, isCollapsed: false } : p)) : undefined;
        const width = before ? drawnWidths(before, roomIn(settledWidth, edgeOf(before)))[i] : "full";
        // A width can be bound at rest; a share is a width only while it is dragged.
        // The partner's follows the same value, the other way.
        const partner = held?.partner?.pane === pane.id ? held : undefined;
        const source = partner?.pane ?? pane.id;
        const towards = way(partner ? panes.findIndex((p) => p.id === partner.pane) : i);
        const out: [number, number] = partner?.partner ? [partner.partner.total, partner.partner.total - towards] : [0, towards];
        const isBound = isHeld || !!partner || (pane.width !== undefined && !isSliding);
        const frame = (
          <Frame
            key={pane.id}
            role="none"
            $slides={sliding.length > 0}
            style={sizeStyle(pane, i)}
            bind={isBound ? [{ p: "w", src: `${name}-${source}`, i: [0, 1], o: out, extend: true }] : undefined}
            onFocusWithin={(isWithin: boolean) => {
              if (isWithin) {
                focusedPane.current = pane.id;
              } else if (focusedPane.current === pane.id) {
                focusedPane.current = undefined;
              }
            }}
            testID={testID && `${testID}-${pane.id}`}
          >
            {divider(i)}
            <Clip role="none">
              {/* Hidden, it keeps its state (a list's place), and the keyboard does not reach it. */}
              <Activity mode={isShown(pane) || isLeaving ? "visible" : "hidden"}>
                <Content ref={nodesOf(pane).content} role="none" $sidebar={pane.isSidebar} style={{ min_w: pane.minWidth, w: width }}>
                  <PaneMarginContext.Provider value={!!pane.isSidebar}>
                    {pane.isSidebar ? pane.content : <WindowContent testID={testID && `${testID}-${pane.id}-panel`}>{pane.content}</WindowContent>}
                  </PaneMarginContext.Provider>
                </Content>
              </Activity>
            </Clip>
          </Frame>
        );
        return isUnified && i === firstPanel
          ? [<Edge key={`${name}-edge`} role="none" $slides={sliding.length > 0} style={{ w: edge }} />, frame]
          : [frame];
      })}
      {panes.flatMap((_, i) => (i === rest ? [] : [mark(i)]))}
    </Layout>
  );
};
