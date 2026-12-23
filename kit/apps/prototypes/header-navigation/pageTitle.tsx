// The page's title in its header (T545): one line in the primary ink, at the look's size and weight,
// cut with an ellipsis when it does not fit, dimmer when the window is inactive. A new page's title
// takes the old one's place with the library's blur cross-fade (CrossFade, D214); the box takes the
// new width at once, so that nothing beside it slides: the header's controls stay where the pointer
// left them.
//
// When the look has the title in the page, the header's own is 14 pt semibold and drawn only while
// the page's has scrolled under the header.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade, Row } from "@rouge-kit/components";
import { headerText, type HeaderLook } from "./headerLook.ts";

//
// Props.
//

interface PageTitleProps {
  readonly look: HeaderLook;
  readonly title: string;
  /** The page's own large title is in view, so the header draws none. */
  readonly isTitleInPage: boolean;
  /** At the header's start (after its controls), or centered on it. */
  readonly align: "start" | "center";
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink
  text-primary
  inactive:text-tertiary
  transition
  motion-state

  ${{
    align: {
      start: `
        grow
        px-1
      `,
      center: `
        justify-center
      `,
    },
    isAway: `opacity-0`,
  }}
`;

//
// Component.
//

export const PageTitle: FC<PageTitleProps> = props => {
  const { look, title, isTitleInPage, align, testID } = props;

  return (
    <Layout role="heading" aria-label={title} $align={align} $isAway={isTitleInPage} testID={testID} style={headerText(look)}>
      <CrossFade align={align} resize="instant" testID={`${testID}-text`}>{title}</CrossFade>
    </Layout>
  );
};
