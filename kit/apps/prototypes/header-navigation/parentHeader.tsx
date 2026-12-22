// Pattern D (T545), of the study's: Back names where it goes. A button with the chevron and the
// parent page's name at the start ("‹ Wi‑Fi"), and the page's title centered on the card, as the
// iOS navigation bar does, so that a person who is lost reads where Back leads before pressing
// it, without a tooltip. On an area's own page there is no parent to name and the button is not
// drawn; the title, centered, does not move. A long parent's name is cut first (the button is at
// most 136 pt wide), and the title keeps clear of it on both sides so that it stays centered.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useCommand } from "@rouge-kit/commands";
import { Button, Row } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { Back } from "./commands.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface ParentHeaderProps {
  /** The name of the page Back goes to; none on an area's own page. */
  readonly parentTitle: string | undefined;
  readonly title: string;
  readonly testID: string;
}

//
// Style.
//

// The title over the whole bar, kept clear of the button's widest on both sides.
const TitleLayer = tiwi(Row)`
  absolute
  inset-0
  items-center
  px-[152px]
`;

const BackSlot = tiwi(Row)`
  items-center
  shrink-0
  max-w-[136px]
`;

//
// Component.
//

export const ParentHeader: FC<ParentHeaderProps> = props => {
  const { parentTitle, title, testID } = props;
  const back = useCommand(Back);

  return (
    <PageHeaderBar testID={testID}>
      <TitleLayer role="none">
        <PageTitle title={title} align="center" testID={`${testID}-title`} />
      </TitleLayer>
      {parentTitle === undefined ? null : (
        <BackSlot role="none">
          <Button icon={chevronLeft} label={t`Back to ${parentTitle}`} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()}>
            {parentTitle}
          </Button>
        </BackSlot>
      )}
    </PageHeaderBar>
  );
};
