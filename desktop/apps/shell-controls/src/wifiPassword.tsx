// The question for a network's password (T1897): a popover at the bar's item or the column's tile,
// typed in one go. It goes at a press elsewhere, with what was typed. While it waits for the answer
// its button says so, and Escape gives the join up.
import { useEffect, useState, type FC } from "react";
import { Button, PasswordInput, Popover, Switch, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { watchLocked } from "@rouge-kit/shell-feed";
import { tiwi } from "@rouge-kit/style";
import type { WifiQuestion } from "./useWifi.ts";

//
// Props.
//

interface WifiPasswordProps {
  readonly question: WifiQuestion;
  /** The key (test id) of the element it opens from. */
  readonly anchor: string;
  /** The control that asked, where it is not the anchor. */
  readonly opener?: string;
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
  const { question, anchor, opener, testID } = props;
  const { opening, name, password, isJoining, refusal, join, cancel } = question;
  // The opening of the question in which the letters were asked for, never kept: each opening starts as
  // dots, also one that takes an open one's place. They are dots at the join too, and at the lock, which
  // sleep and another person's session go through: what was asked is dropped as the lock comes and as it
  // goes. A keyboard that leaves the popover closes it, and the switch with it: nothing here listens for
  // that, and the bar is never told of its own keyboard.
  const [shownFor, setShownFor] = useState<number>();
  const [isLocked, setIsLocked] = useState<boolean>();
  useEffect(() => {
    const lock = watchLocked((isNowLocked) => {
      setIsLocked(isNowLocked);
      setShownFor(undefined);
    });
    setIsLocked(lock.now);
    return lock.stop;
  }, []);
  const isShown = shownFor === opening && isLocked === false && !isJoining;
  const onShow = (isOn: boolean) => setShownFor(isOn ? opening : undefined);
  const onJoin = () => {
    setShownFor(undefined);
    join();
  };
  const reason = refusal === "wrong" ? t`The password is wrong.` : t`Enter the password.`;

  return (
    <Popover label={t`Wi-Fi Password`} anchor={anchor} opener={opener} align="end" testID={testID} onClose={isJoining ? () => undefined : cancel}>
      <Form>
        <Title $size="sm"><Tr>Password for “{name}”</Tr></Title>
        <PasswordInput
          label={t`Password`}
          password={password}
          placeholder={t`Password`}
          error={refusal !== undefined && password.isEmpty ? reason : undefined}
          isRevealed={isShown}
          shouldAutoFocus
          testID={`${testID}-field`}
          onSubmit={onJoin}
          onCancel={cancel}
        />
        <Show>
          <Text><Tr>Show Password</Tr></Text>
          <Switch label={t`Show Password`} isChecked={isShown} isDisabled={isJoining} onChange={onShow} />
        </Show>
        <Buttons>
          <Button onPress={cancel}><Tr>Cancel</Tr></Button>
          <Button variant="primary" isDisabled={isJoining} onPress={onJoin}>{isJoining ? t.string`Joining…` : t.string`Join`}</Button>
        </Buttons>
      </Form>
    </Popover>
  );
};
