// The first-start dialog of the round's app (T2891): the system's own card (desktop/apps/shell-questions),
// over made-up values of the question.
import { useState, type FC } from "react";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { isEveryFolder, type AskedFolder } from "@rouge-kit/system";
import { QuestionCard } from "../../../../desktop/apps/shell-questions/src/questionCard.tsx";
import { folderWord } from "../../../../desktop/apps/shell-questions/src/questionFlow.ts";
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
  readonly publisher: string;
  /** The name of a folder whose switch starts off, so that the canvas shows one. */
  readonly off?: string;
  /** It asks for all the other permissions too, with reasons, so that the list is longer than a screen. */
  readonly isAskingMore?: boolean;
  readonly onAnswer: (allowed: readonly AskedFolder[], isNotifying: boolean) => void;
  readonly onRefuse: () => void;
}

//
// Component.
//

export const FolderQuestion: FC<FolderQuestionProps> = props => {
  const { asks, publisher, off, isAskingMore, onAnswer, onRefuse } = props;
  const others = isAskingMore ? ["camera", "microphone", "location", "background", "notifications"] : ["notifications"];
  // Where only some folders are asked for, each has its switch.
  const isSeparate = asks !== undefined && !isEveryFolder(asks);
  const words = [...(isSeparate ? asks.map((folder) => folderWord(folder.name)) : asks === undefined ? [] : ["files"]), ...others];
  const [allowed, setAllowed] = useState<ReadonlySet<string>>(new Set(words.filter((word) => off === undefined || word !== folderWord(off))));
  const change = (word: string, isAllowed: boolean) => setAllowed((now) => new Set(isAllowed ? [...now, word] : [...now].filter((w) => w !== word)));

  return (
    <Fakes fakes={ICON}>
      <QuestionCard
        view={{
          question: {
            number: "1", kind: "first", id: "Photos", name: "Photos", nameFrom: "source", source: "Flathub", maker: "confirmed", publisher, risks: [], isRunning: false,
            permissions: [...(asks === undefined ? [] : [{ word: "files", isOn: true, folders: asks }]), ...others.map((word) => ({ word, isOn: true, ...(isAskingMore && word !== "notifications" ? { reason: "To add what you record to your albums" } : {}) }))],
          },
          isAsked: false, isSaid: false, reached: 0, isDefault: true, allowed, isFailed: false, drawing: 0,
        }}
        isOverPicture
        onChange={change}
        onAnswer={() => onAnswer((asks ?? []).filter((folder) => allowed.has(isSeparate ? folderWord(folder.name) : "files")), allowed.has("notifications"))}
        onRefuse={onRefuse}
        onClose={onRefuse}
        onMove={() => {}}
      />
    </Fakes>
  );
};
