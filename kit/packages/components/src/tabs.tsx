// Tabs: a window's open documents or sessions, side by side, each one closable (T2814; the owner,
// 2026-12-30: "We should have a standard tabs control, animated on new tab."). Not a segmented
// control, which picks one of a few fixed choices: tabs come and go while the person works.
//
// The app owns the list, the selection and what each tab holds. The control draws the tabs and says
// when one is picked, closed or asked for. It reads what changed from the list itself:
// - tabs added: each grows from no width while the others make room;
// - tabs removed: the reverse;
// - none of the old tabs left (another session), or tabs added and removed at once, or a new
//   order: drawn as it is, with no motion.
// Selecting another tab changes at once: the raised look is drawn in that tab, and goes with it as
// the tabs move. A change that comes while another plays turns it from where it is drawn. With
// Reduce Motion nothing moves. Only a change of the tabs moves them: at any other time they carry no
// motion, so a window made narrower or wider has each tab at its place at once.
//
// The row lies on a light track. A tab's icon is at its start and its name centered; under the
// pointer the close button comes at its end, and a tab that is not selected has its name and icon
// in the primary ink: no fill behind it, and no look of the button's own (the owner, 2026-12-31: "D
// + Track behind the tabs", "on hover for D, let's brighten the text"). The button is as a sidebar
// row's action, 22pt with a 14pt cross in a 28pt tab, 3pt from the tab's drawn top, bottom and end
// in every size. A tab has a box of that size at each end for what the app shows there: its icon or
// a picture at the start, a mark such as a bell at the end, which gives its place to the button
// under the pointer. The words keep both boxes clear, filled or not, so that nothing moves. The ink
// and the button fade together, coming and going: docs/motion.md, State. Selecting is still at
// once.
//
// While it grows or shrinks, a tab shows no name that it would cut: a new tab's name and icon come
// in once there is room for them, and a closed tab's are gone as it starts to close.
//
// Tabs share the control's width equally, down to a least width; then they scroll, fading toward
// an end that has more, and the selected one is kept in view, clear of the fade. One tab stop for
// the list; the arrows pick the neighbor, and Delete closes.
//
// The app may keep a tab it was asked to close, or close it later (it asks the person first): the
// focus moves only when the tab has gone, to the selected tab, or to the New button.
import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { plus, x, type Icon as IconData } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { native, notifyOnNextCommit, useIsMotionReduced, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon, IconContext } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { useOnMaterial } from "./material-context.ts";
import { Pressable } from "./pressable.tsx";
import { SCALE, useControlSize, useMetrics, type ControlSize } from "./scale.ts";

//
// Types.
//

export interface TabItem {
  readonly id: string;
  /** What the tab is called: cut with an ellipsis where it is too long. */
  readonly title: Text;
  readonly icon?: IconData;
  /** Drawn at the start instead of `icon`: a page's own picture, a spinner. At most as large as the
   *  close button, 22pt in a 28pt tab. An icon in it takes the tab's size, and its ink unless it
   *  has a color of its own. */
  readonly leading?: ReactNode;
  /** Drawn at the end, as large at most: a bell, a dot, a speaker. It gives its place to the close
   *  button while the pointer is on a tab that can be closed. */
  readonly trailing?: ReactNode;
  /** What `leading` and `trailing` show, in words for a screen reader, which sees neither: pass it
   *  whenever one of them says something that the title does not ("Playing Sound", "Running"). */
  readonly description?: Text;
}

// A tab as drawn. A closed one is drawn until it has shrunk to nothing: first as it stood, for the
// frame in which the row is read, then shrinking, with nothing in it.
interface Shown {
  readonly tab: TabItem;
  readonly isGone: boolean;
  /** A closed tab that has begun to shrink. */
  readonly isShrinking?: boolean;
  /** Added to a row that was drawn: what it holds comes in once it has room. */
  readonly isNew?: boolean;
}

interface Room {
  readonly before: number;
  /** The width the row of tabs is held at. */
  readonly width: number;
}

