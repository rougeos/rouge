// Windows that the desktop knows again by their `id` (test/window_names.py, T426; `<Window id isRestorable>`,
// docs/proposals/restoring-apps.md). NAMES_START has the windows of the start, and a socket at NAMES_SOCK
// takes one JSON line with those to render from then on, and answers `{}`:
//
//   [{"key":"a","id":"doc","size":[420,300],"isRestorable":false,"parent":"HANDLE"}]
//
// `key` is in the title, `Window a`; the others are the props of its `<Window>`, each left out where it is
// not given. The person's close takes one away.
import { rmSync } from "node:fs";
import { createServer } from "node:net";
import { useEffect, useState, type FC } from "react";
import { WindowFrame } from "@rouge-kit/components";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

interface Said {
  readonly key: string;
  readonly id?: string;
  readonly size?: readonly [number, number];
  readonly isRestorable?: boolean;
  readonly parent?: string;
}

const SOCK = process.env.NAMES_SOCK ?? "";
const START: readonly Said[] = JSON.parse(process.env.NAMES_START ?? "[]");
const MIN = { width: 200, height: 150 };

const fromSocket: { set: (windows: readonly Said[]) => void } = { set: () => {} };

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

const App: FC = () => {
  const [windows, setWindows] = useState(START);
  useEffect(() => {
    fromSocket.set = setWindows;
  }, []);
  return windows.map(({ key, id, size, isRestorable, parent }) => (
    <Window key={key} id={id} title={`Window ${key}`} minSize={MIN} isRestorable={isRestorable}
      initialSize={size && { width: size[0], height: size[1] }} parent={parent ? { handle: parent } : undefined}
      onClose={() => setWindows((now) => now.filter((other) => other.key !== key))}>
      <WindowFrame title={`Window ${key}`} isAppWindow>
        <Page testID={`page-${key}`} />
      </WindowFrame>
    </Window>
  ));
};

rmSync(SOCK, { force: true });
createServer((c) => {
  let said = "";
  c.on("data", (d) => {
    said += d;
    if (!said.endsWith("\n")) return;
    fromSocket.set(JSON.parse(said));
    c.end("{}\n");
  });
}).listen(SOCK);

render(<App />);
