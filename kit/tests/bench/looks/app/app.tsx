// Rows that scroll by themselves (tests/bench/looks/run.py, T061): no hand and no input, so that
// every run draws the same. LOOKS_MODE says what lies over them: `plain` an opaque bar (the
// control), `frosted` a blurred one, `menu` the blurred bar and an open menu.
import { Button, Menu, type MenuEntry } from "@rouge-kit/components";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useRef, type FC } from "react";

//
// Style.
//

const Screen = tiwi.view`
  relative
  grow
  min-h-0
  bg-surface
`;

const List = tiwi.view`
  grow
  min-h-0
  overflow-y-scroll
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  h-10
  gap-3
  px-4
`;

const Swatch = tiwi.view`
  w-40
  h-7
  rounded-md

  ${{
    red: "bg-red-500",
    amber: "bg-amber-400",
    green: "bg-emerald-600",
    blue: "bg-sky-500",
    violet: "bg-violet-700",
  }}
`;

const Words = tiwi.text`
  text-sm
  text-ink
`;

const Bar = tiwi.view`
  absolute
  top-0
  left-0
  right-0
  h-13
  flex
  flex-row
  items-center
  px-4

  ${{
    frosted: "bg-material backdrop-material",
    opaque: "bg-surface",
  }}
`;

//
// Component.
//

const MODE = process.env.LOOKS_MODE ?? "frosted";
const HUES = ["red", "amber", "green", "blue", "violet"] as const;
const ROWS = Array.from({ length: 200 }, (_, i) => i);
/** Points a second: fast enough that every frame differs. */
const SPEED = 600;
/** As far down and back as the rows surely reach. */
const REACH = 6000;
const ENTRIES: MenuEntry[] = ["Open", "Open With", "Get Info", "Rename", "Duplicate", "Copy", "Share", "Move to Trash"]
  .map(label => ({ value: label, label }));

const Looks: FC = () => {
  const list = useRef<HostNode>(null);
  useEffect(() => {
    const started = performance.now();
    // Faster than any screen refreshes, so that each frame finds a new place.
    const timer = setInterval(() => {
      const gone = ((performance.now() - started) / 1000 * SPEED) % (2 * REACH);
      if (list.current) native.scrollTo(list.current, 0, gone < REACH ? gone : 2 * REACH - gone);
    }, 4);
    return () => clearInterval(timer);
  }, []);
  return (
    <Screen>
      {/* onScroll: what the scroll recorder reads is a scroll area's offset. */}
      <List ref={list} testID="looks-list" onScroll={() => {}}>
        {ROWS.map(i => (
          <Line key={i}>
            <Swatch $red={i % 5 === 0} $amber={i % 5 === 1} $green={i % 5 === 2} $blue={i % 5 === 3} $violet={i % 5 === 4} />
            <Words>{`Row ${i + 1}, ${HUES[i % 5]}`}</Words>
          </Line>
        ))}
      </List>
      <Bar $frosted={MODE !== "plain"} $opaque={MODE === "plain"}>
        {MODE === "menu"
          ? <Menu label="Actions" entries={ENTRIES} isInitiallyOpen trigger={<Button>Actions</Button>} onAction={() => {}} />
          : <Button>Actions</Button>}
      </Bar>
    </Screen>
  );
};

render(<Looks />);
