// The dialog of a disk that cannot be ejected yet (T111), a part of the desktop's one program beside
// the system's other questions: its own surface over the windows, there only while there is something
// to see. The person pressed Eject, so the dialog has the keyboard; the notice of a wait never has.
import { useEffect, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ShellSurface, surfacesHanded } from "@rouge-kit/react";
import { inputBegan } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { DiskQuestionDialog } from "./diskQuestionDialog.tsx";
import { DiskWaitingNotice } from "./diskWaitingNotice.tsx";
import { useDiskQuestion } from "./useDiskQuestion.ts";

//
// Style.
//

const Whole = tiwi(Column)`
  size-full
`;

// Under the menu bar, at the far end: where notifications come.
const Corner = tiwi(Column)`
  size-full
  items-end
  pt-10
  pe-3
`;

//
// Component.
//

export const DiskQuestion: FC = () => {
  const { question, waiting, drawing, drawn, show, quitAndEject, tryAgain, cancel } = useDiskQuestion();
  const isAsking = question !== undefined;
  useEffect(() => {
    let isStanding = true;
    // A no comes after surfacesHanded's own asking: a surface that cannot be drawn for longer, or one that
    // went meanwhile. The effect is not run again, so it is asked for as long as it stands.
    const ask = () => void surfacesHanded().then(({ isHanded }) => {
      if (!isStanding) {
        return;
      }
      if (isHanded) {
        drawn(drawing!);
      } else {
        ask();
      }
    });
    if (isAsking && drawing !== undefined) {
      ask();
    }
    return () => {
      isStanding = false;
    };
  }, [isAsking, drawing]);

  // Only what the compositor saw a person press is an order (diskFlow.ts, and the compositor's own).
  const key = t`Go to it with Tab, then press Space.`;

  if (question) {
    return (
      <ShellSurface name="disk" level="aboveAll" keyboard="whileShown" testID="disk-surface">
        <Whole role="none" assistiveRefusal={{ withKeyboard: key, without: key }}>
          <DiskQuestionDialog disk={question.disk} users={question.users} openCount={question.openCount} isStillOpen={question.isStillOpen} hasLetGo={question.hasLetGo} onShow={show} onQuitAndEject={() => quitAndEject(inputBegan())} onTryAgain={() => tryAgain(inputBegan())} onCancel={cancel} />
        </Whole>
      </ShellSurface>
    );
  }

  return waiting ? (
    <ShellSurface name="disk-waiting" level="aboveAll" keyboard="never" pointer="regions" testID="disk-waiting-surface">
      <Corner role="none">
        <DiskWaitingNotice disk={waiting.disk} apps={waiting.apps} onCancel={cancel} />
      </Corner>
    </ShellSurface>
  ) : null;
};
