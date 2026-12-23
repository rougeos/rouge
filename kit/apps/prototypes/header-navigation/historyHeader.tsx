// Pattern B (T545): Back and Forward joined in one shape, as Files has them (the owner,
// 2026-12-18, T184), then the page's title. They walk the places the window showed, in order:
// an area chosen in the sidebar is a step too, so Back from an area's page goes to the area seen
// before it. Both are drawn disabled when there is nowhere to go.
import type { FC } from "react";
import { useCommand } from "@rouge-kit/commands";
import { IconButton, JoinedButtons, Row } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { Back, Forward } from "./commands.ts";
import type { HeaderLook } from "./headerLook.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface HistoryHeaderProps {
  readonly look: HeaderLook;
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
  readonly testID: string;
}

//
// Component.
//

export const HistoryHeader: FC<HistoryHeaderProps> = props => {
  const { look, title, isTitleInPage, testID } = props;
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  const isPlain = look.backFill === "plain";
  const buttons = [
    <IconButton key="back" size={look.controlSize} isBare={isPlain} icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />,
    <IconButton key="forward" size={look.controlSize} isBare={isPlain} icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />,
  ];

  return (
    <PageHeaderBar look={look} isStartPlain={isPlain} testID={testID}>
      {isPlain ? (
        <Row role="group" aria-label={t`Navigation`} testID={`${testID}-navigation`}>{buttons}</Row>
      ) : (
        <JoinedButtons size={look.controlSize} label={t`Navigation`} testID={`${testID}-navigation`}>{buttons}</JoinedButtons>
      )}
      <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align="start" testID={`${testID}-title`} />
    </PageHeaderBar>
  );
};
