// Scrolling: the ways a window can scroll on a trackpad, under the same hands. Four lists side
// by side; the window switches while the pointer is over each: ours (our momentum and
// edges, computed from the finger deltas), the platform's glide with our edges (on macOS the
// system's momentum moves the list after the fingers lift, and where it reaches an end it turns
// into our stretch and return), and the platform's as it is (the system's momentum, stopping dead
// at the ends), and ours with the glide, stretch and return of a native Mac list (a candidate,
// kit/docs/scrolling.md, "As a native Mac list"). Started with KIT_SCROLL_RECORD=FILE, the window records every scroll event and
// every drawn offset of the four lists, for tests/bench/scroll_analyze.py
// (kit/apps/canvas/README.md, "Scrolling: compare").
import { entry } from "@rouge-kit/canvas";
import { List as KitList } from "@rouge-kit/components";
import { request, TemplateList } from "@rouge-kit/react";
import { memo, useCallback, useEffect, type ReactNode } from "react";

// Long enough for a flick to glide and reach an end; short enough to open at once.
const ROWS = Array.from({ length: 60 }, (_, i) => i);

type Mode = "own" | "system-glide" | "platform" | "mac-list";

const Rows = memo(function Rows() {
  return (
    <>
      {ROWS.map((i) => (
        <view key={i} className={i % 2 ? "flex flex-row items-center h-7 px-3" : "flex flex-row items-center h-7 px-3 bg-fill-1"}>
          <text className="text-xs text-primary">{`Row ${i + 1}`}</text>
        </view>
      ))}
    </>
  );
});

function List({ title, about, mode }: { title: string; about: string; mode: Mode }) {
  const onHover = useCallback((on: boolean) => { if (on) request({ op: "scrolling", mode }); }, [mode]);
  return (
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <view className="flex flex-col w-full px-1 gap-0.5">
        <text className="text-xs font-semibold text-primary truncate">{title}</text>
        <text className="text-xs text-secondary whitespace-normal w-full h-20">{about}</text>
      </view>
      <view onHoverChange={onHover} className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID={`scroll-${mode}`} className="grow min-h-0">
          <Rows />
        </scroll>
      </view>
    </view>
  );
}

// The overlay scroll bar every scrolling element draws (kit/docs/scrolling.md, "The overlay
// scroll bar"): a long list, one that barely overflows, a horizontal strip, and a list without a
// bar (scrollBar={false}), then the horizontal strip, then a short list whose bar is long. The first row's lists are a fixed 364 points (13 rows) tall, so each is what its
// title says at any window size: "Just over" is one row longer than it shows. The stage's
// appearance gives the light and the dark bar (`kit-canvas stage dark`; snapshots take both).
const LONG = Array.from({ length: 100 }, (_, i) => i);
const SHORT = Array.from({ length: 14 }, (_, i) => i);
const LIST = "h-[364px] shrink-0";
// A short list, its bar long: pulled past an end, the bar shrinks by what the stretch leaves
// empty, held to that end.
const TWENTY = Array.from({ length: 20 }, (_, i) => i);
const LOW = "h-[252px] shrink-0";
const WIDE = Array.from({ length: 40 }, (_, i) => i);

function Row({ i }: { i: number }) {
  return (
    <view className={i % 2 ? "flex flex-row items-center h-7 px-3" : "flex flex-row items-center h-7 px-3 bg-fill-1"}>
      <text className="text-xs text-primary">{`Row ${i + 1}`}</text>
    </view>
  );
}

function Pane({ title, children }: { title: string; children: ReactNode }) {
  return (
    <view className="flex flex-col grow min-w-0 gap-1">
      <text className="text-xs font-medium text-secondary px-1">{title}</text>
      <view className="flex flex-col rounded-lg border border-line-0 bg-surface-1">{children}</view>
    </view>
  );
}

