// A button that runs a command (docs/commands.md, "Controls"): its label is the command's title
// unless given one, it is disabled while the command cannot run from here, and a press runs it
// from this button's scope up.
import type { Command } from "@rouge-kit/commands";
import { useCommand } from "@rouge-kit/commands";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { FC, ReactNode } from "react";
import { Button, type ButtonVariant } from "./button.tsx";
import type { ControlSize } from "./scale.ts";

//
// Props.
//

export interface CommandButtonProps {
  /** A command without an input (one with an input is run from a menu item, or by a control of
   *  one's own with `useCommand(c).invoke(input)`). */
  readonly command: Command<string, void>;
  readonly variant?: ButtonVariant;
  readonly size?: ControlSize;
  readonly icon?: IconData;
  readonly testID?: string;
  /** The command destroys something: the click that brings the window forward does not run it. */
  readonly isDestructive?: boolean;
  /** The label, when it says more than the command's title. */
  readonly children?: ReactNode;
}

//
// Component.
//

export const CommandButton: FC<CommandButtonProps> = props => {
  const { command, variant, size, icon, testID, isDestructive, children } = props;
  const c = useCommand(command);

  return (
    <Button variant={variant} size={size} icon={icon} label={c.title} shortcut={c.shortcut} isDisabled={!c.isEnabled} testID={testID} isDestructive={isDestructive} onPress={() => c.invoke()}>
      {children ?? c.title}
    </Button>
  );
};
