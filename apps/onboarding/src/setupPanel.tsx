import type { FC, ReactNode } from "react";
import { Button, Column, Icon, Row } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SetupPanelProps {
  readonly page: string;
  readonly icon: IconData;
  readonly title: Text;
  readonly description: Text;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly children: ReactNode;
  readonly onBack: () => void;
  readonly onContinue: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-[504px]
  h-[528px]
  rounded-3xl
  corner-continuous
  shadow-2xl
  bg-surface-1
  overflow-hidden
`;

const Scroll = tiwi.scroll`
  flex-1
  min-h-0
`;

const Body = tiwi(Column)`
  px-8
  min-h-full
  justify-center
  pt-6
  pb-2
  gap-5
`;

const Heading = tiwi(Column)`
  items-center
  gap-2
`;

const Banner = tiwi(Column)`
  size-14
  items-center
  justify-center
  rounded-2xl
  corner-continuous
  bg-accent
  text-accent-ink
  mb-2
`;

const Title = tiwi.text`
  text-[28px]
  leading-[34px]
  font-semibold
  text-primary
  text-center
  whitespace-normal
`;

const Detail = tiwi.text`
  text-base
  text-secondary-solid
  text-center
  whitespace-normal

  ${{ large: "text-lg", strong: "text-primary-solid" }}
`;

const Actions = tiwi(Row)`
  justify-between
  items-center
  px-8
  pt-4
  pb-7
`;

//
// Component.
//

export const SetupPanel: FC<SetupPanelProps> = props => {
  const { page, icon, title, description, isLarge, isStrong, children, onBack, onContinue } = props;

  return (
    <Panel role="main" testID={`setup-page-${page}`}>
      <Scroll key={page} scrollBar>
        <Body>
          <Heading>
            <Banner role="none">
              <Icon icon={icon} size={32} />
            </Banner>
            <Title role="heading">{title}</Title>
            <Detail $large={isLarge} $strong={isStrong}>{description}</Detail>
          </Heading>
          {children}
        </Body>
      </Scroll>
      <Actions>
        <Button size="large" isCancel testID="setup-back" onPress={onBack}>
          <Tr>Back</Tr>
        </Button>
        <Button size="large" isDefault testID="setup-next" onPress={onContinue}>
          <Tr>Continue</Tr>
        </Button>
      </Actions>
    </Panel>
  );
};
