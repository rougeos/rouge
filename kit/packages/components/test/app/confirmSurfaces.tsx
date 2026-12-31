// A press that confirms, on shell surfaces (test/may_confirm_surfaces.py; docs/app-structure.md, "A press
// that confirms"). A socket at CONFIRM_SOCK takes one JSON line and answers one:
//
//   {"cmd":"set","names":["ask"]}        mounts the surfaces of these names, and no other
//   {"cmd":"blank","name":"ask"}         mounts it with nothing in it
//   {"cmd":"fill","name":"ask"}          gives that one its content
//   {"cmd":"swap","name":"ask"}          puts another element of the same name in its place
//   {"cmd":"display","name":"tap","to":D}  puts it on the display D; without `to`, on the main one;
//                                        with "required", it is not shown while there is no D
//   {"cmd":"inside"}                     opens a `<Dialog isUnasked>` in `ask`, which is long there
//   {"cmd":"pid"}                        the app's process
//
// `ask` has the keyboard while it is shown, `tap` when it is pressed, `mute` never, and `thief` has it
// while it is shown and asks nothing: it takes it from another. Each fills the display, takes the pointer
// in its box alone, and asks `mayConfirm()` for Save, its field's Return, the key Y and its menu.
// CONFIRM_OUT gets a JSON line each: `confirm` (from the dialog's button: `by` "dialog"), `mounted` (a box came), `signal` (`focus`), `closed`.
import { appendFileSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { useContext, useEffect, useLayoutEffect, useState, type FC } from "react";
import { Button, Dialog, Menu, TextInput } from "@rouge-kit/components";
import { addKeyListener, addWindowSignalListener, mayConfirm, render, ShellSurface, SurfaceContext, type ShellSurfaceProps } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.CONFIRM_OUT ?? "";
const SOCK = process.env.CONFIRM_SOCK ?? "";
const KEYBOARDS: Record<string, ShellSurfaceProps["keyboard"]> = { ask: "whileShown", tap: "onPress", mute: "never", thief: "whileShown" };
const ENTRIES = [{ value: "one", label: "One" }, { value: "two", label: "Two" }];

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

//
// Props.
//

interface QuestionProps {
  readonly name: string;
}

interface OneProps {
  readonly name: string;
  readonly isBlank: boolean;
  readonly display: string | undefined;
  readonly isDisplayRequired: boolean;
  readonly isAsking: boolean;
}

interface InsideProps {
  readonly name: string;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  w-full
  h-full
`;

const Box = tiwi.view`
  absolute
  top-10
  start-10
  w-64
  flex-col
  items-start
  gap-2
  p-4
  bg-[#e0e0e0]
`;

const Aside = tiwi.view`
  absolute
  top-10
  start-96
  size-10
  bg-[#e0e0e0]
`;

//
// Component.
//

const Question: FC<QuestionProps> = props => {
  const { name } = props;
  const surface = useContext(SurfaceContext);
  const confirm = (by: string) => note({ event: "confirm", name, by, isConfirmed: mayConfirm() });
  useEffect(() => addKeyListener(({ key }) => void (key === "y" && confirm("key")), surface), [name, surface]);
  useLayoutEffect(() => note({ event: "mounted", name }), [name]);
  useEffect(() => surface && addWindowSignalListener(({ kind, ms, isConfirmed }) => note({ event: "signal", name, kind, ms, isConfirmed }), surface), [name, surface]);
  return (
    <Box takesPointer>
      <Button testID={`save-${name}`} isDefault onPress={() => confirm("press")}>{`Save ${name}`}</Button>
      <TextInput testID={`field-${name}`} label={`Field of ${name}`} onSubmit={() => confirm("submit")} />
      <Menu testID={`menu-${name}`} label={`Menu of ${name}`} entries={ENTRIES} onAction={() => confirm("menu")} trigger={<Button>Menu</Button>} />
    </Box>
  );
};

/** A question that opens in a surface the person is using. */
const Inside: FC<InsideProps> = props => {
  const { name } = props;
  useLayoutEffect(() => note({ event: "asked", name }), [name]);
  return <Dialog title="Join this network?" confirmLabel="Join" isUnasked onConfirm={() => note({ event: "confirm", name, by: "dialog", isConfirmed: mayConfirm() })} onCancel={() => note({ event: "cancel", name })} />;
};

const One: FC<OneProps> = props => {
  const { name, isBlank, display, isDisplayRequired, isAsking } = props;
  return (
    <ShellSurface name={name} level="aboveAll" keyboard={KEYBOARDS[name]} pointer="regions" display={display} isDisplayRequired={isDisplayRequired} onClose={() => note({ event: "closed", name })}>
      {isBlank ? undefined : name === "thief" ? <Screen><Aside takesPointer /></Screen> : <Screen><Question name={name} />{isAsking ? <Inside name={name} /> : undefined}</Screen>}
    </ShellSurface>
  );
};

/** What the check changes from outside. */
const fromSocket: { change: (make: (now: State) => State) => void } = { change: () => {} };

interface State {
  readonly names: readonly string[];
  readonly blank: readonly string[];
  readonly swaps: Readonly<Record<string, number>>;
  readonly displays: Readonly<Record<string, string | undefined>>;
  readonly isAsking: boolean;
  readonly required: readonly string[];
}

const App: FC = () => {
  const [state, setState] = useState<State>({ names: [], blank: [], swaps: {}, displays: {}, isAsking: false, required: [] });
  useEffect(() => {
    fromSocket.change = setState;
  }, []);
  return state.names.map(name => <One key={`${name} ${state.swaps[name] ?? 0}`} name={name} isBlank={state.blank.includes(name)} display={state.displays[name]} isDisplayRequired={state.required.includes(name)} isAsking={state.isAsking && name === "ask"} />);
};

if (SOCK) {
  rmSync(SOCK, { force: true });
  createServer((c) => {
    let buf = "";
    c.on("data", (d) => {
      buf += d;
      const nl = buf.indexOf("\n");
      if (nl < 0) return;
      const { cmd, name, names, to, required } = JSON.parse(buf.slice(0, nl));
      if (cmd === "set") fromSocket.change(now => ({ ...now, names, blank: [], isAsking: false }));
      else if (cmd === "blank") fromSocket.change(now => ({ ...now, names: [name], blank: [name] }));
      else if (cmd === "fill") fromSocket.change(now => ({ ...now, blank: [] }));
      else if (cmd === "inside") fromSocket.change(now => ({ ...now, isAsking: true }));
      else if (cmd === "swap") fromSocket.change(now => ({ ...now, swaps: { ...now.swaps, [name]: (now.swaps[name] ?? 0) + 1 } }));
      else if (cmd === "display") fromSocket.change(now => ({ ...now, displays: { ...now.displays, [name]: to }, required: required ? [name] : [] }));
      c.end(JSON.stringify({ pid: process.pid }) + "\n");
    });
  }).listen(SOCK);
}

render(<App />);
