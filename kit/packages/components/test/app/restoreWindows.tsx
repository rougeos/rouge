// An app that the desktop brings back the windows of (test/restore.py, T426; docs/app-structure.md,
// "Launches"). It keeps the rows of RESTORE_ROWS and renders no window before its first launch: for
// `restore` the rows that the list names, for `activate` those of RESTORE_OPEN when none is open. With
// RESTORE_ONE it has one window without an `id` instead, which it renders from the start.
//
// Each launch is written to RESTORE_OUT, a JSON line each, with the time it came. RESTORE_ANSWER: what
// the handler of `restore` answers with, a promise that resolves after that many milliseconds, or
// `never`. With RESTORE_ANOTHER, an `activate` to an app with windows opens one more, as an editor does.
// RESTORE_ASKS: the `id`s that it asks about as it starts, whether the desktop has forgotten
// them; what it is told is written beside RESTORE_OUT. With RESTORE_REFUSES it is a version that cannot
// use its rows: it has one window that says so, not a restorable one, and brings nothing back.
import { appendFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { WindowFrame } from "@rouge-kit/components";
import { forgottenWindows, onLaunch, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.RESTORE_OUT ?? "";
const ROWS: readonly string[] = JSON.parse(process.env.RESTORE_ROWS ?? "[]");
const OPEN: readonly string[] = JSON.parse(process.env.RESTORE_OPEN ?? "[]");
const IS_ONE = process.env.RESTORE_ONE === "1";
const IS_ANOTHER = process.env.RESTORE_ANOTHER === "1";
const ANSWER = process.env.RESTORE_ANSWER;
const ASKS = process.env.RESTORE_ASKS;
const IS_REFUSING = process.env.RESTORE_REFUSES === "1";
const SIZE = { width: 320, height: 220 };
const MIN = { width: 200, height: 150 };

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const Document: FC<{ readonly id?: string; readonly onClose: () => void }> = props => {
  const { id, onClose } = props;
  const title = `Window ${id ?? "one"}`;

  return (
    <Window id={id} title={title} initialSize={SIZE} minSize={MIN} onClose={onClose}>
      <WindowFrame title={title} isAppWindow>
        <Page />
      </WindowFrame>
    </Window>
  );
};

const App: FC = () => {
  const [open, setOpen] = useState<readonly string[]>([]);
  useEffect(() => onLaunch(launch => {
    appendFileSync(OUT, JSON.stringify({ ...launch, at: Date.now() }) + "\n");
    if (IS_REFUSING) {
      return false;
    }
    if (launch.kind === "restore") {
      setOpen(now => [...new Set([...now, ...launch.windows.filter(id => ROWS.includes(id))])]);
      if (ANSWER) {
        return new Promise<void>(resolve => {
          if (ANSWER !== "never") setTimeout(resolve, Number(ANSWER));
        });
      }
    } else if (launch.kind === "activate") {
      setOpen(now => (!now.length ? OPEN : IS_ANOTHER ? [...now, `more${now.length}`] : now));
    }
  }), []);

  useEffect(() => {
    if (!ASKS) return;
    void forgottenWindows(JSON.parse(ASKS)).then(ids => {
      appendFileSync(`${OUT}.forgotten`, JSON.stringify({ ids: ids ?? "nobody knows", at: Date.now() }) + "\n");
    });
  }, []);

  if (IS_REFUSING) {
    return (
      <Window title="Refuses" initialSize={SIZE} minSize={MIN} isRestorable={false} onClose={() => {}}>
        <WindowFrame title="Refuses" isAppWindow>
          <Page />
        </WindowFrame>
      </Window>
    );
  }

  if (IS_ONE) return <Document onClose={() => {}} />;

  return open.map(id => <Document key={id} id={id} onClose={() => setOpen(now => now.filter(other => other !== id))} />);
};

render(<App />);
