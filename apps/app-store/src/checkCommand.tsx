// The menu's Check for Updates: it runs from any page (T2982).
import type { FC } from "react";
import { useCommandHandler } from "@rouge-kit/commands";
import { CheckForUpdates } from "./commands.ts";

//
// Props.
//

interface CheckCommandProps {
  readonly isEnabled: boolean;
  readonly onCheck: () => void;
}

//
// Component.
//

export const CheckCommand: FC<CheckCommandProps> = props => {
  const { isEnabled, onCheck } = props;
  useCommandHandler(CheckForUpdates, onCheck, { isEnabled });
  return null;
};
