import { useLayoutEffect, useRef, type FC, type ReactNode } from "react";
import { Button, Column, Icon, Row } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Tr, type Text } from "@rouge-kit/intl";
import { Avatar, personColor } from "@rouge-kit/lock-look";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SetupPanelProps {
  readonly page: string;
  readonly icon: IconData | { readonly signInName: string; readonly name: string };
  readonly title: Text;
  readonly description?: Text;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly isBusy?: boolean;
  /** The panel's own controls are not drawn yet. */
  readonly isAwaitingContent?: boolean;
  readonly hidesActions?: boolean;
  /** Return is not Continue's for now: the panel has a choice that has to be made first. */
  readonly hasNoDefault?: boolean;
  readonly notice?: { readonly title: Text; readonly description: Text };
  readonly action?: Text;
  readonly children?: ReactNode;
  readonly onBack?: () => void;
  readonly onContinue?: () => void;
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

  ${{
    welcome: `
      size-24
      rounded-3xl
      mb-5
    `,
  }}
`;

const Title = tiwi.text`
  text-[28px]
  leading-[34px]
  font-semibold
  text-primary
  text-center
  whitespace-normal

  ${{
    welcome: `
      text-[38px]
      leading-[46px]
    `,
  }}
`;

const Detail = tiwi.text`
  text-base
  text-secondary-solid
  text-center
  whitespace-normal

  ${{ large: "text-lg", strong: "text-primary-solid" }}
`;

const Notice = tiwi(Column)`
  flex-1
  me-controls
`;

const Line = tiwi.text`
  text-sm
  text-primary
  whitespace-normal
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
  const { page, icon, title, description, isLarge, isStrong, isBusy, isAwaitingContent, hidesActions, hasNoDefault, notice, action, children, onBack, onContinue } = props;
  const isWelcome = page === "welcome";
  const content = useRef<HostNode>(null);
  const actions = useRef<HostNode>(null);
  // A new panel takes the keyboard, once: its first control, or with none in it, its first button. Without
  // this the control that was pressed goes away and the keyboard moves on to the bar, where no field's
  // shouldAutoFocus takes it back (T2999). Personal setup has no panel before it.
  useLayoutEffect(() => {
    if (page !== "personal") {
      void native.focusFirst(content).then(isFound => isFound || native.focusFirst(actions));
    }
  }, [page]);
  // Controls that come later take it then, unless the person has since moved it off the buttons.
  const hasMoved = useRef(false);
  const wasAwaiting = useRef(isAwaitingContent);
  useLayoutEffect(() => {
    if (wasAwaiting.current && !isAwaitingContent && !hasMoved.current) {
      void native.focusFirst(content);
    }
    wasAwaiting.current = isAwaitingContent;
  }, [isAwaitingContent]);

  return (
    <Panel role="main" testID={`setup-page-${page}`}>
      <Scroll key={page} scrollBar>
        <Body ref={content}>
          <Heading>
            {"signInName" in icon ? (
              <Avatar name={icon.name} color={personColor(icon.signInName)} size={{ d: 56, text: 21, line: 25 }} />
            ) : (
              <Banner role="none" $welcome={isWelcome}>
                <Icon icon={icon} size={isWelcome ? 56 : 32} />
              </Banner>
            )}
            <Title role="heading" $welcome={isWelcome}>{title}</Title>
            {description && <Detail $large={isLarge} $strong={isStrong}>{description}</Detail>}
          </Heading>
          {children}
        </Body>
      </Scroll>
      {!hidesActions && <Actions ref={actions} onFocusWithin={isWithin => { hasMoved.current ||= !isWithin; }}>
        {onBack ? (
          <Button size="large" isCancel isDisabled={isBusy} testID="setup-back" onPress={onBack}>
            <Tr>Back</Tr>
          </Button>
        ) : notice ? (
          <Notice role="alert" aria-label={notice.title} aria-description={notice.description} testID="setup-notice">
            <Line>{notice.title}</Line>
            <Line>{notice.description}</Line>
          </Notice>
        ) : <Column role="none" />}
        <Button size="large" isDefault={!hasNoDefault} isDisabled={isBusy || !onContinue}
          testID={isWelcome ? "setup-start" : "setup-next"} onPress={onContinue}>
          {action ?? <Tr>Continue</Tr>}
        </Button>
      </Actions>}
    </Panel>
  );
};
