// A question waiting on the owner, in the details pane (T036, D78). A choice: the question, the
// options (the one the agent leans to marked "Recommended"), a written answer or a note with the
// option, and Send Answer. An open question (no options): the question, a reply, and Send Reply. The answer is
// written by tools/task answer (one writer, one set of rules); nothing is drawn ahead of the file:
// the controls stay disabled from the press until the watch brings the file's change in, and the
// answer shown is always the one in the file. Once answered, the choice shows what was chosen and
// Change Answer opens the form again.
import { tiwi } from "@rouge-kit/style";
import { Button, Icon, RadioGroup, TextArea } from "@rouge-kit/components";
import { check, triangleExclamationPoint } from "@rouge-kit/icons";
import { useState, type FC } from "react";
import { lastAnswer, type Answerer, type Choice as ChoiceData } from "./choice.ts";
import { logTime } from "./format.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface ChoiceProps {
  readonly choice: ChoiceData;
  readonly tid: string;
  /** The file's text: a change to it ends a send in progress. */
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

const Box = tiwi.view`
  flex
  flex-col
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
const QuestionLines = tiwi.view`
  flex
  flex-col
  w-full
  gap-1
`;

const Question = tiwi.text`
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

const Row = tiwi.view`
  flex
  flex-row
  items-center
  w-full
  gap-2
`;

const Options = tiwi.view`
  flex
  flex-col
  w-full
  gap-1
`;

const OptionRow = tiwi.view`
  flex
  flex-row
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
  w-full
  whitespace-normal
  text-xs
  text-primary
`;

const When = tiwi.text`
  grow
  text-xs
  text-tertiary
`;

const Problem = tiwi.view`
  flex
  flex-row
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

export const Choice: FC<ChoiceProps> = props => {
  const { choice, tid, raw, isDone, now, offset, testID, onAnswer } = props;
  const answer = lastAnswer(choice);
  const [pick, setPick] = useState<string | undefined>(undefined);
  const [text, setText] = useState("");
  // The file's text when Send Answer was pressed: the send lasts while the file is unchanged.
  const [sentFrom, setSentFrom] = useState<string | null>(null);
  // How many answers the file had when Change Answer was pressed: the form stays open until the
  // file has one more.
  const [changingFrom, setChangingFrom] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const isSending = sentFrom != null && sentFrom === raw;
  const showsForm = !isDone && (answer == null || changingFrom === choice.answers.length);
  const label = (n: number, t: string) => (choice.lean === n ? `${t} ${strings.recommended}` : t);
  const isOpen = choice.options.length === 0;
  const questionLines = choice.question.split("\n");
  const questionLabel = questionLines.filter(Boolean).join(" ");
  const words = isOpen
    ? { heading: showsForm ? strings.yourQuestion : strings.question, text: strings.reply, hint: strings.replyHint, send: strings.sendReply, change: strings.changeReply }
    : { heading: showsForm ? strings.yourChoice : strings.choice, text: strings.writtenAnswer, hint: strings.writtenAnswerHint, send: strings.sendAnswer, change: strings.changeAnswer };

  const send = () => {
    if (!onAnswer || isSending) return;
    const option = pick != null ? Number(pick) : undefined;
    const written = text.trim() || undefined;
    if (option == null && written == null) return;
    setError(null);
    setSentFrom(raw);
    onAnswer(tid, { option, text: written }).then(
      // Nothing changes on success: the form closes when the file has the answer.
      () => {},
      (e: unknown) => {
        setSentFrom(null);
        setError(e instanceof Error ? e.message : String(e));
      },
    );
  };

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
              testID={`${testID}-options`}
            />
          ) : null}
          <TextArea label={words.text} placeholder={words.hint} value={text} onChange={setText}
            minLines={2} maxLines={8} isDisabled={isSending} testID={`${testID}-text`} />
          {error != null ? (
            <Problem role="status" testID={`${testID}-error`}>
              <Icon icon={triangleExclamationPoint} size={14} />
              <ProblemText>{error}</ProblemText>
            </Problem>
          ) : null}
          <Row role="none">
            <Button variant="primary" isDisabled={!onAnswer || isSending || (pick == null && !text.trim())} onPress={send} testID={`${testID}-send`}>
              {words.send}
            </Button>
            {answer != null ? (
              <Button isDisabled={isSending} onPress={() => setChangingFrom(null)} testID={`${testID}-cancel`}>{strings.cancel}</Button>
            ) : null}
          </Row>
        </>
      ) : (
        <>
          {!isOpen ? <Options role="list" testID={`${testID}-options`}>
            {choice.options.map((o) => {
              const isOn = answer?.option === o.n;
              return (
                <OptionRow key={o.n} role="listitem" aria-label={`${isOn ? `${strings.chosen}: ` : ""}${label(o.n, o.text)}`} testID={`${testID}-option-${o.n}`}>
                  <OptionMark role="none">{isOn ? <Icon icon={check} size={14} stroke={2.5} /> : null}</OptionMark>
                  <OptionText $tone={isOn ? "on" : "off"}>{label(o.n, o.text)}</OptionText>
                </OptionRow>
              );
            })}
          </Options> : null}
          {answer != null && answer.option == null ? (
            <Written testID={`${testID}-written`}>{isOpen ? strings.replied(answer.text) : strings.wrote(answer.text)}</Written>
          ) : null}
          {answer?.note != null ? <Written testID={`${testID}-note`}>{strings.note(answer.note)}</Written> : null}
          {answer != null && answer.option != null && answer.note == null && answer.text !== choice.options[answer.option - 1]?.text ? (
            <Written testID={`${testID}-written`}>{strings.answeredAs(answer.text)}</Written>
          ) : null}
          <Row role="none">
            <When testID={`${testID}-when`}>{answer != null ? strings.answeredAt(logTime(answer.at, now, offset)) : strings.notAnswered}</When>
            {!isDone ? (
              <Button onPress={() => { setError(null); setPick(undefined); setText(""); setChangingFrom(choice.answers.length); }} testID={`${testID}-change`}>{words.change}</Button>
            ) : null}
          </Row>
        </>
      )}
    </Box>
  );
};
