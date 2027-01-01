// An app that asks for a folder over its windows (test/folder_choice.py, T2943; `chooseFolder` of
// @rouge-kit/system). It does what each line on its socket (CHOICE_SOCK) says, and writes a JSON line
// to CHOICE_OUT for each answer:
//
//   {"windows": ["a", "b"]}            the windows to have, each titled `Window a`
//   {"probe": "wayland:..."}           a further window, `probe`, a dialog of the one with that handle:
//                                      the compositor then says which window the handle names
//   {"ask": true, "windows": ["a"]}    the windows, and in the same tick a request
import { appendFileSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { useEffect, useState, type FC } from "react";
import { WindowFrame } from "@rouge-kit/components";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { chooseFolder } from "@rouge-kit/system";

//
// Constants.
//

interface Said {
  readonly windows?: readonly string[];
  readonly probe?: string | null;
  readonly ask?: boolean;
}

const SOCK = process.env.CHOICE_SOCK ?? "";
const OUT = process.env.CHOICE_OUT ?? "";
const fromSocket: { say: (said: Said) => void } = { say: () => {} };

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
  const [keys, setKeys] = useState<readonly string[]>(["a"]);
  const [probe, setProbe] = useState<string | null>(null);
  useEffect(() => {
    fromSocket.say = ({ windows, probe: handle, ask }) => {
      if (windows) setKeys(windows);
      if (handle !== undefined) setProbe(handle);
      if (ask) {
        void chooseFolder({ title: "Add a Folder" }).then(result => appendFileSync(OUT, `${JSON.stringify(result)}\n`));
      }
    };
  }, []);
  return (
    <>
      {keys.map(key => (
        <Window key={key} id={`window-${key}`} title={`Window ${key}`} initialSize={{ width: 300, height: 220 }} isRestorable={false}
          onClose={() => setKeys(now => now.filter(other => other !== key))}>
          <WindowFrame title={`Window ${key}`} isAppWindow>
            <Page />
          </WindowFrame>
        </Window>
      ))}
      {probe && (
        <Window key="probe" id="probe" title="probe" initialSize={{ width: 200, height: 120 }} isRestorable={false}
          parent={{ handle: probe }} onClose={() => setProbe(null)}>
          <Page />
        </Window>
      )}
    </>
  );
};

render(<App />);

rmSync(SOCK, { force: true });
createServer(client => {
  let text = "";
  client.on("data", data => {
    text += data;
    if (!text.includes("\n")) return;
    fromSocket.say(JSON.parse(text.slice(0, text.indexOf("\n"))) as Said);
    client.end("{}\n");
  });
}).listen(SOCK);
