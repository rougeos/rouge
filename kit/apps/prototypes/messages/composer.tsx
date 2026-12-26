// The field the message is written in, at the thread's bottom, and its Send button. Send is one
// command (commands.ts), handled here: the button and the menu item run it, and the field's Return
// sends what the field holds. All three are possible at the same moments.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { IconButton, TextArea } from "@rouge-kit/components";
import { arrowUp } from "@rouge-kit/icons";
import { SendMessage } from "./commands.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface ComposerProps {
  readonly draft: string;
  /** No conversation is open. */
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onChange: (draft: string) => void;
  /** Sends this text; an empty one sends nothing. */
  readonly onSend: (text: string) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-row
  items-end
  gap-2
  shrink-0
  px-3
  py-2.5
  border-t
  border-line-0
`;

const Field = tiwi.view`
  grow
  min-w-0
`;

//
// Component.
//

export const Composer: FC<ComposerProps> = props => {
  const { draft, isDisabled, testID, onChange, onSend } = props;
  const isSendable = !isDisabled && !!draft.trim();
  useCommandHandler(SendMessage, () => onSend(draft), { isEnabled: isSendable });
  // The button is drawn from the same value as the command's state, in the same commit.
  const send = useCommand(SendMessage);

  return (
    <Layout role="none">
      <Field role="none">
        <TextArea isGrowing shouldReturnSubmit label={strings.message} placeholder={strings.message} value={draft} onChange={onChange} onSubmit={onSend}
          isDisabled={isDisabled} shouldAutoFocus testID={`${testID}-field`} />
      </Field>
      <IconButton icon={arrowUp} label={send.title} variant="primary" isRound isDisabled={!isSendable}
        onPress={() => send.invoke()} testID={`${testID}-send`} />
    </Layout>
  );
};
