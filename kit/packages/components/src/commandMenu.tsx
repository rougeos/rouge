// A menu button whose items are commands (docs/commands.md, "Menus"): Menu, with its entries
// built from a menu tree and the registry, each item run from this menu's scope up.
import { useCommandPlace, useRegistryVersion, type MenuItem } from "@rouge-kit/commands";
import type { FC, ReactNode } from "react";
import { commandEntries } from "./command-menu.ts";
import { Menu } from "./menu.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface CommandMenuProps {
  /** The popup's accessible name. */
  readonly label: Text;
  readonly items: readonly MenuItem[];
  readonly align?: "start" | "center" | "end";
  readonly testID?: string;
  /** The trigger: a pressable control, as Menu's. */
  readonly trigger: ReactNode;
}

//
// Component.
//

export const CommandMenu: FC<CommandMenuProps> = props => {
  const { label, items, align, testID, trigger } = props;
  const { registry, scope } = useCommandPlace();
  useRegistryVersion(registry);

  return (
    <Menu
      label={label}
      entries={commandEntries(registry.resolveMenu(items, scope))}
      align={align}
      testID={testID}
      trigger={trigger}
      onAction={(value) => registry.invokeMenuItem(items, value, scope)}
    />
  );
};
