// Pattern D (T545), of the study's: Back names where it goes. A button with the chevron and the
// parent page's name at the start ("‹ Wi‑Fi"), and the page's title centered, as the iOS
// navigation bar does, so that a person who is lost reads where Back leads before pressing it,
// without a tooltip. On an area's own page there is no parent to name and the button is not
// drawn; the title, centered, does not move.
//
// A long title, as the classic guideline has a centered title do: centered while it fits, then it
// slides off center toward the end, taking all the room between Back and the end, and only then is
// it cut with an ellipsis. Built with flex alone (the renderer has no grid and no flex basis): the
// two sides grow alike from the same width, Back at the start and, at the end, a stand-in as wide
// as Back that draws nothing; the stand-in gives its room first. A long parent's name is cut at
// 136 pt. The button's name changes at once, not with the cross-fade: a Button's label is a text
// and cannot hold a CrossFade (known since T532; a task only if the owner leans to this pattern).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useCommand } from "@rouge-kit/commands";
import { Button, Icon, Row } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { Back } from "./commands.ts";
import { PageHeaderBar, type HeaderPlacement } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface ParentHeaderProps {
  readonly placement: HeaderPlacement;
  /** The name of the page Back goes to; none on an area's own page. */
  readonly parentTitle: string | undefined;
  readonly title: string;
  readonly testID: string;
}

//
// Style.
//

const StartSide = tiwi.view`
  flex
  flex-row
  items-center
  grow
  shrink-0
`;

const EndSide = tiwi(Row)`
  items-center
  justify-end
  grow
  shrink-100
`;

const BackSlot = tiwi(Row)`
  items-center
  shrink-0
  max-w-[136px]
`;

// As wide as Back: the regular button's padding (8), icon (14), gap (6) and 13 pt label, drawing
// nothing (scale.ts, "regular").
const StandIn = tiwi(Row)`
  items-center
  shrink
  max-w-[136px]
  px-2
  gap-1.5
  opacity-0
`;

const StandInText = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

export const ParentHeader: FC<ParentHeaderProps> = props => {
  const { placement, parentTitle, title, testID } = props;
  const back = useCommand(Back);

  return (
    <PageHeaderBar placement={placement} testID={testID}>
      <StartSide role="none">
        {parentTitle === undefined ? null : (
          <BackSlot role="none">
            <Button icon={chevronLeft} label={t`Back to ${parentTitle}`} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()}>
              {parentTitle}
            </Button>
          </BackSlot>
        )}
      </StartSide>
      <PageTitle title={title} align="center" testID={`${testID}-title`} />
      <EndSide role="none">
        {parentTitle === undefined ? null : (
          <StandIn role="none">
            <Icon icon={chevronLeft} size={14} />
            <StandInText role="none">{parentTitle}</StandInText>
          </StandIn>
        )}
      </EndSide>
    </PageHeaderBar>
  );
};
