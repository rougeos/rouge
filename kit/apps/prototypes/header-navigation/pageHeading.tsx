// A page's title at the top of the page itself (T545), when the look has it there: large, on the
// column's edge as the groups' titles are, on one line, scrolling away with the page. It starts 12 pt
// under the header, where the header's soft edge ends, so that it is sharp at rest. The header
// draws it small once it has gone under (pageTitle.tsx). It is the new page's at once on a page
// change, as the content is.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { titleText, type HeaderLook } from "./headerLook.ts";

//
// Props.
//

interface PageHeadingProps {
  readonly look: HeaderLook;
  readonly title: string;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  max-w-[620px]
  self-center
  px-7
  pt-3
`;

const Title = tiwi.text`
  text-primary
  truncate
`;

//
// Component.
//

export const PageHeading: FC<PageHeadingProps> = props => {
  const { look, title, testID } = props;

  return (
    <Layout role="none">
      <Title role="heading" testID={testID} style={titleText(look.titleSize, look.titleWeight)}>{title}</Title>
    </Layout>
  );
};
