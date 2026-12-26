// Back alone (T545, pattern A): it goes to the page that holds this one. On an area's own page it is
// drawn disabled rather than hidden, so that the title never moves (a command that cannot run is drawn
// disabled, kit/docs/commands.md).
import type { FC } from "react";
import { Back, useCommand } from "@rouge-kit/commands";
import { IconButton } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import type { HeaderLook } from "./headerLook.ts";

//
// Props.
//

interface BackButtonProps {
  readonly look: HeaderLook;
  readonly testID: string;
}

//
// Component.
//

export const BackButton: FC<BackButtonProps> = props => {
  const { look, testID } = props;
  const back = useCommand(Back);

  return (
    <IconButton size={look.controlSize} isBare={look.backFill === "plain"} icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={testID} onPress={() => back.invoke()} />
  );
};
