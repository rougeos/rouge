// What an app with no header of its own shows in the title-bar entry (T828): a page of plain text
// on the window's content color, as a text editor's window has under the desktop's bar.
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import type { FC } from "react";

//
// Props.
//

interface PlainPageProps {
  readonly heading: Text;
  readonly body: Text;
}

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-5
  gap-3
  bg-window-content
`;

const Heading = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

const Body = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const PlainPage: FC<PlainPageProps> = props => {
  const { heading, body } = props;

  return (
    <Page>
      <Heading>{heading}</Heading>
      <Body>{body}</Body>
    </Page>
  );
};
