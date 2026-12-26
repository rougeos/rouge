// A dialog over another program's window (test/window_parent.py, T1070; `<Window parent isModal>`). It is
// the app's only window: an app that runs without one, as what serves file dialogs is.
//
// PARENT_BESIDE: "1": it starts with an ordinary window instead, whose "Ask" opens two modal dialogs beside
//   it, over the windows of PARENT and PARENT_NEXT.
// PARENT: the handle of the window it belongs to at the start, or nothing.
// PARENT_MODAL: "1": it holds that window.
// PARENT_NEXT: the handle that "Another" gives it.
// PARENT_SERVES: "1": it also shows other apps' file dialogs, so the portal service may ask whether it
//   is there. It takes no request.
import { useState, type FC } from "react";
import { serveFileRequests } from "@rouge-kit/apps";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FIRST = process.env.PARENT || undefined;
const NEXT = process.env.PARENT_NEXT || undefined;
const IS_MODAL = process.env.PARENT_MODAL === "1";
const HAS_ORDINARY = process.env.PARENT_BESIDE === "1";
/** How long the app answers nothing after "Stuck", and after "Stuck later", which begins once the press is over. */
const STUCK_MS = 6000;
const LATER_MS = 1000;
const BETWEEN_MS = 400;

function beStuck(): void {
  const end = Date.now() + STUCK_MS;
  while (Date.now() < end);
}

if (process.env.PARENT_SERVES === "1") {
  serveFileRequests({ serves: ["openFiles"], choose: () => Promise.resolve({ kind: "canceled" }), active: () => [] });
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  bg-surface-1
`;

const Button = tiwi.view`
  w-[40px]
  h-[24px]
`;

const Said = tiwi.text`
  text-primary
`;

//
// Component.
//

const Beside: FC = () => {
  const [presses, setPresses] = useState(0);
  const [asked, setAsked] = useState<readonly string[]>([]);
  const [isSecondModal, setSecondModal] = useState(true);
  const [instead, setInstead] = useState<"none" | "empty" | "filled">("none");

  const close = (handle: string) => setAsked(all => all.filter(h => h !== handle));

  const openInstead = () => {
    setAsked([]);
    setInstead("empty");
    setTimeout(() => setInstead("filled"), LATER_MS);
  };

  return (
    <>
      <Window id="ordinary" title="Ordinary" onClose={() => {}}>
        <Page testID="wp-ordinary">
          <Button testID="wp-ask" onPress={() => setAsked([FIRST, NEXT].filter(h => h !== undefined))} />
          <Button testID="wp-count" onPress={() => setPresses(n => n + 1)} />
          <Button testID="wp-second" onPress={() => setSecondModal(is => !is)} />
          <Button testID="wp-stuck" onPress={beStuck} />
          <Button testID="wp-done" onPress={() => FIRST && close(FIRST)} />
          <Button testID="wp-instead" onPress={openInstead} />
          <Said>{`pressed ${presses}`}</Said>
        </Page>
      </Window>
      {asked.map(handle => (
        <Window
          key={handle}
          id={handle === FIRST ? "first" : "second"}
          title="Open"
          parent={{ handle }}
          isModal={handle === FIRST || isSecondModal}
          onClose={() => close(handle)}
        >
          <Page />
        </Window>
      ))}
      {instead !== "none" && (
        <Window id="instead" title="Instead" onClose={() => setInstead("none")}>
          {instead === "filled" && <Page />}
        </Window>
      )}
    </>
  );
};

const App: FC = () => {
  const [handle, setHandle] = useState(FIRST);
  const [isModal, setModal] = useState(IS_MODAL);
  const [isOpen, setOpen] = useState(true);

  const openLater = (next: string | undefined) => {
    setOpen(false);
    setTimeout(() => {
      setHandle(next);
      setOpen(true);
    }, BETWEEN_MS);
  };

  if (!isOpen) return null;
  return (
    <Window id="dialog" title="Open" parent={handle ? { handle } : undefined} isModal={isModal} onClose={() => setOpen(false)}>
      <Page testID="wp-page">
        <Button testID="wp-modal" onPress={() => setModal(is => !is)} />
        <Button testID="wp-another" onPress={() => setHandle(NEXT)} />
        <Button testID="wp-stuck" onPress={beStuck} />
        <Button testID="wp-stuck-later" onPress={() => setTimeout(beStuck, LATER_MS)} />
        <Button testID="wp-close" onPress={() => setOpen(false)} />
        <Button testID="wp-alone" onPress={() => openLater(undefined)} />
        <Button testID="wp-again" onPress={() => openLater(FIRST)} />
      </Page>
    </Window>
  );
};

render(HAS_ORDINARY ? <Beside /> : <App />);
