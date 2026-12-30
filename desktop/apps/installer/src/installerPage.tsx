// What every page of the installer stands in: its title, what it says, and its buttons at the end.
import type { FC, ReactNode } from "react";
import { Column, Row, Text } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Text as Words } from "@rouge-kit/intl";

//
// Props.
//

interface InstallerPageProps {
  readonly testID: string;
  readonly title: Words;
  /** What the page says that nothing gives the keys to: a screen reader is told it with the title, once. */
  readonly said?: readonly Words[];
  readonly buttons?: ReactNode;
  readonly children?: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  flex-1
  gap-4
  p-8
`;

const Title = tiwi.text`
  whitespace-normal
  text-xl
  font-semibold
  text-primary
`;

// What a page says scrolls where the screen is too low; its title and buttons stay.
const Body = tiwi.scroll`
  flex
  flex-col
  flex-1
  gap-3
`;

const Buttons = tiwi(Row)`
  justify-end
  gap-2
`;

// Read by assistive technology alone: a status is announced as it is added or renamed, so a new page
// says its title and what it says.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const InstallerPage: FC<InstallerPageProps> = props => {
  const { testID, title, said = [], buttons, children } = props;
  return (
    <Page role="group" testID={testID}>
      <Title role="heading">{title}</Title>
      <Said role="status" aria-label={[title, ...said].map(String).join("\n")} />
      <Body>{children}</Body>
      <Buttons>{buttons}</Buttons>
    </Page>
  );
};
