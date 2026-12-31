// The question before a session ends, and what stands in the way of an end or of a sleep (T2200,
// T933). One dialog that changes, never a second on top of it. A title asks only where a button
// answers it; where nothing can be done now, it says so. One that wants an administrator's password is the
// locked screen's program's to draw (T2380, desktop/apps/lock).
import type { FC } from "react";
import { Checkbox, Column, Dialog } from "@rouge-kit/components";
import { plural, select, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { UnfinishedApp } from "./unfinishedApp.tsx";
import { useSessionEnd } from "./useSessionEnd.ts";
import { useSystemMenu } from "./useSystemMenu.ts";

//
// Style.
//

const Apps = tiwi(Column)`
  gap-2
`;

//
// Component.
//

export const SessionQuestionDialog: FC = () => {
  const { question, reopening, confirm, cancel, endAnyway } = useSessionEnd();
  const { personName } = useSystemMenu();
  if (!question) {
    return undefined;
  }
  if (question.kind === "sleepRefused") {
    const appName = question.apps[0];
    // The system's own lines and other people's come without their text.
    const description = appName
      ? t`${appName} has work that has to finish first.`
      : t`Something on this computer has to finish first.`;
    return (
      <Dialog
        title={t`Cannot Sleep Yet`}
        description={description}
        confirmLabel={t`Try Again`}
        testID="session-question"
        onConfirm={confirm}
        onCancel={cancel}
      />
    );
  }

  const { end } = question;
  const asked = end === "signOut"
    ? t`Sign Out ${personName}?`
    : t`${select(end, { restart: "Restart the Computer?", other: "Shut Down the Computer?" })}`;

  if (question.kind === "unfinished") {
    const { apps } = question;
    const count = apps.length;
    const appName = apps[0]?.name ?? "";
    let unfinished;
    if (count === 0) {
      unfinished = t.string`Someone else’s work is not finished.`;
    } else if (count === 1) {
      unfinished = t.string`${appName} is not finished yet.`;
    } else {
      unfinished = t.string`${plural(count, { one: "# app is", other: "# apps are" })} not finished yet.`;
    }
    // Whole sentences, one after the other; each has a name for the translator (D217).
    const wait = t.string`${select(end, {
      restart: "The computer can wait and restart by itself.",
      shutDown: "The computer can wait and shut down by itself.",
      other: "The computer can wait and sign you out by itself.",
    })}`;
    return (
      <Dialog
        title={asked}
        description={t`${unfinished} ${wait}`}
        confirmLabel={t`Wait`}
        alternate={{ label: t`${select(end, { restart: "Restart Anyway", shutDown: "Shut Down Anyway", other: "Sign Out Anyway" })}`, onPress: endAnyway }}
        testID="session-question"
        onConfirm={confirm}
        onCancel={cancel}
      >
        <Apps role="none">
          {apps.map((work) => (
            <UnfinishedApp key={work.id} work={work} />
          ))}
        </Apps>
        {reopening ? (
          <Checkbox isChecked={reopening.isTicked} testID="session-question-reopen" onChange={reopening.onChange}>
            {t`Open Them Again When You Sign In`}
          </Checkbox>
        ) : undefined}
      </Dialog>
    );
  }

  if (question.kind === "signedIn") {
    const names = question.people.join(", ");
    const count = question.people.length + question.more;
    return (
      <Dialog
        title={t`${select(end, { restart: "Cannot Restart Yet", shutDown: "Cannot Shut Down Yet", other: "You Cannot Be Signed Out Yet" })}`}
        description={t`${names} ${plural(count, { one: "is signed in.", other: "are signed in." })}`}
        testID="session-question"
        onConfirm={confirm}
      />
    );
  }

  let title;
  let description;
  if (question.kind === "held") {
    title = t`${select(end, { restart: "Cannot Restart Yet", shutDown: "Cannot Shut Down Yet", other: "You Cannot Be Signed Out Yet" })}`;
    // The holder's own words, on their own: nothing of ours is joined to them.
    const why = question.lines[0]?.why ?? "";
    description = why ? why.replace(/[^.!?…]$/u, "$&.") : t`The system has to finish something first.`;
  } else {
    title = t`${select(end, { restart: "Could Not Restart", shutDown: "Could Not Shut Down", other: "You Could Not Be Signed Out" })}`;
    // Which end is said to be not done: none where nothing was asked to close.
    const closedFor = question.kind === "gaveUp" || question.hasClosed ? end : "none";
    const notDone = t`${select(closedFor, {
      restart: "The restart was not done.",
      shutDown: "The shutdown was not done.",
      signOut: "You have not been signed out.",
      other: "Nothing has been closed.",
    })}`;
    if (question.kind === "gaveUp") {
      const { appName } = question;
      description = t`${appName} was not finished. ${notDone}`;
    } else {
      description = notDone;
    }
  }
  return (
    <Dialog
      title={title}
      description={description}
      confirmLabel={t`Try Again`}
      testID="session-question"
      onConfirm={confirm}
      onCancel={cancel}
    />
  );
};
