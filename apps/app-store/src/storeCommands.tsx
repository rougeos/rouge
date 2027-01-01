import type { FC } from "react";
import { Back, useCommandHandler } from "@rouge-kit/commands";

//
// Props.
//

interface StoreCommandsProps {
  readonly canGoBack: boolean;
  readonly onBack: () => void;
}

//
// Component.
//

// What Software's toolbar does, as the window's commands: for their keys and the menu bar. Find is
// the search field's own (`SearchField findCommand`).
export const StoreCommands: FC<StoreCommandsProps> = props => {
  const { canGoBack, onBack } = props;
  useCommandHandler(Back, onBack, { isEnabled: canGoBack });
  return null;
};
