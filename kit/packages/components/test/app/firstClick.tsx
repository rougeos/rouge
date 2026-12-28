// The press that brings a window forward (test/first_click.py, D213): a window `a` with what such a
// press must leave alone (two fields, a long one, a destructive button, selectable text) and what it
// must reach (a plain button, a tile, a link in that text), a surface whose producer says what it gets
// (a web view's, in the checks' build of the native module only), and a window `b` to put in front of it.
// What no element shows is in the readouts: each press's count and whether it was marked.
import { useState, type FC } from "react";
import { quit, render, Window } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, ContextMenu, Link, Pressable } from "../../src/index.ts";

//
// Constants.
//

/** Absent from a module built without the checks' hooks, as the macOS job's is. */
const host = loadHost() as unknown as { testSurface?(source: string, color: number, list?: number, habit?: "told"): void };
host.testSurface?.("told", 0x3050e0, undefined, "told");

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  pt-10
  px-4
  bg-surface-1
`;

const Field = tiwi.input`
  w-56
  h-8
  bg-fill-2
`;

const Long = tiwi(Field)`
  h-16
`;

const Words = tiwi.text`
  text-sm
  select-text
`;

const Tile = tiwi(Pressable)`
  w-56
  h-8
  bg-fill-3
`;

const Plain = tiwi.view`
  w-56
  h-8
  bg-fill-2
`;

const Holder = tiwi.view`
  w-56
  h-8
  justify-center
  bg-fill-3
`;

const Aside = tiwi.view`
  absolute
  top-10
  right-4
  w-32
  h-32
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const Content: FC = () => {
  const [deleted, setDeleted] = useState(0);
  const [acted, setActed] = useState<readonly boolean[]>([]);
  const [tracked, setTracked] = useState<readonly boolean[]>([]);
  const [pressed, setPressed] = useState<readonly boolean[]>([]);
  const [linked, setLinked] = useState(0);
  const [held, setHeld] = useState(0);
  const marks = (list: readonly boolean[]) => list.map(isMarked => (isMarked ? "1" : "0")).join("");

  return (
    <Page>
      <Field testID="first" role="textbox" aria-label="First" spelling="off" />
      <Field testID="second" role="textbox" aria-label="Second" spelling="off" />
      <Long testID="long" role="textbox" aria-label="Long" multiline spelling="off" />
      <ContextMenu testID="ctx" label="Delete" entries={[{ value: "keep", label: "Keep" }]} onAction={() => {}}>
        <Button testID="delete" isDestructive onPress={() => setDeleted(n => n + 1)}>Delete</Button>
      </ContextMenu>
      <Button testID="act" onPress={() => {}} onTrack={e => { if (e.phase === "down") { setTracked(list => [...list, e.isActivating]); } }}>Track</Button>
      <Tile testID="tile" label="Tile" onTrack={() => {}} onPress={() => setActed(list => [...list, false])} />
      <Plain testID="plain" role="button" aria-label="Plain" onPress={e => setPressed(list => [...list, e.isActivating])} />
      <Words testID="words">alpha bravo charlie delta</Words>
      <Holder testID="holder" role="button" aria-label="Holder" onPress={() => setHeld(n => n + 1)}>
        <Words testID="inside">held words</Words>
      </Holder>
      <Words testID="sentence">Read <Link testID="help" onPress={() => setLinked(n => n + 1)}>the help</Link> first.</Words>
      <Out id="deleted" value={String(deleted)} />
      <Out id="acted" value={String(acted.length)} />
      <Out id="tracked" value={marks(tracked)} />
      <Out id="pressed" value={marks(pressed)} />
      <Out id="held" value={String(held)} />
      <Out id="linked" value={String(linked)} />
      {host.testSurface ? (
        <Aside>
          <surface testID="page" source="told" focusable aria-label="Page" style={{ w: "full", h: "full" }} />
        </Aside>
      ) : undefined}
    </Page>
  );
};

const App: FC = () => (
  <>
    <Window id="a" title="Window a" initialSize={{ width: 420, height: 600 }} onClose={quit}>
      <Content />
    </Window>
    <Window id="b" title="Window b" initialSize={{ width: 420, height: 400 }} onClose={quit}>
      <Page />
    </Window>
  </>
);

render(<App />);
