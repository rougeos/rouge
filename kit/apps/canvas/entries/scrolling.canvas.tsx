// Scrolling: the framework's own scrolling, as every scrolling element has it on every platform
// (kit/docs/scrolling.md, "As a native Mac list"): a long list, to flick and glide and reach its
// ends, and a short one, which a flick takes to its end at once. Started with
// KIT_SCROLL_RECORD=FILE, the window records every scroll event and every drawn offset of both
// lists, for tests/bench/scroll_analyze.py; kit/apps/canvas/dev/open-appkit-ref opens a native
// AppKit list the size of the long one beside it (kit/apps/canvas/README.md, "Glide and stretch").
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { List as KitList, RadioGroup } from "@rouge-kit/components";
import { request, TemplateList } from "@rouge-kit/react";
import { memo, useEffect, type ReactNode } from "react";

// Long enough for a flick to glide and reach an end; short enough to open at once. The same rows
// as the AppKit reference's (60 of 28 points).
const ROWS = Array.from({ length: 60 }, (_, i) => i);
// A short list: 12 rows in a view 196 points (7 rows) tall.
const FEW_ROWS = Array.from({ length: 12 }, (_, i) => i);

const Rows = memo(function Rows({ rows }: { rows: number[] }) {
  return (
    <>
      {rows.map((i) => (
        <view key={i} className={i % 2 ? "flex flex-row items-center h-7 px-3" : "flex flex-row items-center h-7 px-3 bg-fill-1"}>
          <text className="text-xs text-primary">{`Row ${i + 1}`}</text>
        </view>
      ))}
    </>
  );
});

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
), { group: "Lab/Scrolling" });

// The bar's insets (kit/docs/scrolling.md, "Insets"): a list with rounded corners of its own
// keeps its bar clear of them; one rounded by a frame around it has corners that are not its own,
// so its bar runs into them unless it is told (scroll-bar-inset-y-*); a list under a bar laid
// over it starts its bar on the bar's edge (scroll-bar-inset-t-11, 44 points) and, with no
// rounded corner of its own, ends it on its bottom edge (T176). The lists are a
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
), { group: "Lab/Scrolling" });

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
), { group: "Lab/Scrolling" });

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
      <view className="flex flex-col h-[364px] shrink-0"><KitList label="Five rows" items={FEW_ITEMS} shouldBounce testID="bl-on" /></view>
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
), { group: "Lab/Scrolling" });

// How fast a flick's glide starts, for the whole window (T080): as a native list launches it
// (fitted on the owner's recordings; the default, their choice), or as they first felt it in
// "Scrolling: compare".
type Launch = "native" | "chosen";
const LAUNCHES: { value: Launch; label: string }[] = [
  { value: "native", label: "Launch: as a native list" },
  { value: "chosen", label: "Launch: as first chosen (longer)" },
];

export const Glide = entry("Glide and stretch", () => {
  const k = useKnobs({ launch: knob<Launch>("native", ["native", "chosen"]) });
  useEffect(() => { request({ op: "launch", launch: k.launch }); }, [k.launch]);
  // Back to the default when the entry goes away: the setting is the window's.
  useEffect(() => () => { request({ op: "launch", launch: "native" }); }, []);
  return (
  <view className="flex flex-row w-full h-full gap-4 p-4">
    <view className="flex flex-col w-56 shrink-0 gap-2 px-1">
      <text className="text-xs font-semibold text-primary">Our scrolling, as a native Mac list</text>
      <text className="text-xs text-secondary whitespace-normal w-full">
        Every scrolling element, on every platform. After a flick the list glides on the curve a native Mac list draws, from the speed of your last movements. Pulled past an end it stretches less the further you pull, and less in a short list, then springs back without overshooting.
      </text>
      <text className="text-xs text-secondary whitespace-normal w-full">
        A mouse wheel on a Mac moves 10 points a line, at once.
      </text>
      <RadioGroup label="Launch" testID="launch" size="small" options={LAUNCHES} value={k.launch} onChange={(v) => setKnobs({ launch: v })} />
      <text className="text-xs text-secondary whitespace-normal w-full">
        A native list's launch is the default. The first one you chose carries the same flick about 2.5 times as far.
      </text>
    </view>
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">Long (60 rows)</text>
      <view className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID="scroll-long" className="grow min-h-0">
          <Rows rows={ROWS} />
        </scroll>
      </view>
    </view>
    <view className="flex flex-col grow min-w-0 gap-1">
      <text className="text-xs font-medium text-secondary px-1">Short (12 rows in 7)</text>
      <view className="flex flex-col rounded-lg border border-line-0 bg-surface-1">
        <scroll testID="scroll-short" className="h-[196px] shrink-0">
          <Rows rows={FEW_ROWS} />
        </scroll>
      </view>
    </view>
  </view>
  );
}, { group: "Lab/Scrolling" });

// Panning a view that scrolls both ways (kit/docs/scrolling.md, "Both ways"): the same large
// grid twice. On the left, as lists and tables want, a trackpad gesture moves only the axis it
// mostly goes along (panning="locked", the default); on the right it moves both, following the
// fingers in any direction (panning="free", as the canvas's own stage does), each axis gliding
// on from its own speed and stretching at its own edges. A mouse wheel is the same in both.
const GRID = Array.from({ length: 20 }, (_, i) => i);

const Grid = memo(function Grid() {
  return (
    <view className="flex flex-col">
      {GRID.map((r) => (
        <view key={r} className="flex flex-row">
          {GRID.map((c) => (
            <view key={c} className={(r + c) % 2 ? "flex items-center justify-center w-20 h-20" : "flex items-center justify-center w-20 h-20 bg-fill-1"}>
              <text className="text-xs text-secondary">{`${c + 1}, ${r + 1}`}</text>
            </view>
          ))}
        </view>
      ))}
    </view>
  );
});

export const Panning = entry("Panning both ways", () => (
  <view className="flex flex-row w-full h-full gap-4 p-4">
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">Locked: one axis at a time</text>
      <view className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID="pan-locked" horizontal vertical className="grow min-h-0">
          <Grid />
        </scroll>
      </view>
    </view>
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">Free: both axes, as the fingers go</text>
      <view className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID="pan-free" horizontal vertical panning="free" className="grow min-h-0">
          <Grid />
        </scroll>
      </view>
    </view>
  </view>
), { group: "Lab/Scrolling" });
