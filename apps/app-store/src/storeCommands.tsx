import type { FC } from "react";
import { Back, useCommandHandler } from "@rouge-kit/commands";
import { FindApps } from "./commands.ts";

//
// Props.
//

interface StoreCommandsProps {
  readonly canGoBack: boolean;
  readonly canFind: boolean;
  readonly onBack: () => void;
  readonly onFind: () => void;
}

//
// Component.
//

// What Software's toolbar does, as the window's commands: for their keys and the menu bar.
export const StoreCommands: FC<StoreCommandsProps> = props => {
  const { canGoBack, canFind, onBack, onFind } = props;
  useCommandHandler(Back, onBack, { isEnabled: canGoBack });
  useCommandHandler(FindApps, onFind, { isEnabled: canFind });
  return null;
};