interface Drawn {
  /** The ids the app gave. */
  readonly ids: readonly string[];
  readonly shown: readonly Shown[];
  /** Added, and still at no width: they grow once that has been drawn. */
  readonly entering: readonly string[];
  /** Room before the first tab, which lets tabs that scroll move with the rest (see the effects). */
  readonly room?: Room;
  /** Where the row is scrolled to in the commit that brings it. */
  readonly scroll?: number;
  /** A change of the tabs is being shown: what it moves, moves. */
  readonly isMoving?: boolean;
  /** This commit lands with no motion: it changes what is scrolled, not what is seen. */
  readonly isLanding?: boolean;
  /** Another one for another list: its tabs are new elements, so nothing travels to them. */
  readonly list: number;
}

//
// Constants.
//

// Longer than the standard's Resize takes to come to rest (0.3 s spring, docs/motion.md).
const CLOSED_AFTER_MS = 500;

// How long the move waits for the frame before it, in a window that draws none.
const DRAWN_WITHIN_MS = 100;

const LEAST_WIDTH = 100;

// What the scroll area keeps at each side of the tabs, inside its clip, for the raised look's
// shadow: the same as Bleed's px and Scroller's -mx.
const SHADOW_SIDE = 2;
// And above and below them, for Bleed's py and Scroller's -my.
const SHADOW_TOP = 4;

// The close button's space to the tab's drawn top, bottom and start. Its side follows from the tab's
// height, and in a 28pt tab is a sidebar row's action's (sidebar.tsx), as is its cross.
const CLOSE_GAP = 3;
const CROSS = 14;
const SMALL_CROSS = 12;
// An icon in a tab's boxes at its start and end, in every size.
const ICON_SIDE = 14;
const ICON_STROKE = 1.75;

// How long the elements the pointer changes keep their motion: longer than State takes to come to
// rest. Not for ever, or a window made narrower would see them glide to their new places.
const FADED_AFTER_MS = 500;

/** Previews only, while the owner chooses (T2814): what the pointer changes is there at once. */
export const TabsInstantHoverContext = createContext(false);

//
// Props.
//

export interface TabsProps {
  /** The tab list's accessible name. */
  readonly label: Text;
  readonly tabs: readonly TabItem[];
  readonly selected: string;
  /** The control scale (scale.ts). */
  readonly size?: ControlSize;
  /** A lone tab is not drawn; the New button stays. */
  readonly isHiddenWhenAlone?: boolean;
  readonly testID?: string;
  readonly onSelect: (id: string) => void;
  /** Without it no tab can be closed. `next` is the tab to select if the closed one was the
   *  selected one: the one after it, or else the one before. */
  readonly onClose?: (id: string, next: string | undefined) => void;
  /** Without it there is no New button. */
  readonly onNew?: () => void;
}

//
// Style.
//

const Strip = tiwi.view`
  flex
  flex-row
  flex-1
  items-center
  gap-1
  min-w-0
`;

// Larger than the tabs by the shadow's room, and pulled back by as much, so that nothing moves.
const Scroller = tiwi.scroll`
  flex-1
  min-w-0
  -mx-0.5
  -my-1
  scroll-fade
  scroll-fade-min-0
`;

const Bleed = tiwi.view`
  flex
  flex-row
  shrink-0
  min-w-full
  px-0.5
  py-1
`;

const Content = tiwi.view`
  relative
  flex
  flex-row
  items-stretch
  min-w-full
  shrink-0
`;

const UnderRow = tiwi.view`
  absolute
  inset-0
  flex
  flex-row
  items-stretch
`;

const Room = tiwi.view`
  shrink-0

  ${{
    motion: {
      moving: `motion-resize`,
      still: ``,
    },
  }}
`;

// A tab's place, the same in the row of tabs and in the row under them. Its least width is in its
// style (LEAST_WIDTH).
const Place = tiwi.view`
  relative
  flex
  flex-row

  ${{
    clipped: `overflow-hidden`,
    width: {
      full: `flex-1`,
      none: `
        shrink-0
        w-0
      `,
    },
    motion: {
      moving: `motion-resize`,
      still: ``,
    },
  }}
`;

const Raised = tiwi.view`
  absolute
  inset-y-0
  start-px
  end-px
  corner-continuous
  bg-surface-1
  shadow-xs
  dark:bg-fill-4
  inactive:bg-fill-2
  inactive:shadow-none

  ${{
    unseen: `opacity-0`,
    motion: {
      moving: `motion-resize`,
      still: ``,
    },
    material: `
      bg-material-control
      dark:bg-material-control
      shadow-material-control
      inactive:bg-material-control
    `,
  }}
`;

