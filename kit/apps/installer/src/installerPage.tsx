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
  text-title-1
  font-semibold
  text-primary
`;

const Body = tiwi(Column)`
  flex-1
  gap-3
  overflow-y-auto
`;

const Buttons = tiwi(Row)`
  justify-end
  gap-2
`;

//
// Component.
//

export const InstallerPage: FC<InstallerPageProps> = props => {
  const { testID, title, buttons, children } = props;
  return (
    <Page role="group" testID={testID}>
      <Title role="heading">{title}</Title>
      <Body>{children}</Body>
      <Buttons>{buttons}</Buttons>
    </Page>
  );
};
