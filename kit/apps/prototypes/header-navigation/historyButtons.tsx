// Back and Forward (T545, pattern B) joined in one shape, as Files has them (the owner, 2026-12-18,
// T184), or their icons alone. They walk the places the window showed, in order: an area chosen in the
// sidebar is a step too, so Back from an area's page goes to the area seen before it. Both are drawn
// disabled when there is nowhere to go.
import type { FC } from "react";
import { Back, Forward, useCommand } from "@rouge-kit/commands";
import { IconButton, JoinedButtons, Row } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { HeaderLook } from "./headerLook.ts";

//
// Props.
//

interface HistoryButtonsProps {
  readonly look: HeaderLook;
  readonly testID: string;
}

//
// Component.
//

export const HistoryButtons: FC<HistoryButtonsProps> = props => {
  const { look, testID } = props;
  const back = useCommand(Back);
  const forward = useCommand(Forward);
  const isPlain = look.backFill === "plain";
  const buttons = [
    <IconButton key="back" size={look.controlSize} isBare={isPlain} icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />,
    <IconButton key="forward" size={look.controlSize} isBare={isPlain} icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />,
  ];

  return isPlain ? (
    <Row role="group" aria-label={t`Navigation`} testID={`${testID}-navigation`}>{buttons}</Row>
  ) : (
    <JoinedButtons size={look.controlSize} label={t`Navigation`} testID={`${testID}-navigation`}>{buttons}</JoinedButtons>
  );
};
