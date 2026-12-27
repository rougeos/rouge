// Surface elements that take turns in one place (test/surfaces.py; docs/web-view.md): each source
// is painted one color by the checks' own producer (crates/node-host/src/test_surface.rs), at the
// size it is told: red for the first of each place, blue for the second. Each surface is at the top
// left of a gray cell of its own, so nothing moves when another changes size: a surface that moves
// is told its size again, and the fault this is for (T688) does not show.
//
// - `sf-source`: one element, given another source. `sf-grow` makes it larger.
// - `sf-element`: a new element with the test id and the box of the one it replaces, as two web
//   views in turn are.
// - `sf-larger`: the same, in a larger box.
// - `sf-list`: in a border, with a list of the producer's over it that sticks out on every side.
// - `sf-late`: its producer gives up the keyboard when it has just lost it. Two fields come after it.
// - `sf-refused`: its producer goes on with pictures that no graphics card takes.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { TextInput } from "../../src/index.ts";

//
// Constants.
//

const RED = 0xe03030;
const BLUE = 0x3050e0;
const GREEN = 0x30b050;

/** The checks' build of the native module only. */
interface TestHost {
  testSurface(source: string, color: number, list?: number, habit?: "refused" | "late"): void;
}

const host = loadHost() as unknown as TestHost;
for (const place of ["source", "element", "larger"]) {
  host.testSurface(`${place}-first`, RED);
  host.testSurface(`${place}-second`, BLUE);
}
host.testSurface("list", RED, GREEN);
host.testSurface("late", RED, undefined, "late");
host.testSurface("refused", RED, undefined, "refused");

//
// Style.
//

const Page = tiwi.view`
  p-[10px]
  gap-[10px]
  flex
  flex-row
  items-start
  bg-white
`;

const Cell = tiwi.view`
  w-[140px]
  h-[140px]
  shrink-0
  flex
  flex-col
  items-start
  bg-[#d8d8d8]
`;

const Room = tiwi.view`
  p-[20px]
`;

const Fields = tiwi.view`
  w-[140px]
  gap-[10px]
  flex
  flex-col
`;

const Press = tiwi.view`
  w-[20px]
  h-[20px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  const [isSwapped, setIsSwapped] = useState(false);
  const [isGrown, setIsGrown] = useState(false);
  const turn = isSwapped ? "second" : "first";
  const side = isGrown ? 130 : 100;
  const larger = isSwapped ? 120 : 60;
  const [text, setText] = useState("");
  return (
    <Page>
      <Cell>
        <surface testID="sf-source" source={`source-${turn}`} style={{ w: side, h: side }} />
      </Cell>
      <Cell>
        <surface key={turn} testID="sf-element" source={`element-${turn}`} style={{ w: 100, h: 100 }} />
      </Cell>
      <Cell>
        <surface key={turn} testID="sf-larger" source={`larger-${turn}`} style={{ w: larger, h: larger }} />
      </Cell>
      <Cell>
        <Room>
          <surface testID="sf-list" source="list" style={{ w: 100, h: 100, bw: 4, bc: "#000000" }} />
        </Room>
      </Cell>
      <Fields>
        <surface testID="sf-late" source="late" style={{ w: 40, h: 40 }} />
        <TextInput testID="sf-field" label="Field" value={text} onChange={setText} />
        <TextInput testID="sf-field-after" label="Field after" value={text} onChange={setText} />
        <surface testID="sf-refused" source="refused" style={{ w: 20, h: 20 }} />
      </Fields>
      <Press role="button" aria-label="Swap" testID="sf-swap" onPress={() => setIsSwapped(s => !s)} />
      <Press role="button" aria-label="Grow" testID="sf-grow" onPress={() => setIsGrown(true)} />
    </Page>
  );
};

render(<App />);