// Where the focus goes when no tab is left to take it.
const NewSpot = tiwi.view`
  flex
  flex-row
  shrink-0
`;

const Separator = tiwi.view`
  absolute
  start-0
  top-1.5
  bottom-1.5
  w-px
  bg-line-2
`;

// Out of the layout, so that a long title makes no tab, and no row, wider than its share. Never of no
// width: a closing tab keeps a size, so that a dialog that asked can give it the focus back.
const TabFrame = tiwi(Pressable)`
  absolute
  top-0
  bottom-0
  start-px
  end-px
  min-w-px
  flex
  flex-row
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    press: `active:bg-fill-3`,
  }}
`;

// What a tab shows: its name, centered between the room at its ends, and a box at each end. A
// new tab's waits for its room: the tab is 9 tenths grown after 200 ms.
const Face = tiwi.view`
  absolute
  inset-0
  flex
  flex-row
  items-center
  justify-center

  ${{
    entering: `
      enter-fade
      enter-delay-200
    `,
  }}
`;

// The box at a tab's start and end, as large as the close button. It says the tab's ink for what
// the app draws in it.
const Spot = tiwi.view`
  absolute
  top-0
  flex
  flex-row
  items-center
  justify-center

  ${{
    side: {
      start: `start-0`,
      end: `end-0`,
    },
    ink: {
      primary: `text-primary`,
      secondary: `
        text-secondary
        inactive:text-secondary
      `,
      material: `text-secondary-material`,
    },
    unseen: `opacity-0`,
    fading: `motion-state`,
  }}
`;

// The words say their own color, and the icons theirs (IconContext): one that is only inherited
// lands at once, with no fade.
const Title = tiwi.text`
  min-w-0
  shrink
  text-xs
  truncate

  ${{
    ink: {
      primary: `text-primary`,
      secondary: `
        text-secondary
        inactive:text-secondary
      `,
      material: `text-secondary-material`,
    },
    fading: `motion-state`,
  }}
`;

const Track = tiwi.view`
  absolute
  inset-0
  corner-continuous
  bg-fill-1
`;

// The button's own box, placed by the tab's height.
const CloseSpot = tiwi.view`
  absolute
  top-0
  end-px
  flex
  flex-row
`;

const CloseButton = tiwi(Pressable)`
  flex
  flex-row
  items-center
  justify-center
  corner-continuous
  text-secondary
  active:bg-fill-4
`;

// The cross is what comes and goes: a button that is not drawn at all is gone for a screen reader.
const Cross = tiwi(Icon)`
  ${{
    unseen: `opacity-0`,
    fading: `motion-state`,
  }}
`;

//
// Component.
//

