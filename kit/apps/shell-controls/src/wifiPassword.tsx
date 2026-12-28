// The question for a network's password (T1897): a popover at the bar's item or the column's tile,
// typed in one go. It goes at a press elsewhere, with what was typed. While it waits for the answer
// its button says so, and Escape gives the join up.
import type { FC } from "react";
import { Button, PasswordInput, Popover, Switch, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { Password } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface WifiPasswordProps {
  /** The network's, as it is shown. */
  readonly name: string;
  readonly password: Password;
  /** The key (test id) of the element it opens from. */
  readonly anchor: string;
  readonly isJoining: boolean;
  /** The last try's password was not the network's. */
  readonly isWrong: boolean;
  /** For the design round alone: with a switch that shows what is typed, or without. */
  readonly hasShowSwitch: boolean;
  readonly testID: string;
  readonly onJoin: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Form = tiwi.view`
  flex
  flex-col
  gap-2
  w-[260px]
`;

const Title = tiwi(Text)`
  font-semibold
`;

const Show = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
`;

const Buttons = tiwi.view`
  flex
  flex-row
  justify-end
  gap-2
  mt-1
`;

//
// Component.
//

export const WifiPassword: FC<WifiPasswordProps> = props => {
  const { name, password, anchor, isJoining, isWrong, hasShowSwitch, testID, onJoin, onCancel } = props;
  const isReady = !password.isEmpty && !isJoining;

  return (
    <Popover label={t`Wi-Fi Password`} anchor={anchor} align="end" testID={testID} onClose={onCancel}>
      <Form>
        <Title $size="sm"><Tr>Password for “{name}”</Tr></Title>
        <PasswordInput
          label={t`Password`}
          password={password}
          placeholder={t`Password`}
          isInvalid={isWrong}
          isDisabled={isJoining}
          shouldAutoFocus
          testID={`${testID}-field`}
          onSubmit={isReady ? onJoin : undefined}
          onCancel={onCancel}
        />
        {isWrong ? <Text $tone="danger"><Tr>The password is wrong.</Tr></Text> : undefined}
        {hasShowSwitch ? (
          <Show>
            <Text><Tr>Show Password</Tr></Text>
            <Switch label={t`Show Password`} />
          </Show>
        ) : undefined}
        <Buttons>
          <Button onPress={onCancel}><Tr>Cancel</Tr></Button>
          <Button variant="primary" isDisabled={!isReady} onPress={onJoin}>{isJoining ? t.string`Joining…` : t.string`Join`}</Button>
        </Buttons>
      </Form>
    </Popover>
  );
};
