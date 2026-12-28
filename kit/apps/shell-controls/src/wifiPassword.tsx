// The question for a network's password (T1897): a popover at the bar's item or the column's tile,
// typed in one go. It goes at a press elsewhere, with what was typed. While it waits for the answer
// its button says so, and Escape gives the join up.
import { useContext, useEffect, useState, type FC } from "react";
import { Button, PasswordInput, Popover, Switch, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { addWindowSignalListener, SurfaceContext } from "@rouge-kit/react";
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
  const { question, anchor, testID } = props;
  const { name, password, isJoining, refusal, join, cancel } = question;
  // Never kept: each opening starts as dots, and they come back as soon as nobody may be looking: at the
  // join, without the keyboard, and at the lock, which sleep and another person's session go through.
  const [isShown, setIsShown] = useState(false);
  const surface = useContext(SurfaceContext);
  useEffect(() => surface ? addWindowSignalListener(({ kind }) => kind === "blur" && setIsShown(false), surface) : undefined, [surface]);
  useEffect(() => watchLocked(isLocked => isLocked && setIsShown(false)).stop, []);
  const onJoin = () => {
    setIsShown(false);
    join();
  };
  const reason = refusal === "wrong" ? t`The password is wrong.` : t`Enter the password.`;

  return (
    <Popover label={t`Wi-Fi Password`} anchor={anchor} align="end" testID={testID} onClose={isJoining ? () => undefined : cancel}>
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
          <Switch label={t`Show Password`} isChecked={isShown} onChange={setIsShown} />
        </Show>
        <Buttons>
          <Button onPress={cancel}><Tr>Cancel</Tr></Button>
          <Button variant="primary" isDisabled={isJoining} onPress={onJoin}>{isJoining ? t.string`Joining…` : t.string`Join`}</Button>
        </Buttons>
      </Form>
    </Popover>
  );
};
