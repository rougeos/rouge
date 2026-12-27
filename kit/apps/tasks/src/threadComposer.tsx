// The owner's field in a design round's thread: a text area and Send, Command-Return sending too
// (the text area's own key). Send is one command (commands.ts), handled here, so it needs a
// CommandWindow around it. Kept small on purpose: typing changes only this component, never the
// thread or the entry beside it. It never takes the keyboard by itself. The sending is its
// controller's, useThreadReply (kit/docs/app-structure.md); the text is the component's.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, Column, Icon, Row, TextArea } from "@rouge-kit/components";
import { triangleExclamationPoint } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { SendThreadMessage } from "./commands.ts";
import type { Replier } from "./thread.ts";
import { useThreadReply } from "./useThreadReply.ts";

//
// Props.
//

interface ThreadComposerProps {
  readonly tid: string;
  /** The task file's text: a change to it ends a send in progress (useThreadReply). */
  readonly raw: string;
  readonly testID: string;
  readonly onReply: Replier | undefined;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-2
`;

const Foot = tiwi(Row)`
  items-start
  w-full
  gap-3
`;

const Note = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs
  text-secondary
`;

const Problem = tiwi(Row)`
  items-start
  w-full
  gap-2
  text-danger
`;

const ProblemText = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

//
// Component.
//

export const ThreadComposer: FC<ThreadComposerProps> = props => {
  const { tid, raw, testID, onReply } = props;
  const [text, setText] = useState("");
  const { canSend, isSending, error, send } = useThreadReply(tid, raw, onReply);
  const submit = () => {
    send(text).then((isSent) => {
      if (isSent) {
        setText("");
      }
    });
  };
  // The button, the menu item and the field's Command-Return are possible at the same moments
  // (useThreadReply sends nothing otherwise).
  const isSendable = canSend && !isSending && !!text.trim();
  useCommandHandler(SendThreadMessage, submit, { isEnabled: isSendable });
  const message = useCommand(SendThreadMessage);

  return (
    <Layout role="group" aria-label={t`Message to the agent`} testID={testID}>
      <TextArea label={t`Message to the agent`} placeholder={t`Write to the agent about this change`} value={text} minLines={2} maxLines={6}
        isDisabled={isSending} testID={`${testID}-text`} onChange={setText} onSubmit={submit} />
      {error !== undefined ? (
        <Problem role="status" testID={`${testID}-error`}>
          <Icon icon={triangleExclamationPoint} size={14} />
          <ProblemText>{error}</ProblemText>
        </Problem>
      ) : null}
      <Foot role="none">
        <Note><Tr>Public, like the task: nothing private here. Command-Return sends.</Tr></Note>
        <Button variant="primary" isDisabled={!isSendable} testID={`${testID}-send`} onPress={() => message.invoke()}>
          <Tr>Send</Tr>
        </Button>
      </Foot>
    </Layout>
  );
};
