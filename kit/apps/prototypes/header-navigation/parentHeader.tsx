// Pattern D (T545), of the study's: Back names where it goes. A button with the chevron and the
// parent page's name at the start ("‹ Wi‑Fi", parentButton.tsx), and the page's title centered, as the
// iOS navigation bar does, so that a person who is lost reads where Back leads before pressing it,
// without a tooltip. On an area's own page there is no parent to name and the button is not
// drawn; the title, centered, does not move.
//
// A long title, as the classic guideline has a centered title do: centered while it fits, then it
// slides off center toward the end, taking all the room between Back and the end, and only then is
// it cut with an ellipsis. Built with flex alone: the two sides are equally wide, as what grows here
// grows from no width at all, and the start side is never narrower than Back.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HeaderLook } from "./headerLook.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";
import { ParentButton } from "./parentButton.tsx";

//
// Props.
//

interface ParentHeaderProps {
  readonly look: HeaderLook;
  /** The name of the page Back goes to; none on an area's own page. */
  readonly parentTitle: string | undefined;
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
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

const EndSide = tiwi.view`
  grow
`;

//
// Component.
//

export const ParentHeader: FC<ParentHeaderProps> = props => {
  const { look, parentTitle, title, isTitleInPage, testID } = props;

  return (
    <PageHeaderBar look={look} isStartPlain={look.backFill === "plain"} testID={testID}>
      <StartSide role="none">
        {parentTitle === undefined ? null : <ParentButton look={look} parentTitle={parentTitle} isInToolbar={false} testID={`${testID}-back`} />}
      </StartSide>
      <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align="center" testID={`${testID}-title`} />
      <EndSide role="none" />
    </PageHeaderBar>
  );
};
