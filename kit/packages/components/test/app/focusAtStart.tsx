// A field that asks for the focus at start (test/focus_at_start.py, T353). One bundle, chosen by
// FOCUS_TEST_MODE:
//   first  a window whose field (fs-field) is in its first frame, with shouldAutoFocus
//   later  the same field mounted half a second after the first frame, as an app's field is once
//          its data has loaded
//   taken  another field (fs-other, no shouldAutoFocus) at once, and fs-field 1.5 s later: the
//          check focuses fs-other first, and fs-field must leave it there
//   scoped a field that asks (fs-inside) in a container that ignores focus at start, first in the
//          tree, and fs-field after it outside: fs-field takes the focus, fs-inside does not
//   list   a list that asks (fs-list, List's shouldAutoFocus; T094): the panel a window starts in
//   list-scoped  that list inside a container that ignores focus at start, first in the tree,
//          and fs-field after it outside: fs-field takes the focus, the list does not
//   replaced  a field with shouldAutoFocus that Enter replaces by another one: the new one has the
//          focus (T1629)
//   replaced-button  a focused button that, pressed, makes way for such a field, which has the focus
//   moved  the field with shouldAutoFocus is replaced, and in the same change the app moves the
//          focus to a box (fs-elsewhere): the app's word wins
//   kept   the field with shouldAutoFocus is replaced while another field (fs-other) has the
//          focus: it stays there
// Each field prints what is typed in it ("fs-typed: TEXT", "fs-other-typed: TEXT" on standard
// error).
import { useEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { Button, List, TextInput } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MODE = process.env.FOCUS_TEST_MODE ?? "first";

const REPLACING = ["replaced", "replaced-button", "moved", "kept"];

const ITEMS = [{ id: "1", title: "One" }, { id: "2", title: "Two" }];

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-6
  gap-3
`;

const Preview = tiwi.view`
  gap-3
`;

const Elsewhere = tiwi.view`
  w-10
  h-6
`;

//
// Component.
//

const App: FC = () => {
  const [isLoaded, setIsLoaded] = useState(MODE === "first" || MODE === "list-scoped");

  const [turn, setTurn] = useState(0);
  const [isAsked, setIsAsked] = useState(false);
  const elsewhere = useRef<HostNode>(null);
  const replace = () => setTurn(turn + 1);
  const submit = () => {
    replace();
    if (MODE === "moved") native.focus(elsewhere.current!);
  };

  useEffect(() => {
    if (isLoaded) return;
    const t = setTimeout(() => setIsLoaded(true), MODE === "taken" ? 1500 : 500);
    return () => clearTimeout(t);
  }, [isLoaded]);

  return (
    <Page>
      {MODE === "scoped" ? (
        <Preview ignoresAutoFocus testID="fs-preview">
          <TextInput label="Inside" shouldAutoFocus testID="fs-inside" onChange={text => console.error(`fs-inside-typed: ${text}`)} />
        </Preview>
      ) : null}
      {MODE === "list" ? <List label="Panel" items={ITEMS} shouldAutoFocus testID="fs-list" /> : null}
      {MODE === "list-scoped" ? (
        <Preview ignoresAutoFocus testID="fs-preview">
          <List label="Inside" items={ITEMS} shouldAutoFocus testID="fs-inside-list" />
        </Preview>
      ) : null}
      {MODE === "taken" ? (
        <TextInput label="Other" testID="fs-other" onChange={text => console.error(`fs-other-typed: ${text}`)} />
      ) : null}
      {MODE === "replaced" || MODE === "moved" || MODE === "kept" ? (
        <TextInput key={turn} label="Replaced" shouldAutoFocus testID={`fs-turn-${turn}`} onSubmit={submit}
          onChange={text => console.error(`fs-turn-${turn}-typed: ${text}`)} />
      ) : null}
      {MODE === "kept" ? (
        <TextInput label="Other" testID="fs-other" onSubmit={replace} onChange={text => console.error(`fs-other-typed: ${text}`)} />
      ) : null}
      {MODE === "moved" ? <Elsewhere ref={elsewhere} focusable testID="fs-elsewhere" /> : null}
      {MODE === "replaced-button" && !isAsked ? <Button label="Ask" testID="fs-button" onPress={() => setIsAsked(true)} /> : null}
      {MODE === "replaced-button" && isAsked ? (
        <TextInput label="Asked" shouldAutoFocus testID="fs-asked" onChange={text => console.error(`fs-asked-typed: ${text}`)} />
      ) : null}
      {isLoaded && MODE !== "list" && !REPLACING.includes(MODE) ? (
        <TextInput label="Message" shouldAutoFocus testID="fs-field" onChange={text => console.error(`fs-typed: ${text}`)} />
      ) : null}
    </Page>
  );
};

render(<App />);
