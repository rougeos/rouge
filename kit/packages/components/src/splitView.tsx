// The split view: panes side by side, each but one with a divider at its end that the user drags.
//
//   <SplitView
//     panes={[
//       { id: "places", label: t`Places`, width: widths.places, minWidth: 160, isCollapsible: true, isCollapsed: isHidden, content: <Sidebar … /> },
//       { id: "files", label: t`Files`, width: widths.files, minWidth: 260, isPanel: true, content: <Table … /> },
//       { id: "preview", label: t`Preview`, minWidth: 320, isPanel: true, content: <Preview … /> },
//     ]}
//     onResize={(pane, width) => setWidth(pane, width)}
//     onCollapsedChange={(pane, isCollapsed) => setHidden(isCollapsed)}
//   />
//
// One pane has no width: it takes the rest. The widths are the app's, and are the ones the person
// prefers: it is told of a new one once, at the release (D501). In a window too narrow for them the
// panes are drawn narrower, the one beside the rest first, and the preferred widths stay.
//
// A pane that is a panel is drawn on one, as `WindowContent` draws it: rounded, inset from the
// window's edges. Between two panels is the window's own margin (8 pt), and that gap is the divider:
// it draws nothing but the focus's ring. A sidebar is no panel: it lies on the window's material,
// and its divider is the room between its items and the panel beside it. Its scroll bar is in that
// room too: while the bar shows, the divider is only on the panel's edge, and the bar is the
// pointer's. A hidden pane leaves no gap: the next panel
// takes its place, inset at the window's start.
//
// Hidden or shown by a key, a double press on its divider or the app, a pane slides: the panes after
// it move over it, or away from it, on the standard's Resize. A drag has already moved them.
//
// A list of panes and not children, as the table's columns are: a divider is drawn by the pane
// after the one it resizes, since it lies over the start of that pane and elements paint in tree
// order, so each pane must know the one before it.
//
// A pane's width is bound to a value that a Draggable drives (docs/drags.md), so that it follows
// the pointer in the frame of the input. As in the table, what is dragged draws nothing (WidthMark):
// its place is the pane's width, and its handle is the divider.
import { axis, native, stops, within, type AdjustEvent, type DragEvent, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Activity, createRef, useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { Column } from "./column.tsx";
import { Draggable } from "./draggable.tsx";
import { Row } from "./row.tsx";
import { widthLimits } from "./split-widths.ts";
import { useInWindowCard, useWindowLayout, PaneScrolledContext, WindowAloneContext } from "./window-context.ts";
import { WindowContent } from "./windowContent.tsx";

//
// Types.
//

export interface SplitViewPane {
  readonly id: string;
  /** Names its divider for assistive technology ("Places Width"). Never drawn. */
  readonly label: Text;
  /** The width the person prefers, in points. Exactly one pane has none: it takes the rest. */
  readonly width?: number;
  readonly minWidth: number;
  readonly maxWidth?: number;
  /** Dragged well below its least width, it is hidden. */
  readonly isCollapsible?: boolean;
  readonly isCollapsed?: boolean;
  /** Its content is on a rounded panel of its own, whose gap to the next one is in its width. */
  readonly isPanel?: boolean;
  readonly content: ReactNode;
}

/** A drag under way, in points: the width the pane had as drawn, its width now, its limits, and
 *  how far the mark's place was from the width drawn (a window too narrow for the preferred one). */
interface Held {
  readonly pane: string;
  readonly start: number;
  readonly width: number;
  readonly min: number;
  readonly max: number;
  readonly shift: number;
}

/** Which panes are hidden, by their ids. */
type Hidden = Readonly<Record<string, boolean>>;

interface PaneNodes {
  readonly frame: RefObject<HostNode | null>;
  readonly divider: RefObject<HostNode | null>;
}

//
// Constants.
//

/** How much more readily each pane gives way than the one before it, in a window too narrow. */
const GIVES_WAY = 1000;

/** On a divider: hides its pane, if it can be hidden. */
const HIDE_KEYS = ["Enter"];

/** After this a slide is at rest: 1.5 times the 0.3 s of Resize (docs/motion.md), and a little. Only
 *  then does a pane that left stop being drawn; later than needed is not seen. */
const SLIDE_MS = 500;

/** How long a sidebar's scroll bar is taken to show after its list moved: its longest hold and its
 *  fade (design/theme.css, `--scroll-bar-hold-glide` and `--scroll-bar-fade-out`). */
const BAR_MS = 950;

/** The room between a sidebar's items and the panel beside it, in points: the scroll bar's too. */
const MARGIN = 10;

let splitCount = 0;

const hiddenOf = (panes: readonly SplitViewPane[]): Hidden => Object.fromEntries(panes.map((p) => [p.id, !!p.isCollapsed]));

//
// Props.
//

export interface SplitViewProps {
  readonly panes: readonly SplitViewPane[];
  readonly testID?: string;
  /** The person gave a pane another width: once, at the release, and at each key. */
  readonly onResize?: (pane: string, width: number) => void;
  /** The person hid a pane or brought it back with its divider. */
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
`;

// The divider of the pane before: the whole gap between two panels, or 7 pt centered on the line
// between the two panes. The focus's ring is inside it: beside a panel there is no more room.
const Divider = tiwi.view`
  absolute
  top-0
  rounded-full
  cursor-col-resize
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    place: {
      gap: `
        bottom-2
        -start-2
        w-2
      `,
      line: `
        bottom-0
        -start-1
        w-[7px]
      `,
      // Between a sidebar's items and the panel.
      margin: `
        bottom-2
        -start-2.5
        w-2.5
      `,
      // The same while the sidebar's scroll bar shows, which ends 3 pt before the panel.
      edge: `
        bottom-2
        -start-0.75
        w-1.5
      `,
    },
  }}
