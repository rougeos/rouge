import { useContext, type FC } from "react";
import { Back, Forward, Quit, Reload, useCommandHandler } from "@rouge-kit/commands";
import { WindowActionsContext } from "@rouge-kit/react";
import { OpenLocation, Stop } from "./commands.ts";

//
// Props.
//

interface BrowserCommandsProps {
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly isLoading: boolean;
  readonly onOpenLocation: () => void;
  readonly onBack: () => void;
  readonly onForward: () => void;
  readonly onReload: () => void;
  readonly onStop: () => void;
}

//
// Component.
//

// What Cosmos's toolbar does, as the window's commands: for their keys and the menu bar. The
// window's Quit action checks for unfinished work.
export const BrowserCommands: FC<BrowserCommandsProps> = props => {
  const { canGoBack, canGoForward, isLoading, onOpenLocation, onBack, onForward, onReload, onStop } = props;
  const actions = useContext(WindowActionsContext);
  useCommandHandler(Quit, () => actions?.quit(), { isEnabled: !!actions });
  useCommandHandler(OpenLocation, onOpenLocation);
  useCommandHandler(Back, onBack, { isEnabled: canGoBack });
  useCommandHandler(Forward, onForward, { isEnabled: canGoForward });
  useCommandHandler(Reload, onReload, { isEnabled: !isLoading });
  useCommandHandler(Stop, onStop, { isEnabled: isLoading });
  return undefined;
};
