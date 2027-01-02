// What Back and Forward do in this window, said once: the header's buttons, the keys and a mouse's
// back and forward buttons all run these (app-structure.md, "A window with pages"). It draws nothing.
import type { FC } from "react";
import { Back, Forward, useCommandHandler } from "@rouge-kit/commands";

//
// Props.
//

interface PageCommandsProps {
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly onBack: () => void;
  readonly onForward: () => void;
}

//
// Component.
//

export const PageCommands: FC<PageCommandsProps> = props => {
  const { canGoBack, canGoForward, onBack, onForward } = props;
  useCommandHandler(Back, onBack, { isEnabled: canGoBack });
  useCommandHandler(Forward, onForward, { isEnabled: canGoForward });
  return null;
};
