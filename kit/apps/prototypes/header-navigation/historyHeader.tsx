// Pattern B (T545): Back and Forward joined in one shape, as Files has them (the owner,
// 2026-12-18, T184), then the page's title. They walk the places the window showed, in order:
// an area chosen in the sidebar is a step too, so Back from an area's page goes to the area seen
// before it. Both are drawn disabled when there is nowhere to go.
import type { FC } from "react";
import { useCommand } from "@rouge-kit/commands";
import { IconButton, JoinedButtons } from "@rouge-kit/components";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { Back, Forward } from "./commands.ts";
import { PageHeaderBar, type HeaderPlacement } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface HistoryHeaderProps {
  readonly placement: HeaderPlacement;
  readonly title: string;
  readonly testID: string;
}

//
// Component.
//

export const HistoryHeader: FC<HistoryHeaderProps> = props => {
  const { placement, title, testID } = props;
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  return (
    <PageHeaderBar placement={placement} testID={testID}>
      <JoinedButtons label={t`Navigation`} testID={`${testID}-navigation`}>
        <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />
        <IconButton icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />
      </JoinedButtons>
      <PageTitle title={title} align="start" testID={`${testID}-title`} />
    </PageHeaderBar>
  );
};
