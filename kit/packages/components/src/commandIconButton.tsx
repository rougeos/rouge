// An icon button that runs a command (docs/commands.md, "Controls"): named by the command's
// title, its tooltip the title and the shortcut, disabled while the command cannot run from
// here, checked while its handler says so.
import type { Command } from "@rouge-kit/commands";
import { useCommand } from "@rouge-kit/commands";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { FC } from "react";
import { IconButton, type IconButtonVariant } from "./iconButton.tsx";
import type { ControlSize } from "./scale.ts";
import { Tooltip } from "./tooltip.tsx";

//
// Props.
//

export interface CommandIconButtonProps {
  /** A command without an input (one with an input is run from a menu item, or by a control of
   *  one's own with `useCommand(c).invoke(input)`). */
  readonly command: Command<string, void>;
  readonly icon: IconData;
  readonly variant?: IconButtonVariant;
  readonly size?: ControlSize;
  readonly testID?: string;
}

//
// Component.
//

export const CommandIconButton: FC<CommandIconButtonProps> = props => {
  const { command, icon, variant, size, testID } = props;
  const c = useCommand(command);

  return (
    <Tooltip label={c.title} shortcut={c.shortcut} testID={testID ? `${testID}-tip` : undefined}>
      <IconButton
        label={c.title}
        icon={icon}
        variant={variant}
        size={size}
        isChecked={c.isChecked}
        shortcut={c.shortcut}
        isDisabled={!c.isEnabled}
        testID={testID}
        onPress={() => c.invoke()}
      />
    </Tooltip>
  );
};
