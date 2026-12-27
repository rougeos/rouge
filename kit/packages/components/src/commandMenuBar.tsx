// A window's menu bar drawn from its registry (docs/commands.md, "Menus" and "The shell's menu
// bar"): the menus the window declared (useCommandRegistry), their items' state from outside any
// scope, as a key's, and each item run as the menu bar runs it. The desktop's global bar (D80)
// draws an app's this way in the prototype; on our desktop the shell will read the same
// publication from the core.
import { useRegistryVersion, type CommandRegistry, type MenuBarMenu as CommandsMenu } from "@rouge-kit/commands";
import type { FC, ReactNode } from "react";
import { commandEntries } from "./command-menu.ts";
import { MenuBar, type MenuBarMenu } from "./menuBar.tsx";

//
// Props.
//

export interface CommandMenuBarProps {
  readonly registry: CommandRegistry;
  /** Previews only: this menu (by title) open. */
  readonly defaultOpen?: string;
  /** As MenuBar's. */
  readonly openRequest?: number;
  /** As MenuBar's: a title's key is `${testID}-${its title in lower case}`. */
  readonly testID: string;
  /** Renders a title, as MenuBar's. */
  readonly title: (menu: MenuBarMenu) => ReactNode;
}

//
// Component.
//

export const CommandMenuBar: FC<CommandMenuBarProps> = props => {
  const { registry, defaultOpen, openRequest, testID, title } = props;
  useRegistryVersion(registry);
  const menus: readonly CommandsMenu[] = registry.menus;

  return (
    <MenuBar
      menus={menus.map((m) => ({ title: m.title, entries: commandEntries(registry.resolveMenu(m.items)) }))}
      defaultOpen={defaultOpen}
      openRequest={openRequest}
      testID={testID}
      title={title}
      onAction={(value) => registry.invokeMenuItem(menus.flatMap((m) => m.items), value)}
    />
  );
};
