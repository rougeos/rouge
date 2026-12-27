// The question before a session ends, and what stands in the way of an end or of a sleep (T2200,
// T933). One dialog that changes, never a second on top of it.
import type { FC } from "react";
import { Column, Dialog } from "@rouge-kit/components";
import { plural, select, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { UnfinishedApp } from "./unfinishedApp.tsx";
import { useSessionEnd } from "./useSessionEnd.ts";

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
  const { question, confirm, cancel, endAnyway } = useSessionEnd();
  if (!question) {
    return undefined;
  }
  if (question.kind === "sleepRefused") {
    const appName = question.apps[0];
    const description = appName
      ? t`${appName} has work that has to finish first.`
      : t`Someone else’s work has to finish first.`;
    return (
      <Dialog
        title={t`The Computer Cannot Sleep Yet`}
        description={description}
        confirmLabel={t`Try Again`}
        testID="session-question"
        onConfirm={confirm}
        onCancel={cancel}
      />
    );
  }

  const { end } = question;
  const title = select(end, { restart: "Restart the Computer?", shutDown: "Shut Down the Computer?", other: "Sign Out of Your Account?" });

  if (question.kind === "unfinished") {
    const { apps, hasOthers } = question;
    const count = apps.length;
    const anyway = select(end, { restart: "Restart Anyway", shutDown: "Shut Down Anyway", other: "Sign Out Anyway" });
    const appName = apps[0]?.name ?? "";
    const own = count === 1
      ? t`${appName} has work that is not finished.`
      : plural(count, { one: "# app has work that is not finished.", other: "# apps have work that is not finished." });
    return (
      <Dialog
        title={title}
        description={hasOthers && count === 0 ? t`Someone else’s work is not finished.` : own}
        confirmLabel={t`Finish First`}
        alternate={{ label: anyway, onPress: endAnyway }}
        testID="session-question"
        onConfirm={confirm}
        onCancel={cancel}
      >
        <Apps role="none">
          {apps.map((work) => (
            <UnfinishedApp key={work.id} work={work} />
          ))}
        </Apps>
      </Dialog>
    );
  }

  let description;
  if (question.kind === "signedIn") {
    const names = question.people.join(", ");
    const count = question.people.length + question.more;
    description = plural(count, {
      one: `${names} is signed in too. An administrator is needed, or they can sign out first.`,
      other: `${names} are signed in too. An administrator is needed, or they can sign out first.`,
    });
  } else if (question.kind === "held") {
    const [line] = question.lines;
    const why = line?.why ?? "";
    description = t`The system has to finish something first. ${why}`;
  } else {
    description = t`The computer did not say whether it can. Nothing has been closed.`;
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
