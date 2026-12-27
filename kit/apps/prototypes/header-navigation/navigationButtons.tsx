// Back and Forward (T545) joined in one shape, as Files has them (the owner, 2026-12-18, T184). They
// walk the places the window showed, in order: an area chosen in the sidebar is a step too, so Back from
// an area's page goes to the area seen before it. Both are drawn disabled when there is nowhere to go.
// They are the library's standard commands, so the keys, the mouse's back and forward buttons and,
// once it is built, the sideways swipe (T973) do the same.
import type { FC } from "react";
import { Back, Forward, useCommand } from "@rouge-kit/commands";
import { IconButton, JoinedButtons } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";

//
// Props.
//

interface NavigationButtonsProps {
  readonly testID: string;
}

//
// Component.
//

export const NavigationButtons: FC<NavigationButtonsProps> = props => {
  const { testID } = props;
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  return (
    <JoinedButtons label={t`Navigation`} testID={testID}>
      <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />
      <IconButton icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />
    </JoinedButtons>
  );
};
