// What the window can do now (T545): a handler for Back and for Forward, enabled when there is
// somewhere to go. Draws nothing.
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
