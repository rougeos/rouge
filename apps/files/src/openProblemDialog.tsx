// What Files says when a document was not handed to an app. It says nothing when it was.
import type { FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { OpenFailure, OpenProblem } from "./useFileOpening.ts";

//
// Constants.
//

// The kinds that only run. No app of ours starts a downloaded program (D413).
const PROGRAMS: ReadonlySet<string> = new Set([
  "application/x-executable", "application/x-sharedlib", "application/x-desktop",
  "application/vnd.appimage", "application/x-iso9660-appimage", "application/x-msdownload",
  "application/vnd.microsoft.portable-executable", "application/x-dosexec",
  "application/x-lx-executable", "application/x-ms-ne-executable",
]);

function sentence(name: string, failure: OpenFailure) {
  switch (failure.kind) {
    // Open With asks for these. One that comes back from it is told as any other.
    case "needsChoice": return t`Files couldn’t open “${name}”.`;
    case "noApp":
      return PROGRAMS.has(failure.fileKind)
        ? t`“${name}” is a program, and Rouge doesn’t start programs from files.`
        : t`No installed app can open “${name}”.`;
    case "noAnswer": {
      const app = failure.app.name;
      return t`${app} didn’t answer, so “${name}” may still open.`;
    }
    case "startFailed": {
      const app = failure.app.name;
      return t`${app} couldn’t be started to open “${name}”.`;
    }
    case "kindNotOpened": {
      const app = failure.app.name;
      return t`${app} can’t open “${name}”.`;
    }
    case "nameNotCarried": {
      const app = failure.app.name;
      return t`${app} can’t open a file with a name like “${name}”.`;
    }
    case "refused": {
      if (failure.reason === "temporaryFolder") return t`Copy “${name}” out of the temporary folder before opening it.`;
      if (failure.reason === "tooMany") return t`Open fewer files at a time.`;
      if (!("app" in failure)) return t`Files couldn’t open “${name}”.`;
      const app = failure.app.name;
      return failure.reason === "notInHome"
        ? t`${app} can only open files in your Files folder.`
        : t`${app} didn’t accept “${name}”.`;
    }
    case "fileMissing": return t`“${name}” is no longer there.`;
    case "fileUnreadable":
      return failure.code === "EACCES" || failure.code === "EPERM" ? t`You don’t have permission to open “${name}”.`
        : failure.code === "ETIMEDOUT" ? t`The disk with “${name}” didn’t answer.`
        : t`Files couldn’t read “${name}”.`;
    case "closedBeforeDelivery": return t`The disk was closed before “${name}” could be opened.`;
    case "appMissing":
    case "unavailable": return t`Files couldn’t open “${name}”.`;
  }
}

function titleOf(problem: OpenProblem) {
  switch (problem.kind) {
    case "notKept": return t`Default Not Saved`;
    case "othersChanged": return t`Default Apps Changed`;
    case "severalKinds":
    case "files": return t`Couldn’t Open`;
    case "file": {
      const { failure } = problem;
      return failure.kind === "noApp" && PROGRAMS.has(failure.fileKind) ? t`Program Not Started`
        : failure.kind === "noAnswer" ? t`No Answer`
        : t`Couldn’t Open`;
    }
  }
}

function description(problem: OpenProblem) {
  switch (problem.kind) {
    case "file": return sentence(problem.name, problem.failure);
    case "files": return groupSentence(problem.total, problem.failures);
    case "notKept": return t`Files couldn’t confirm that your choice of default app was saved.`;
    case "othersChanged": return t`Your choice was saved, but other default apps changed at the same time.`;
    case "severalKinds": return t`No default app is chosen for these files, and they are of different kinds.`;
  }
}

// Several files: one sentence for all of them.
function groupSentence(total: number, failures: readonly OpenFailure[]) {
  const failed = failures.length;
  if (failures.some(failure => failure.kind === "noAnswer")) {
    return t`An app didn’t answer, so some of the ${total} files may not have opened.`;
  }
  return t`${failed} of the ${total} files couldn’t be opened.`;
}

//
// Props.
//

interface OpenProblemDialogProps {
  readonly problem: OpenProblem;
  readonly testID: string;
  readonly onDismiss: () => void;
}

//
// Component.
//

export const OpenProblemDialog: FC<OpenProblemDialogProps> = props => {
  const { problem, testID, onDismiss } = props;
  return (
    <CommandScope name="open" isModal>
      <Dialog
        title={titleOf(problem)}
        description={description(problem)}
        testID={testID}
        onConfirm={onDismiss}
      />
    </CommandScope>
  );
};
