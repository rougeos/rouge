// The page's title in its header (T545): one line, 13 pt semibold in the primary ink as the
// window's title and the toolbar's are, cut with an ellipsis when it does not fit, dimmer when the
// window is inactive. A new page's title takes the old one's place with the library's blur
// cross-fade (CrossFade, D214); the box takes the new width at once, so that nothing beside it
// slides: the header's controls stay where the pointer left them.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade, Row } from "@rouge-kit/components";

//
// Props.
//

interface PageTitleProps {
  readonly title: string;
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
  text-xs
  font-semibold
  text-primary
  inactive:text-tertiary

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
  }}
`;

//
// Component.
//

export const PageTitle: FC<PageTitleProps> = props => {
  const { title, align, testID } = props;

  return (
    <Layout role="heading" aria-label={title} $align={align} testID={testID}>
      <CrossFade align={align} resize="instant" className="shrink" testID={`${testID}-text`}>{title}</CrossFade>
    </Layout>
  );
};
