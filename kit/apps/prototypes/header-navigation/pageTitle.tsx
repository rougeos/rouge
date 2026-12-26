// The page's title in its header (T545): one line in the primary ink, at the look's size and weight,
// cut with an ellipsis when it does not fit, dimmer when the window is inactive. A new page's title
// takes the old one's place with the library's blur cross-fade (CrossFade, D214); the box takes the
// new width at once, so that nothing beside it slides: the header's controls stay where the pointer
// left them.
//
// When the look has the title in the page, the header's own is 14 pt semibold and drawn only while
// the page's has scrolled under the header. It comes and goes in place on the motion standard's
// Appear (kit/docs/motion.md): 0.25 s in, 0.2 s out, springs with no bounce (owner, 2026-12-23:
// "make sure to use our standard springs"). The class stands alone, with no `transition` beside it,
// which would win over it (T614).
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
  /** At the header's start (after its controls) over all the room there is; the same, but as wide as its
   *  text, so that what follows can give it room; or centered on the header. */
  readonly align: "start" | "inline" | "center";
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

  ${{
    align: {
      start: `
        grow
        px-1
      `,
      inline: `
        px-1
      `,
      center: `
        justify-center
      `,
    },
    presence: {
      always: ``,
      shown: `motion-appear`,
      away: `
        opacity-0
        motion-appear-out
      `,
    },
  }}
`;

//
// Component.
//

export const PageTitle: FC<PageTitleProps> = props => {
  const { look, title, isTitleInPage, align, testID } = props;
  const presence = look.titlePlace === "header" ? "always" : isTitleInPage ? "away" : "shown";

  return (
    <Layout role="heading" aria-label={title} $align={align} $presence={presence} testID={testID} style={headerText(look)}>
      <CrossFade align={align === "center" ? "center" : "start"} resize="instant" testID={`${testID}-text`}>{title}</CrossFade>
    </Layout>
  );
};