/** A window's tabs, with a button for a new one. */
export const Tabs: FC<TabsProps> = props => {
  const { label, tabs, selected, size, isHiddenWhenAlone, testID, onSelect, onClose, onNew } = props;
  const isMotionReduced = useIsMotionReduced();
  const isOnMaterial = useOnMaterial();
  const controlSize = useControlSize(size);
  const metrics = useMetrics(controlSize);
  // The button is as far from the top and the bottom of the tab's shape as from its end.
  const closeSide = metrics.height - 2 * CLOSE_GAP;
  // Where the words start and end, so that they are clear of the icon and the button, from the
  // shape, 1pt in.
  const closeRoom = CLOSE_GAP + closeSide + 2;
  const isHoverInstant = useContext(TabsInstantHoverContext);
  const [hovered, setHovered] = useState<string>();
  /** The pointer has just come to a tab or left one, with this tab selected. */
  const [fade, setFade] = useState<{ readonly selected: string }>();
  const strip = useRef<HostNode>(null);
  const nodes = useRef(new Map<string, HostNode>());
  const newSpot = useRef<HostNode>(null);
  /** The tab that has the focus. */
  const focused = useRef<string | undefined>(undefined);
  /** The tab Delete last asked to close. */
  const asked = useRef<string | undefined>(undefined);
  const scroller = useRef<HostNode>(null);
  const [drawn, setDrawn] = useState<Drawn>(() => ({
    ids: tabs.map(tab => tab.id), shown: tabs.map(tab => ({ tab, isGone: false })), entering: [], list: 0,
  }));

  const ids = tabs.map(tab => tab.id);
  const isSameList = ids.length === drawn.ids.length && ids.every((id, i) => id === drawn.ids[i]);
  if (!isSameList) {
    const added = ids.filter(id => !drawn.ids.includes(id));
    const removed = drawn.ids.filter(id => !ids.includes(id));
    const kept = drawn.ids.filter(id => ids.includes(id));
    const isReordered = ids.filter(id => drawn.ids.includes(id)).some((id, i) => id !== kept[i]);
    // The tab Delete asked about, alone: it is drawn as gone for a while whatever else holds, so
    // that a dialog that asked first has where to give the focus back to.
    const isAsked = added.length === 0 && removed.length === 1 && removed[0] === asked.current;
    const isAnother = !isAsked && (kept.length === 0 || (added.length > 0 && removed.length > 0) || isReordered);
    const given = new Map(tabs.map(tab => [tab.id, tab]));
    // A hidden lone tab comes back with the row: there is nothing to wait for.
    const wasAlone = !!isHiddenWhenAlone && drawn.ids.length === 1;
    let shown: Shown[];
    if (isAnother || (isMotionReduced && !isAsked)) {
      shown = tabs.map(tab => ({ tab, isGone: false }));
    } else {
      // What was drawn keeps its place, closed ones too; each new one goes after the one before it.
      shown = drawn.shown.map(item => {
        const tab = given.get(item.tab.id);
        return tab
          ? { tab, isGone: false, isNew: item.isNew && !wasAlone }
          : { tab: item.tab, isGone: true, isShrinking: isMotionReduced || item.isShrinking };
      });
      tabs.forEach((tab, i) => {
        if (!shown.some(item => item.tab.id === tab.id)) {
          const after = i === 0 ? -1 : shown.findIndex(item => item.tab.id === tabs[i - 1].id);
          shown.splice(after + 1, 0, { tab, isGone: false, isNew: true });
        }
      });
    }
    const entering = isAnother || isMotionReduced
      ? []
      : [...drawn.entering.filter(id => ids.includes(id)), ...added];
    // Room made for a tab still closing stays: taken away here, the row would jump.
    const held = isAnother || isMotionReduced ? undefined : drawn.room;
    setDrawn({
      ids, shown, entering, room: held,
      isMoving: !isAnother, list: drawn.list + (isAnother ? 1 : 0),
    });
  }
  // A move begins once the frame before it has been drawn: a new tab's place at no width, a closed
  // tab still whole.
  const isPending = drawn.entering.length > 0 || drawn.shown.some(item => item.isGone && !item.isShrinking);

  // What moves next waits for the frame before it. Where the tabs scroll, the row is also given room
  // before its first tab: the scroll position is put where it will end, which lands at once, and the
  // room then shrinks (a tab added) or grows (one closed) with the motion, so nothing jumps.
  useLayoutEffect(() => {
    if (!isPending) {
      return;
    }
    let isDone = false;
    let isCanceled = false;
    const move = async () => {
      if (isDone || isCanceled) {
        return;
      }
      isDone = true;
      const area = scroller.current ? (await native.rect(scroller.current))?.[2] ?? 0 : 0;
      const view = Math.max(0, area - 2 * SHADOW_SIDE);
      const at = scroller.current ? (await native.scroll(scroller.current))?.[0] ?? 0 : 0;
      if (isCanceled) {
        return;
      }
      const after = Math.max(view, drawn.ids.length * LEAST_WIDTH);
      const before = Math.max(view, drawn.shown.filter(item => !item.isShrinking && !drawn.entering.includes(item.tab.id)).length * LEAST_WIDTH);
      const grow = () => setDrawn(last => ({
        ...last,
        isLanding: false,
        scroll: undefined,
        room: undefined,
        entering: last.entering.filter(id => !drawn.entering.includes(id)),
      }));
      const added = drawn.entering.length;
      const isAppended = added > 0 && drawn.shown.slice(-added).every(item => drawn.entering.includes(item.tab.id));
      const ahead = after - view - at;
      if (isAppended && ahead > 0 && scroller.current) {
        setDrawn(last => ({ ...last, isLanding: true, scroll: after - view, room: { before: ahead, width: before + ahead } }));
        void notifyOnNextCommit().then(grow);
        setTimeout(grow, DRAWN_WITHIN_MS);
        return;
      }
      // A tab added while one closes in a scrolled row: the row is where it will end already, and the
      // room goes back as the new tab grows.
      if (added > 0 && drawn.room) {
        const { width } = drawn.room;
        setDrawn(last => ({ ...last, room: { before: 0, width }, entering: last.entering.filter(id => !drawn.entering.includes(id)) }));
        return;
      }
      if (added > 0) {
        grow();
        return;
      }
      const past = at - (after - view);
      setDrawn(last => ({
        ...last,
        room: past > 0 ? { before: past, width: at + view } : undefined,
        shown: last.shown.map(item => item.isGone ? { ...item, isShrinking: true } : item),
      }));
    };
    void notifyOnNextCommit().then(move);
    const timer = setTimeout(move, DRAWN_WITHIN_MS);
    return () => {
      isCanceled = !isDone;
      clearTimeout(timer);
    };
  }, [drawn.ids]);

  // Closed tabs that have shrunk to nothing go, and the room made for them with them.
  useEffect(() => {
    if (!drawn.shown.some(item => item.isShrinking)) {
      return;
    }
    const timer = setTimeout(async () => {
      const at = drawn.room && scroller.current ? (await native.scroll(scroller.current))?.[0] ?? 0 : undefined;
      setDrawn(last => ({
        ...last,
        isLanding: !!last.room,
        scroll: at === undefined || !last.room ? undefined : Math.max(0, at - last.room.before),
        room: undefined,
        shown: last.shown.filter(item => !item.isGone),
      }));
    }, CLOSED_AFTER_MS);
    return () => clearTimeout(timer);
  }, [drawn.shown]);

  // The motion is taken off once it has come to rest.
  useEffect(() => {
    if (!drawn.isMoving || isPending) {
      return;
    }
    const timer = setTimeout(() => setDrawn(last => ({ ...last, isMoving: false })), CLOSED_AFTER_MS);
    return () => clearTimeout(timer);
  }, [drawn.isMoving, drawn.shown, drawn.entering, isPending]);

  useEffect(() => {
    if (!fade) {
      return;
    }
    const timer = setTimeout(() => setFade(undefined), FADED_AFTER_MS);
    return () => clearTimeout(timer);
  }, [fade]);

  useLayoutEffect(() => {
    if (drawn.scroll !== undefined && scroller.current) {
      native.scrollTo(scroller.current, drawn.scroll, 0);
    }
  }, [drawn.scroll]);

  const focusOn = (next: string | undefined) => {
    const isLone = !!isHiddenWhenAlone && tabs.length === 1;
    const isThere = tabs.some(tab => tab.id === next);
    const node = next === undefined || !isThere || isLone ? undefined : nodes.current.get(next);
    if (node) {
      native.focus(node);
    } else if (newSpot.current) {
      void native.focusFirst(newSpot.current);
    }
  };

  // A tab that had the focus has gone, or every tab has been drawn anew (another list, a new
  // order): the focus goes to that tab if it is still there, or else to the selected one.
  const before = useRef({ ids: drawn.ids, list: drawn.list });
  useLayoutEffect(() => {
    const last = before.current;
    before.current = { ids: drawn.ids, list: drawn.list };
    const id = focused.current;
    const isKept = id !== undefined && drawn.ids.includes(id);
    if (id === undefined || (isKept && last.list === drawn.list)) {
      return;
    }
    focused.current = undefined;
    const at = last.ids.indexOf(id);
    const near = [...last.ids.slice(at + 1), ...last.ids.slice(0, at).reverse()].find(other => drawn.ids.includes(other));
    focusOn(isKept ? id : drawn.ids.includes(selected) ? selected : near ?? drawn.ids[0]);
  }, [drawn.ids]);

  // The selected tab is kept in view, once it has its width, and when the row's width changes.
  const area = useViewSize(scroller);
  useLayoutEffect(() => {
    const node = nodes.current.get(selected);
    if (node && !isPending) {
      native.reveal(node);
    }
  }, [selected, isPending, drawn.list, area?.width]);

  const current = new Map(tabs.map(tab => [tab.id, tab]));
  const items = drawn.shown.map(item => ({ ...item, tab: current.get(item.tab.id) ?? item.tab, isGone: item.isGone || !current.has(item.tab.id) }));
  const isAlone = !!isHiddenWhenAlone && tabs.length === 1 && items.length === 1;
  const motion = isMotionReduced || drawn.isLanding || !drawn.isMoving ? "still" : "moving";
  // What the pointer changes fades; what a selection or a moving row changes does not take that curve.
  const isFading = !isHoverInstant && fade?.selected === selected && !drawn.isMoving && !drawn.isLanding;
  // Always a number: a width that was never set does not move to one.
  const room = <Room $motion={motion} style={{ w: drawn.room?.before ?? 0 }} />;

  // At no width: added and not yet growing, or closed and shrinking.
  const isShrunk = (item: Shown) => item.isGone ? !!item.isShrinking : drawn.entering.includes(item.tab.id);

  // A tab's divider is at its start, and none is beside the raised look. While a tab closes, the
  // divider at its start stays and the next tab has none: they meet as it reaches no width, so no
  // line stands where the closing name is cut off.
  const hasSeparator = (i: number) => {
    const item = items[i];
    const before = items.slice(0, i).findLast(other => !other.isGone);
    const after = item.isGone ? items.slice(i + 1).find(other => !other.isGone) : item;
    if (!before || !after || [before.tab.id, after.tab.id].some(id => id === selected)) {
      return false;
    }
    return item.isGone || !drawn.entering.includes(item.tab.id) && !isShrunk(items[i - 1]);
  };

  const close = (id: string) => {
    const at = ids.indexOf(id);
    onClose?.(id, ids[at + 1] ?? ids[at - 1]);
  };

  return (
    <Strip role="none" ref={strip} testID={testID}>
      {/* It has to listen for scrolling, or nothing can ask where it is scrolled to. */}
      <Scroller role="none" ref={scroller} measure horizontal scrollBar={false} style={{ h: metrics.height + 2 * SHADOW_TOP }}
        testID={testID && `${testID}-scroller`} onScroll={() => {}}>
        <Bleed role="none">
          <Content key={drawn.list} role="none" style={{ h: metrics.height, min_w: drawn.room?.width }}>
            {isAlone ? undefined : <Track aria-hidden style={{ radius: metrics.radius }} />}
            {/* The dividers have a row of their own, under the raised look, where each is its tab's for
                as long as the tab is: it moves with the tab's edge. */}
            {isAlone ? undefined : (
              <UnderRow aria-hidden>
                {room}
                {items.map((item, i) => {
                  const id = item.tab.id;
                  const isNone = isShrunk(item);
                  return (
                    <Place key={id} $width={isNone ? "none" : "full"} $motion={motion} style={{ min_w: isNone ? 0 : LEAST_WIDTH }}>
                      {hasSeparator(i) ? <Separator testID={testID && `${testID}-${id}-separator`} /> : undefined}
                    </Place>
                  );
                })}
              </UnderRow>
            )}
            {isAlone ? undefined : (
              <UnderRow aria-hidden>
                {room}
                {items.map(item => {
                  const id = item.tab.id;
                  const isNone = isShrunk(item);
                  const isLook = id === selected && !item.isGone;
                  // Every tab has one and the selected tab's is seen, so that it is in another tab at
                  // once. It takes its tab's motion for its size; one made as the selection came would
                  // be at its full size in a tab still growing. No motion while the move is waited for:
                  // that commit is the one that shows another selection.
                  return (
                    <Place key={id} $width={isNone ? "none" : "full"} $motion={motion} style={{ min_w: isNone ? 0 : LEAST_WIDTH }}>
                      <Raised $material={isOnMaterial} $unseen={!isLook} $motion={isPending ? "still" : motion} style={{ radius: metrics.radius }}
                        testID={testID && isLook ? `${testID}-raised` : undefined} />
                    </Place>
                  );
                })}
              </UnderRow>
            )}
            <Content role="tablist" aria-label={label} focusGroup focusFollows>
              {room}
              {isAlone ? undefined : items.map(item => {
                const { id, title, icon, leading, trailing, description } = item.tab;
                const isSelected = id === selected && !item.isGone;
                const isClosing = item.isGone && !!item.isShrinking;
                const isNone = isShrunk(item);
                const isPointed = id === hovered && !item.isGone;
                const ink = isSelected || isPointed ? "primary" : isOnMaterial ? "material" : "secondary";
                const start = leading ?? (icon ? <Icon icon={icon} testID={testID && `${testID}-${id}-icon`} /> : undefined);
                return (
                  <Place key={id} $clipped $width={isNone ? "none" : "full"} $motion={motion} style={{ min_w: isNone ? 0 : LEAST_WIDTH }}
                    aria-hidden={item.isGone}
                    onHoverChange={isOver => {
                      setHovered(last => isOver ? id : last === id ? undefined : last);
                      setFade({ selected });
                    }}
                    onFocusWithin={isWithin => {
                      if (isWithin && item.isGone) {
                        // A dialog's focus, given back to the tab it asked about, which is closing.
                        focused.current = undefined;
                        focusOn(selected);
                      } else if (isWithin) {
                        focused.current = id;
                      } else if (focused.current === id) {
                        focused.current = undefined;
                      }
                    }}
                    testID={testID && `${testID}-${id}-place`}>
                    <TabFrame
                      ref={(node: HostNode | null) => {
                        if (node) {
                          nodes.current.set(id, node);
                        } else {
                          nodes.current.delete(id);
                        }
                      }}
                      label={title} description={description} role="tab" isSelected={isSelected} isFocusable={!item.isGone || id === asked.current} hasPressHold={false}
                      keys={onClose ? ["Delete", "Backspace"] : undefined}
                      $press={id !== selected}
                      style={{ radius: metrics.radius }}
                      testID={testID && `${testID}-${id}`}
                      onPress={item.isGone ? undefined : () => onSelect(id)}
                      onKeyDown={() => {
                        asked.current = id;
                        close(id);
                      }}>
                      {isClosing ? undefined : (
                        <Face role="none" $entering={!!item.isNew} style={{ pl: closeRoom, pr: closeRoom }}>
                          <IconContext.Provider value={{ size: ICON_SIDE, stroke: ICON_STROKE, ink, isFading }}>
                            {start ? (
                              <Spot role="none" aria-hidden $side="start" $ink={ink} $fading={isFading}
                                style={{ w: closeSide, h: closeSide, mt: CLOSE_GAP, ml: CLOSE_GAP }} testID={testID && `${testID}-${id}-leading`}>
                                {start}
                              </Spot>
                            ) : undefined}
                            <Title $ink={ink} $fading={isFading} testID={testID && `${testID}-${id}-title`}>{title}</Title>
                            {trailing ? (
                              <Spot role="none" aria-hidden $side="end" $ink={ink} $unseen={!!onClose && isPointed} $fading={isFading}
                                style={{ w: closeSide, h: closeSide, mt: CLOSE_GAP, mr: CLOSE_GAP }} testID={testID && `${testID}-${id}-trailing`}>
                                {trailing}
                              </Spot>
                            ) : undefined}
                          </IconContext.Provider>
                        </Face>
                      )}
                    </TabFrame>
                    {onClose && !item.isGone ? (
                      <CloseSpot role="none" style={{ mt: CLOSE_GAP, mr: CLOSE_GAP }}>
                        <CloseButton label={t`Close Tab`} description={title} isFocusable={false} testID={testID && `${testID}-${id}-close`}
                          style={{ w: closeSide, h: closeSide, radius: metrics.radius - CLOSE_GAP }}
                          onPress={() => close(id)}>
                          <Cross icon={x} size={metrics.height < SCALE.sizes.large.height ? SMALL_CROSS : CROSS} $unseen={!isPointed} $fading={isFading}
                            testID={testID && `${testID}-${id}-cross`} />
                        </CloseButton>
                      </CloseSpot>
                    ) : undefined}
                  </Place>
                );
              })}
            </Content>
          </Content>
        </Bleed>
      </Scroller>
      {onNew ? (
        <NewSpot role="none" ref={newSpot}>
          <IconButton label={t`New Tab`} icon={plus} size={controlSize} isBare testID={testID && `${testID}-new`} onPress={onNew} />
        </NewSpot>
      ) : undefined}
    </Strip>
  );
};
