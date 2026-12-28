// The question for a network's password (T1897): a popover at the bar's item or the column's tile,
// typed in one go. It goes at a press elsewhere, with what was typed. While it waits for the answer
// its button says so, and Escape gives the join up.
import type { FC } from "react";
import { Button, PasswordInput, Popover, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { WifiQuestion } from "./useWifi.ts";

//
// Props.
//

interface WifiPasswordProps {
  readonly question: WifiQuestion;
  /** The key (test id) of the element it opens from. */
  readonly anchor: string;
  readonly testID: string;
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
  const { question, anchor, testID } = props;
  const { name, password, isJoining, isWrong, join, cancel } = question;
  const isReady = !password.isEmpty && !isJoining;

  return (
    <Popover label={t`Wi-Fi Password`} anchor={anchor} align="end" testID={testID} onClose={isJoining ? () => undefined : cancel}>
      <Form>
        <Title $size="sm"><Tr>Password for “{name}”</Tr></Title>
        <PasswordInput
          label={t`Password`}
          password={password}
          placeholder={t`Password`}
          isInvalid={isWrong}
          shouldAutoFocus
          testID={`${testID}-field`}
          onSubmit={isReady ? join : undefined}
          onCancel={cancel}
        />
        {isWrong ? <Text $tone="danger"><Tr>The password is wrong.</Tr></Text> : undefined}
        <Buttons>
          <Button onPress={cancel}><Tr>Cancel</Tr></Button>
          <Button variant="primary" isDisabled={!isReady} onPress={join}>{isJoining ? t.string`Joining…` : t.string`Join`}</Button>
        </Buttons>
      </Form>
    </Popover>
  );
};
