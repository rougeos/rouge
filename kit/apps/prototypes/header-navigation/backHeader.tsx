// Pattern A (T545): Back alone (backButton.tsx), then the page's title.
import type { FC } from "react";
import { BackButton } from "./backButton.tsx";
import type { HeaderLook } from "./headerLook.ts";
import { PageHeaderBar } from "./pageHeaderBar.tsx";
import { PageTitle } from "./pageTitle.tsx";

//
// Props.
//

interface BackHeaderProps {
  readonly look: HeaderLook;
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
  readonly testID: string;
}

//
// Component.
//

export const BackHeader: FC<BackHeaderProps> = props => {
  const { look, title, isTitleInPage, testID } = props;

  return (
    <PageHeaderBar look={look} isStartPlain={look.backFill === "plain"} testID={testID}>
      <BackButton look={look} testID={`${testID}-back`} />
      <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align="start" testID={`${testID}-title`} />
    </PageHeaderBar>
  );
};
