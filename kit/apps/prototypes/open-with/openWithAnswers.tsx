// What became of Open with "Always" (T625): two requests, sent together, each with an answer of its own.
// The file is opened first and waits for nothing; the choice is saved beside it. When both went well
// there is nothing to say and the chooser is gone. Otherwise it says both, one under the other. Neither
// request is sent again by itself.
//
// It says no more than is known. An app that was sent the file may still decline it, so the file is not
// said to be open. And after a save that failed, what the default is now is for Settings to show.
import type { FC } from "react";
import { Column, Dialog, Icon, Row } from "@rouge-kit/components";
import { circleAlert, circleCheck, circleQuestionMark } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** `notSaved` and `notKnown`: the app was sent the file. `othersChanged`: another program wrote the list at the
 *  same moment. `notOpened`: the choice is saved, and the app did not start. */
export type Answers = "notSaved" | "notKnown" | "othersChanged" | "notOpened";

interface Words {
  readonly mark: "good" | "bad" | "unknown";
  readonly title: Text;
  readonly detail: Text;
}

//
// Constants.
//

const ICONS = { good: circleCheck, bad: circleAlert, unknown: circleQuestionMark };

//
// Props.
//

interface OpenWithAnswersProps {
  readonly answers: Answers;
  readonly fileName: string;
  readonly fileType: string;
  readonly appName: string;
  /** Opened once: nothing was to be saved. */
  readonly isOnce?: boolean;
  readonly testID: string;
  /** Opens Settings at the kind, or shows the apps again. */
  readonly onRepair: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Lines = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  items-start
  gap-2.5
`;

const Mark = tiwi.view`
  shrink-0
  pt-px

  ${{
    ink: {
      good: "text-secondary",
      bad: "text-primary",
      unknown: "text-primary",
    },
  }}
`;

const Words = tiwi(Column)`
  grow
  w-0
  min-w-0
  gap-0.5
`;

const Title = tiwi.text`
  text-sm
  font-medium
  whitespace-normal
`;

const Detail = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const OpenWithAnswers: FC<OpenWithAnswersProps> = props => {
  const { answers, fileName, fileType, appName, isOnce, testID, onRepair, onClose } = props;
  const opened: Words = answers === "notOpened"
    ? { mark: "bad", title: t`Couldn’t start ${appName}`, detail: t`“${fileName}” didn’t open.` }
    : { mark: "good", title: t`Sent to ${appName}`, detail: t`“${fileName}”` };
  const saved: Words = {
    notSaved: {
      mark: "bad" as const,
      title: t`Couldn’t save your choice`,
      detail: t`Settings shows the default app for this file type.`,
    },
    notKnown: {
      mark: "unknown" as const,
      title: t`Your choice may not be saved`,
      detail: t`There was no answer in time. Settings shows the default app for this file type.`,
    },
    othersChanged: {
      mark: "bad" as const,
      title: t`Your choice is saved, but others changed`,
      detail: t`Another program changed default apps at the same moment. Check them in Settings.`,
    },
    notOpened: {
      mark: "good" as const,
      title: t`Your choice is saved`,
      detail: t`File type: ${fileType}`,
    },
  }[answers];

  return (
    <Dialog
      title={t`Open With`}
      cancelLabel={t`Close`}
      confirmLabel={answers === "notOpened" ? t`Choose Another App` : t`Open Settings`}
      testID={testID}
      onConfirm={onRepair}
      onCancel={onClose}
    >
      <Lines role="none">
        {(isOnce ? [opened] : [opened, saved]).map((words, at) => (
          <Line key={at} role="status">
            <Mark role="none" $ink={words.mark}><Icon icon={ICONS[words.mark]} size={18} /></Mark>
            <Words role="none">
              <Title>{words.title}</Title>
              <Detail>{words.detail}</Detail>
            </Words>
          </Line>
        ))}
      </Lines>
    </Dialog>
  );
};
