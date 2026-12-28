// Back and Forward joined in one shape, as Files has them (T545; the owner, 2026-12-18, T184).
// They are the library's standard commands (@rouge-kit/commands, `Back` and `Forward`): the app
// says once what they do, with `useCommandHandler`, and these buttons, the keys, the menu and a
// mouse's back and forward buttons then all do the same. Each is drawn disabled while its command
// cannot run. So there is nothing to pass.
import { Back, Forward } from "@rouge-kit/commands";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { FC } from "react";
import { CommandIconButton } from "./commandIconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";

//
// Props.
//

export interface NavigationButtonsProps {
  /** The group's test id; the buttons' are `<id>-back` and `<id>-forward`. */
  readonly testID?: string;
}

//
// Component.
//

export const NavigationButtons: FC<NavigationButtonsProps> = props => {
  const { testID } = props;

  return (
    <JoinedButtons label={t`Navigation`} testID={testID}>
      <CommandIconButton command={Back} icon={chevronLeft} testID={testID && `${testID}-back`} />
      <CommandIconButton command={Forward} icon={chevronRight} testID={testID && `${testID}-forward`} />
    </JoinedButtons>
  );
};