`;

// Over the last point of the pane before. Two cards have a gap between them, and no line.
const Line = tiwi.view`
  absolute
  top-0
  bottom-0
  start-[3px]
  w-px
  bg-line-0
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
  const windowLayout = useWindowLayout();
  const isInCard = useInWindowCard();
  const hasLines = windowLayout === "divided" || isInCard;
  const name = useRef(`split-${++splitCount}`).current;
  const [held, setHeld] = useState<Held | undefined>(undefined);
  // The window may have another size since the last render: the divider that takes the focus says its
  // width and limits anew.
  const [, setFocusCount] = useState(0);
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
  // The sidebar whose scroll bar shows. It stays as long as the pointer is on it, as the bar does.
  const [scrolled, setScrolled] = useState<string | undefined>(undefined);
  const pointer = useRef<number | undefined>(undefined);
  const barTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(barTimer.current), []);
  const onScrolled = (pane: string) => {
    setScrolled(pane);
    clearTimeout(barTimer.current);
    barTimer.current = setTimeout(() => {
      const frame = nodes.get(pane)?.frame.current;
      const box = frame && native.rect(frame);
      const x = pointer.current;
      if (box && x !== undefined && x >= box[0] + box[2] - 2 * MARGIN && x < box[0] + box[2]) {
        onScrolled(pane);
        return;
      }
      pointer.current = undefined;
      setScrolled(undefined);
    }, BAR_MS);
  };
  const layout = useRef<HostNode>(null);
  const nodes = useRef(new Map<string, PaneNodes>()).current;

  // The pane that has the keyboard's focus in it, and the one whose divider has it (which is drawn
  // in the next pane). When that pane is hidden, the focus goes to what takes it at the start in the
  // pane that takes the rest (a table's or a field's `shouldAutoFocus`). Where nothing there asks
  // for it, the focus is on nothing, and Tab starts from the window's first control.
  const focusedPane = useRef<string | undefined>(undefined);
  const focusedDivider = useRef<string | undefined>(undefined);
  useLayoutEffect(() => {
    const had = focusedDivider.current ?? focusedPane.current;
    if (held || !panes.some((p) => p.id === had && p.isCollapsed)) {
      return;
    }
    focusedPane.current = undefined;
    focusedDivider.current = undefined;
    const rest = panes.find((p) => p.width === undefined);
    const frame = rest && nodesOf(rest).frame.current;
    if (frame) {
      native.focusStart(frame);
    }
  }, [panes, held]);

  const nodesOf = (pane: SplitViewPane): PaneNodes => {
    const known = nodes.get(pane.id) ?? { frame: createRef<HostNode>(), divider: createRef<HostNode>() };
    nodes.set(pane.id, known);
    return known;
  };
  const shownWidth = (pane: SplitViewPane) =>
    held?.pane === pane.id ? held.width : pane.isCollapsed ? 0 : pane.width ?? 0;
  // As drawn, and between what it may go, in the room of the last frame. Before the first one, the
  // preferred widths.
  const measured = (pane: SplitViewPane) => {
    const room = layout.current && native.rect(layout.current)?.[2];
    return widthLimits(panes, panes.indexOf(pane), room ?? Infinity);
  };

  const settle = (pane: SplitViewPane, width: number) => {
    const isCollapsed = width === 0;
    if (isCollapsed !== !!pane.isCollapsed) {
      onCollapsedChange?.(pane.id, isCollapsed);
    }
    if (!isCollapsed && Math.round(width) !== pane.width) {
      onResize?.(pane.id, Math.round(width));
    }
  };
  const onDrag = (pane: SplitViewPane, e: DragEvent) => {
    if (e.phase === "down") {
      const { width, min, max } = measured(pane);
      setSliding([]);
      setHeld({ pane: pane.id, start: width, width, min, max, shift: shownWidth(pane) - width });
      return;
    }
    if (!held) {
      return;
    }
    const width = Math.max(0, e.placed[0] - held.shift);
    if (e.phase === "move") {
      setHeld({ ...held, width });
      return;
    }
    setHeld(undefined);
    // Back where it began is no change: in a narrow window the preferred width is another one.
    if (!e.isCanceled && Math.round(width) !== Math.round(held.start)) {
      setHidden((all) => ({ ...all, [pane.id]: width === 0 }));
      settle(pane, width);
    }
  };
  const onAdjust = (pane: SplitViewPane, e: AdjustEvent) => {
    const { width, min, max } = measured(pane);
    const asked = e.limit === "min" ? min : e.limit === "max" ? max : e.value ?? width + (e.step ?? 0);
    const next = Math.min(max, Math.max(min, asked));
    // What moves nothing says nothing: in a narrow window the preferred width is another one.
    if (next !== width) {
      settle(pane, next);
    }
  };

  // What the user drags to change a pane's width, and the divider it is dragged by.
  const mark = (pane: SplitViewPane) => {
    const { min, max, shift } = held?.pane === pane.id ? held : { min: pane.minWidth, max: pane.maxWidth, shift: 0 };
    return (
      <WidthMark
        key={`${pane.id}-mark`}
        place={[shownWidth(pane) + shift, 0]}
        handle={nodesOf(pane).divider}
        constraints={[
          axis("x"),
          within({ x: [min + shift, max === undefined ? undefined : max + shift] }),
          ...(pane.isCollapsible ? [stops([shift], { distance: pane.minWidth / 2, measure: "pointer" })] : []),
        ]}
        drives={{ name: `${name}:${pane.id}`, at: shownWidth(pane) }}
        onDrag={(e) => onDrag(pane, e)}
      />
    );
  };
  const divider = (pane: SplitViewPane, place: "gap" | "line" | "margin" | "edge") => {
    const { width, min, max } = held?.pane === pane.id ? held : measured(pane);
    return (
      <Divider
        ref={nodesOf(pane).divider}
        role="separator"
        aria-label={t`${pane.label} Width`}
        $place={place}
        range={{ v: Math.round(width), min: Math.min(min, Math.round(width)), max: Number.isFinite(max) ? Math.round(max) : Math.round(width) }}
        onAdjust={(e: AdjustEvent) => onAdjust(pane, e)}
        keys={pane.isCollapsible ? HIDE_KEYS : undefined}
        onKeyDown={(e: KeyDownEvent) => {
          if (e.key === "Enter") {
            onCollapsedChange?.(pane.id, true);
          }
        }}
        onDoublePress={pane.isCollapsible ? () => onCollapsedChange?.(pane.id, true) : undefined}
        onFocus={() => {
          focusedDivider.current = pane.id;
          setFocusCount((n) => n + 1);
        }}
        onBlur={() => { focusedDivider.current = undefined; }}
        testID={testID && `${testID}-divider-${pane.id}`}
      >
        {hasLines ? <Line role="none" /> : undefined}
      </Divider>
    );
  };

  return (
    <Layout
      ref={layout}
      measure
      role="none"
      testID={testID}
      onPointerMove={scrolled === undefined ? undefined : (at) => { pointer.current = at.x; }}
    >
      {panes.map((pane, i) => {
        const before = panes[i - 1];
        const place = hasLines || !pane.isPanel ? "line" : before?.isPanel ? "gap" : scrolled === before?.id ? "edge" : "margin";
        const isHeld = held?.pane === pane.id;
        const isWhole = !isHeld && !pane.isCollapsed;
        const isSliding = sliding.includes(pane.id);
        const isLeaving = isSliding && !!pane.isCollapsed;
        const content = pane.isPanel ? <WindowContent testID={testID && `${testID}-${pane.id}-panel`}>{pane.content}</WindowContent> : pane.content;
        return (
          <Frame
            key={pane.id}
            ref={nodesOf(pane).frame}
            role="none"
            $slides={sliding.length > 0}
            style={pane.width === undefined
              ? { w: 0, grow: 1, min_w: pane.minWidth }
              : { w: shownWidth(pane), shrink: isHeld ? 0 : GIVES_WAY ** i, min_w: isWhole ? pane.minWidth : 0 }}
            bind={pane.width === undefined || isSliding ? undefined : [{ p: "w", src: `${name}:${pane.id}`, i: [0, 1], o: [0, 1], extend: true }]}
            onFocusWithin={(isWithin: boolean) => {
              if (isWithin) {
                focusedPane.current = pane.id;
              } else if (focusedPane.current === pane.id) {
                focusedPane.current = undefined;
              }
            }}
            testID={testID && `${testID}-${pane.id}`}
          >
            <Clip role="none">
              {/* Hidden, it keeps its state (a list's place), and the keyboard does not reach it. */}
              <Activity mode={isWhole || isHeld || isLeaving ? "visible" : "hidden"}>
                <Content role="none" style={{ min_w: pane.minWidth, w: isLeaving ? pane.width : "full" }}>
                  <WindowAloneContext.Provider value={panes.slice(0, i).every((p) => p.width !== undefined && shownWidth(p) === 0)}>
                    <PaneScrolledContext.Provider value={hasLines || pane.isPanel ? undefined : () => onScrolled(pane.id)}>
                      {content}
                    </PaneScrolledContext.Provider>
                  </WindowAloneContext.Provider>
                </Content>
              </Activity>
            </Clip>
            {before && before.width !== undefined && (!before.isCollapsed || held?.pane === before.id) ? divider(before, place) : undefined}
          </Frame>
        );
      })}
      {panes.filter((p) => p.width !== undefined).map(mark)}
    </Layout>
  );
};
