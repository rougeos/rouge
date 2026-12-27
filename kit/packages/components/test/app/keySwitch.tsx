// Trial (T1796), never lands: fields on a window, in a popup and on a layer surface, while the key
// for shortcuts is turned by the file named in TRIAL_KEYS_FILE.
import { readFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, ShellSurface } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { Button, Popover } from "../../src/index.ts";

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  gap-2
  p-3
  bg-surface-1
`;

const Field = tiwi.input`
  w-60
  h-8
  bg-fill-2
`;

const Out = tiwi.text`
  text-xs
  text-primary
`;

/** What the file says, turned into the renderer's switch. */
function useKeys(): string {
  const [keys, setKeys] = useState("command");
  useEffect(() => {
    const host = loadHost() as unknown as { trialKeys(isLogo: boolean): void };
    let last = "command";
    const timer = setInterval(() => {
      const now = readFileSync(process.env.TRIAL_KEYS_FILE!, "utf8").trim();
      if (now === last || (now !== "command" && now !== "control")) return;
      last = now;
      host.trialKeys(now === "command");
      setKeys(now);
    }, 20);
    return () => clearInterval(timer);
  }, []);
  return keys;
}

// A popup's element with no text field (T2043): it counts the chord by the name it arrives with.
const Chords = tiwi.view`
  w-60
  h-8
  bg-fill-2
`;

const PopupChords: FC = () => {
  const [seen, setSeen] = useState("");
  return (
    <>
      <Chords testID="p" focusable autoFocus aria-label="Popup chords" keys={["Mod+j", "Ctrl+j"]}
        onKeyDown={e => setSeen(s => `${s}${e.cmd ? "M" : "C"}`)} />
      <Out testID="p-seen" aria-label={`p-seen=${seen}`}>{seen}</Out>
    </>
  );
};

const Window: FC = () => {
  const keys = useKeys();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Page>
      <Field testID="w" aria-label="Window field" />
      <Out testID="out-keys" aria-label={`out-keys=${keys}`}>{keys}</Out>
      <Button testID="open" onPress={() => setIsOpen(true)}>Open</Button>
      {isOpen ? (
        <Popover anchor="open" label="Details" onClose={() => setIsOpen(false)} testID="pop">
          <PopupChords />
        </Popover>
      ) : undefined}
    </Page>
  );
};

const Piece: FC = () => {
  const keys = useKeys();
  return (
    <ShellSurface name="keys-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={70} keyboard="onPress">
      <Page>
        <Field testID="s" aria-label="Surface field" />
        <Out testID="out-keys" aria-label={`out-keys=${keys}`}>{keys}</Out>
      </Page>
    </ShellSurface>
  );
};

render(process.env.TRIAL_KEYS_MODE === "window" ? <Window /> : <Piece />);
