import { useState, type FC } from "react";
import {
  CloseWindow, CommandWindow, defineShortcuts, Quit, role, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { Button, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { Window } from "@rouge-kit/react";
import { isolated } from "@rouge-kit/system";
import { SessionPicker } from "./sessionPicker.tsx";
import type { connectTerminal, newSession, Session } from "./sessions.ts";
import { Shell } from "./shell.tsx";

//
// Constants.
//

// Keep unshifted Control-W and Control-Q for the foreground program.
const KEYMAP = defineShortcuts([CloseWindow, Quit], {
  "window.close": { default: "Mod+Shift+W", mac: "Mod+W" },
  "app.quit": { default: "Mod+Shift+Q", mac: "Mod+Q" },
});
const MENUS: readonly MenuBarMenu[] = [
  { title: t`Terminal`, items: [role("quit")] },
  { title: t({ context: "menu title" })`File`, items: [role("close")] },
];

//
// Props.
//

interface Choice {
  readonly pair: Session;
  readonly environment: string;
  readonly name?: string;
}

interface TerminalProps {
  readonly defaultChoice?: Choice;
  readonly service?: { readonly create: typeof newSession; readonly connect: typeof connectTerminal };
}

//
// Style.
//

// The window uses the standard unified toolbar and content area.

//
// Component.
//

export const Terminal: FC<TerminalProps> = props => {
  const { defaultChoice, service } = props;
  const [choice, setChoice] = useState(defaultChoice);
  const registry = useCommandRegistry(KEYMAP, service ? MENUS : undefined);
  const title = choice ? isolated(choice.environment) : t`Terminal`;
  const frame = (
    <WindowFrame title={title} layout="unified" isAppWindow={!!service} width={800} height={520} testID="terminal"
      toolbar={
        <Toolbar label={title}>
          <ToolbarTitle title={title} subtitle={choice && (choice.name ? isolated(choice.name) : t`Shell`)} />
          <ToolbarSpace />
          {choice && (
            <Button variant="light" onPress={() => setChoice(undefined)} testID="terminal-sessions">
              <Tr>Sessions</Tr>
            </Button>
          )}
        </Toolbar>
      }>
      <WindowContent isAlone>
        {choice ? (
          <Shell pair={choice.pair} environment={choice.environment} connect={service?.connect} />
        ) : (
          <SessionPicker create={service?.create}
            onOpen={(pair, environment, name) => setChoice({ pair, environment, name })} />
        )}
      </WindowContent>
    </WindowFrame>
  );
  return service ? (
    <Window title={title} onClose={() => {}}>
      <CommandWindow registry={registry}>{frame}</CommandWindow>
    </Window>
  ) : frame;
};
