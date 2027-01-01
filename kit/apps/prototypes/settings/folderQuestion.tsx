// The first-start dialog of the round's app (T2891): the system's own card (desktop/apps/shell-questions),
// over made-up values of the question.
import { useState, type FC } from "react";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import type { AskedFolder } from "@rouge-kit/system";
import { QuestionCard } from "../../../../desktop/apps/shell-questions/src/questionCard.tsx";
import { useQuestionIcon } from "../../../../desktop/apps/shell-questions/src/useQuestionIcon.ts";

//
// Constants.
//

const ICON: readonly Fake[] = [...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Photos") }))];

//
// Props.
//

interface FolderQuestionProps {
  readonly asks: readonly AskedFolder[] | undefined;
  readonly onAnswer: (isFilesAllowed: boolean, isNotifying: boolean) => void;
  readonly onRefuse: () => void;
}

//
// Component.
//

export const FolderQuestion: FC<FolderQuestionProps> = props => {
  const { asks, onAnswer, onRefuse } = props;
  const words = asks === undefined ? ["notifications"] : ["files", "notifications"];
  const [allowed, setAllowed] = useState<ReadonlySet<string>>(new Set(words));
  const change = (word: string, isAllowed: boolean) => setAllowed((now) => new Set(isAllowed ? [...now, word] : [...now].filter((w) => w !== word)));

  return (
    <Fakes fakes={ICON}>
      <QuestionCard
        view={{
          question: {
            number: "1", kind: "first", id: "Photos", name: "Photos", nameFrom: "source", source: "Flathub", maker: "confirmed", publisher: "example.org", risks: [], isRunning: false,
            permissions: words.map((word) => ({ word, isOn: true, ...(word === "files" ? { folders: asks } : {}) })),
          },
          isAsked: false, isSaid: false, reached: 0, isDefault: true, allowed, isFailed: false, drawing: 0,
        }}
        onChange={change}
        onAnswer={() => onAnswer(allowed.has("files"), allowed.has("notifications"))}
        onRefuse={onRefuse}
        onClose={onRefuse}
        onMove={() => {}}
      />
    </Fakes>
  );
};
