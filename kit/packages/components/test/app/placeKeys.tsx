// Shortcuts on a keyboard layout without Latin letters (test/place_keys.py, T1797): commands on
// several keys and the names of those that ran, a field, a password field, and a popover with a field.
// PLACE_KEYS_IN=piece draws it in a piece of the shell, else it is a window.
import { useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { render, ShellSurface, usePassword } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Popover, TextInput } from "../../src/index.ts";

//
// Constants.
//

const Quit = command("key.quit", { title: "Quit" });
const Close = command("key.close", { title: "Close" });
const Settings = command("key.settings", { title: "Settings" });
const Semicolon = command("key.semicolon", { title: "Semicolon" });
const Slash = command("key.slash", { title: "Slash" });
const Next = command("key.next", { title: "Next" });
const Larger = command("key.larger", { title: "Larger" });
const Own = command("key.own", { title: "Own" });
const COMMANDS = [Quit, Close, Settings, Semicolon, Slash, Next, Larger, Own] as const;
const KEYMAP = defineShortcuts(COMMANDS, {
  "key.quit": "Mod+Q",
  "key.close": "Mod+W",
  "key.settings": "Mod+,",
  "key.semicolon": "Mod+;",
  "key.slash": "Mod+/",
  "key.next": "Mod+Shift+]",
  "key.larger": "Mod++",
  "key.own": "Ctrl+J",
});

//
// Props.
//

interface HandlerProps {
  readonly of: (typeof COMMANDS)[number];
  readonly onRun: (id: string) => void;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  gap-2
  p-2
  bg-surface-1
`;

const Out = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const Handler: FC<HandlerProps> = props => {
  const { of, onRun } = props;
  useCommandHandler(of, () => onRun(of.id.slice("key.".length)));
  return undefined;
};

const Content: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const password = usePassword();
  const [ran, setRan] = useState<readonly string[]>([]);
  const [isOpen, setIsOpen] = useState(false);
  const hasRun = ran.join(" ") || "nothing";
  const secret = password.isEmpty ? "empty" : "filled";
  return (
    <CommandWindow registry={registry}>
      {COMMANDS.map(c => <Handler key={c.id} of={c} onRun={id => setRan(before => [...before, id])} />)}
      <Page>
        <TextInput label="Text" testID="text" spelling="off" />
        <TextInput label="Secret" isSecure password={password} testID="secret" />
        <Button testID="more" onPress={() => setIsOpen(true)}>More</Button>
        <Out testID="out-ran" aria-label={`out-ran=${hasRun}`}>{hasRun}</Out>
        <Out testID="out-secret" aria-label={`out-secret=${secret}`}>{secret}</Out>
        {isOpen && (
          <Popover label="More" anchor="more" onClose={() => setIsOpen(false)}>
            <TextInput label="Inside" testID="inside" shouldAutoFocus spelling="off" />
          </Popover>
        )}
      </Page>
    </CommandWindow>
  );
};

render(process.env.PLACE_KEYS_IN === "piece" ? (
  <ShellSurface name="place-keys" level="aboveWindows" edge="top" isSpaceReserved thickness={300} keyboard="onPress">
    <Content />
  </ShellSurface>
) : <Content />);
