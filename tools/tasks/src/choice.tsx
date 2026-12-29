// A question waiting on the owner, in the details pane (T036, D78). A choice: the question, the
// options (the one the agent leans to marked "Recommended"), a written answer or a note with the
// option, and Send Answer, which Command-Return also sends from anywhere in the window (T336;
// commands.ts). An open question (no options): the question, a reply, and Send Reply. The answer is
// written by tools/task answer (one writer, one set of rules); nothing is drawn ahead of the file:
// the controls stay disabled from the press until the watch brings the file's change in, and the
// answer shown is always the one in the file. Once answered, the choice shows what was chosen and
// Change Answer opens the form again. The sending is its controller's, useTaskAnswer
// (kit/docs/app-structure.md); what is picked and written, and which form shows, are the
// component's.
import { tiwi } from "@rouge-kit/style";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, Column, Icon, RadioGroup, Row, TextArea, Tooltip } from "@rouge-kit/components";
import { check, triangleExclamationPoint } from "@rouge-kit/icons";
import { useState, type FC } from "react";
import { lastAnswer, type Answerer, type Choice as ChoiceData } from "./choice.ts";
import { SendAnswer } from "./commands.ts";
import { logTime } from "./format.ts";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { useTaskAnswer } from "./useTaskAnswer.ts";

//
// Props.
//

interface ChoiceProps {
  readonly choice: ChoiceData;
  readonly tid: string;
  /** The file's text: a change to it ends a send in progress (useTaskAnswer). */
  readonly raw: string;
  readonly isDone: boolean;
  readonly now: Date;
  readonly offset: number;
  readonly testID: string;
  readonly onAnswer?: Answerer;
}

//
// Style.
//

const Box = tiwi(Column)`
  w-full
  gap-3
  px-4
  py-3
  rounded-md
  corner-continuous
  bg-fill-1
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

// The question's lines as the task file has them, one under the other.
const QuestionLines = tiwi(Column)`
  w-full
  gap-1
`;

const Question = tiwi.text`
  select-text
  w-full
  whitespace-normal
  text-sm
  font-semibold
  text-primary
`;

// An empty line of the question: the space between two paragraphs.
const QuestionBreak = tiwi.view`
  h-1
`;

const Actions = tiwi(Row)`
  items-center
  w-full
  gap-2
`;

const Options = tiwi(Column)`
  w-full
  gap-1
`;

const OptionRow = tiwi(Row)`
  items-start
  w-full
  gap-2
`;

const OptionMark = tiwi.view`
  shrink-0
  w-3.5
  pt-0.5
  text-accent
`;

const OptionText = tiwi.text`
  select-text
  grow
  w-0
  whitespace-normal
  text-xs

  ${{
    tone: {
      on: `
        text-primary
        font-semibold
      `,
      off: "text-secondary",
    },
  }}
`;

const Written = tiwi.text`
  select-text
  w-full
  whitespace-normal
  text-xs
  text-primary
`;

const When = tiwi.text`
  select-text
  grow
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
  select-text
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

//
// Component.
//

