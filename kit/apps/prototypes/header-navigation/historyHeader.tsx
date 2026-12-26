// Pattern B (T545): Back and Forward joined (historyButtons.tsx), then the page's title.
import type { FC } from "react";
import type { HeaderLook } from "./headerLook.ts";
import { HistoryButtons } from "./historyButtons.tsx";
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

  return (
    <PageHeaderBar look={look} isStartPlain={look.backFill === "plain"} testID={testID}>
      <HistoryButtons look={look} testID={testID} />
      <PageTitle look={look} title={title} isTitleInPage={isTitleInPage} align="start" testID={`${testID}-title`} />
    </PageHeaderBar>
  );
};
