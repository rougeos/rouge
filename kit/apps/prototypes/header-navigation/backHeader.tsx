// Pattern A (T545): Back alone, then the page's title. Back goes to the page that holds this one;
// on an area's own page it is drawn disabled rather than hidden, so that the title never moves
// (a command that cannot run is drawn disabled, kit/docs/commands.md).
import type { FC } from "react";
import { useCommand } from "@rouge-kit/commands";
import { IconButton } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { Back } from "./commands.ts";
import { PageHeaderBar, type HeaderPlacement } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface BackHeaderProps {
  readonly placement: HeaderPlacement;
  readonly title: string;
  readonly testID: string;
}

//
// Component.
//

export const BackHeader: FC<BackHeaderProps> = props => {
  const { placement, title, testID } = props;
  const back = useCommand(Back);

  return (
    <PageHeaderBar placement={placement} testID={testID}>
      <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />
      <PageTitle title={title} align="start" testID={`${testID}-title`} />
    </PageHeaderBar>
  );
};