export const Bar = entry("Scroll bar", () => (
  <view className="flex flex-col w-full h-full gap-4 p-4">
    <view className="flex flex-row shrink-0 gap-4">
      <Pane title="Long (100 rows)">
        <scroll testID="bar-long" className={LIST}>{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
      <Pane title="Just over (14 rows in 13)">
        <scroll testID="bar-short" className={LIST}>{SHORT.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
      <Pane title="No bar">
        <scroll testID="bar-none" scrollBar={false} className={LIST}>{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
    </view>
    <view className="flex flex-col h-16 rounded-lg border border-line-0 bg-surface-1">
      <scroll testID="bar-wide" horizontal className="grow min-w-0">
        {WIDE.map((i) => (
          <view key={i} className={i % 2 ? "flex items-center justify-center w-24 h-full" : "flex items-center justify-center w-24 h-full bg-fill-1"}>
            <text className="text-xs text-primary">{`Column ${i + 1}`}</text>
          </view>
        ))}
      </scroll>
    </view>
    <view className="flex flex-row shrink-0 gap-4">
      <Pane title="Short (20 rows in 9): pull past an end, the bar shrinks">
        <scroll testID="bar-twenty" className={LOW}>{TWENTY.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
    </view>
  </view>
), { group: "Scrolling" });

// The bar's insets (kit/docs/scrolling.md, "Insets"): a list with rounded corners of its own
// keeps its bar clear of them; one rounded by a frame around it has corners that are not its own,
// so its bar runs into them unless it is told (scroll-bar-inset-y-*); a list under a bar laid
// over it starts its bar below the bar (scroll-bar-inset-t-11, 44 points). The lists are a
// fixed 364 points tall.
export const BarInsets = entry("Scroll bar: insets", () => (
  <view className="flex flex-row w-full gap-4 p-4">
    <view className="flex flex-col grow min-w-0 gap-1">
      <text className="text-xs font-medium text-secondary px-1 truncate">Rounded itself (20 pt)</text>
      <scroll testID="bar-round" className={`${LIST} rounded-4xl corner-continuous bg-surface-2`}>
        {LONG.map((i) => <Row key={i} i={i} />)}
      </scroll>
    </view>
    <view className="flex flex-col grow min-w-0 gap-1">
      <text className="text-xs font-medium text-secondary px-1 truncate">Rounded by its frame</text>
      <view className="flex flex-col rounded-4xl corner-continuous overflow-hidden border border-line-0 bg-surface-1">
        <scroll testID="bar-round-frame" className={LIST}>{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
      </view>
    </view>
    <view className="flex flex-col grow min-w-0 gap-1">
      <text className="text-xs font-medium text-secondary px-1 truncate">Under a bar (44 pt)</text>
      <view className="relative flex flex-col h-[364px] shrink-0 rounded-lg border border-line-0 bg-surface-1 overflow-hidden">
        <scroll testID="bar-under" className="grow min-h-0 scroll-bar-inset-t-11">
          <view className="h-11 shrink-0" />
          {LONG.map((i) => <Row key={i} i={i} />)}
        </scroll>
        <view className="absolute top-0 left-0 right-0 h-11 flex flex-row items-center px-3 bg-surface-2/80 border-b border-line-0">
          <text className="text-xs font-medium text-primary">A bar over the list</text>
        </view>
      </view>
    </view>
  </view>
), { group: "Scrolling" });

// A list whose rows fit: with bounce-always-y a drag still stretches it and springs it back, as
// the long list does at its top; without, nothing moves. No bar shows on either (nothing to
// scroll). The lists are a fixed 364 points tall.
const FEW = Array.from({ length: 5 }, (_, i) => i);

export const Bounce = entry("Bounce when it fits", () => (
  <view className="flex flex-row w-full gap-4 p-4">
    <Pane title="5 rows, bounce-always-y">
      <scroll testID="bounce-on" className={`${LIST} bounce-always-y`}>{FEW.map((i) => <Row key={i} i={i} />)}</scroll>
    </Pane>
    <Pane title="5 rows, without">
      <scroll testID="bounce-off" className={LIST}>{FEW.map((i) => <Row key={i} i={i} />)}</scroll>
    </Pane>
    <Pane title="100 rows, at its top">
      <scroll testID="bounce-long" className={LIST}>{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
    </Pane>
  </view>
), { group: "Scrolling" });

// The same with the lists: a short List (its `bounce` prop) and a short template list (the class),
// each with and without.
const FEW_ITEMS = FEW.map((i) => ({ id: String(i), title: `Row ${i + 1}` }));
const FEW_RECORDS = FEW.map((i) => ({ key: String(i), name: `Row ${i + 1}` }));

function ShortTemplate({ testID, bounce }: { testID: string; bounce: boolean }) {
  return (
    <TemplateList items={FEW_RECORDS} keyField="key" rowHeight={28} testID={testID}
      className={bounce ? "h-[364px] shrink-0 w-full rounded-lg bg-surface bounce-always-y" : "h-[364px] shrink-0 w-full rounded-lg bg-surface"}
      row={(r) => (
        <view role="listitem" aria-label={r.name} className="w-full h-7 px-3 justify-center">
          <text className="text-xs text-primary">{r.name}</text>
        </view>
      )} />
  );
}

export const BounceLists = entry("Bounce when it fits: lists", () => (
  <view className="flex flex-row w-full gap-4 p-4">
    <Pane title="List, bounce">
      <view className="flex flex-col h-[364px] shrink-0"><KitList label="Five rows" items={FEW_ITEMS} bounce testID="bl-on" /></view>
    </Pane>
    <Pane title="List">
      <view className="flex flex-col h-[364px] shrink-0"><KitList label="Five rows" items={FEW_ITEMS} testID="bl-off" /></view>
    </Pane>
    <Pane title="Template, bounce">
      <ShortTemplate testID="bt-on" bounce />
    </Pane>
    <Pane title="Template">
      <ShortTemplate testID="bt-off" bounce={false} />
    </Pane>
    <Pane title="100 rows">
      <scroll testID="bl-long" className={LIST}>{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
    </Pane>
  </view>
), { group: "Scrolling" });

export const Compare = entry("Scrolling: compare", () => {
  // Back to our own scrolling when the entry goes away.
  useEffect(() => () => { request({ op: "scrolling", mode: "own" }); }, []);
  return (
    <view className="flex flex-row w-full h-full gap-4 p-4">
      <List title="A: all ours" about="After you lift, our own math glides the list and bounces it at the ends. What Linux will get." mode="own" />
      <List title="B: macOS glide, our bounce" about="After you lift, macOS glides the list, as in any Mac app. Our math only bounces it at the ends." mode="system-glide" />
      <List title="C: all macOS" about="After you lift, macOS glides the list. It stops dead at the ends, with no bounce." mode="platform" />
      <List title="D: as a Mac list" about="Ours, with the glide, stretch and return of a native Mac list." mode="mac-list" />
    </view>
  );
}, { group: "Scrolling" });