export const Choice: FC<ChoiceProps> = props => {
  const { choice, tid, raw, isDone, now, offset, testID, onAnswer } = props;
  const answer = lastAnswer(choice);
  const [pick, setPick] = useState<string | undefined>(undefined);
  const [text, setText] = useState("");
  // How many answers the file had when Change Answer was pressed: the form stays open until the
  // file has one more.
  const [changingFrom, setChangingFrom] = useState<number | null>(null);
  const { canSend, isSending, error, send: sendAnswer, clearError } = useTaskAnswer(tid, raw, onAnswer);
  const showsForm = !isDone && (answer == null || changingFrom === choice.answers.length);
  const label = (n: number, text: string): Text => (choice.lean === n ? t`${text} (Recommended)` : text);
  const isOpen = choice.options.length === 0;
  const questionLines = choice.question.split("\n");
  const questionLabel = questionLines.filter(Boolean).join(" ");
  const words = isOpen
    ? { heading: showsForm ? t`Your Question` : t`Question`, text: t`Reply`, hint: t`Write a reply`, send: t`Send Reply`, change: t`Change Reply` }
    : { heading: showsForm ? t`Your Choice` : t`Choice`, text: t`Written Answer`, hint: t`Or write an answer, or a note with your choice`, send: t`Send Answer`, change: t`Change Answer` };
  const answeredAt = answer != null ? logTime(answer.at, now, offset) : "";

  // Send, its key and the field's Command-Return are one action, possible at the same moments.
  const isSendable = showsForm && canSend && !isSending && (pick != null || !!text.trim());
  const send = () => {
    if (!isSendable) return;
    sendAnswer({ option: pick != null ? Number(pick) : undefined, text: text.trim() || undefined });
  };
  // Command-Return from anywhere in the window while the form is shown (commands.ts); in the
  // field it is the field's own submit, which keeps the key, so one press sends once.
  useCommandHandler(SendAnswer, send, { isEnabled: isSendable });
  const { shortcut } = useCommand(SendAnswer);

  return (
    <Box role="group" aria-label={words.heading} testID={testID}>
      <Heading role="heading">{words.heading}</Heading>
      <QuestionLines role="none">
        {questionLines.map((line, i) => line
          ? <Question key={i} testID={i === 0 ? `${testID}-question` : `${testID}-question-${i}`}>{line}</Question>
          : <QuestionBreak key={i} role="none" />)}
      </QuestionLines>
      {showsForm ? (
        <>
          {!isOpen ? (
            <RadioGroup
              label={questionLabel}
              options={choice.options.map((o) => ({ value: String(o.n), label: label(o.n, o.text) }))}
              value={pick}
              onChange={setPick}
              isDisabled={isSending}
              hasSelectableLabels
              testID={`${testID}-options`}
            />
          ) : null}
          <TextArea label={words.text} placeholder={words.hint} value={text} onChange={setText}
            minLines={2} maxLines={8} isDisabled={isSending} testID={`${testID}-text`} onSubmit={send} />
          {error !== undefined ? (
            <Problem role="status" testID={`${testID}-error`}>
              <Icon icon={triangleExclamationPoint} size={14} />
              <ProblemText>{error}</ProblemText>
            </Problem>
          ) : null}
          <Actions role="none">
            <Tooltip label={words.send} shortcut={shortcut} testID={`${testID}-send-tip`}>
              <Button variant="primary" isDisabled={!isSendable} shortcut={shortcut} onPress={send} testID={`${testID}-send`}>
                {words.send}
              </Button>
            </Tooltip>
            {answer != null ? (
              <Button isDisabled={isSending} onPress={() => setChangingFrom(null)} testID={`${testID}-cancel`}><Tr>Cancel</Tr></Button>
            ) : null}
          </Actions>
        </>
      ) : (
        <>
          {!isOpen ? <Options role="list" testID={`${testID}-options`}>
            {choice.options.map((o) => {
              const isOn = answer?.option === o.n;
              const optionLabel = label(o.n, o.text);
              return (
                <OptionRow key={o.n} role="listitem" aria-label={isOn ? t`Chosen: ${optionLabel}` : optionLabel} testID={`${testID}-option-${o.n}`}>
                  <OptionMark role="none">{isOn ? <Icon icon={check} size={14} stroke={2.5} /> : null}</OptionMark>
                  <OptionText $tone={isOn ? "on" : "off"}>{optionLabel}</OptionText>
                </OptionRow>
              );
            })}
          </Options> : null}
          {answer != null && answer.option == null ? (
            <Written testID={`${testID}-written`}>{isOpen ? <Tr>You replied: {answer.text}</Tr> : <Tr>You wrote: {answer.text}</Tr>}</Written>
          ) : null}
          {answer?.note != null ? <Written testID={`${testID}-note`}><Tr>Note: {answer.note}</Tr></Written> : null}
          {answer != null && answer.option != null && answer.note == null && answer.text !== choice.options[answer.option - 1]?.text ? (
            <Written testID={`${testID}-written`}><Tr>Your answer: {answer.text}</Tr></Written>
          ) : null}
          <Actions role="none">
            <When testID={`${testID}-when`}>{answer != null ? <Tr>Answered {answeredAt}</Tr> : <Tr>Not answered</Tr>}</When>
            {!isDone ? (
              <Button onPress={() => { clearError(); setPick(undefined); setText(""); setChangingFrom(choice.answers.length); }} testID={`${testID}-change`}>{words.change}</Button>
            ) : null}
          </Actions>
        </>
      )}
    </Box>
  );
};
