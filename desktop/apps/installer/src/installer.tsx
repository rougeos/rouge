// The installer's pages (T2445): which one is shown. What is done with the service is the controller's
// (useInstaller.ts); what was chosen on the first page, and every word, is here and in the pages.
import { useState, type FC } from "react";
import { Button, Column, Spinner, Text, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallAnswers } from "@rouge-kit/system/installer";
import { ConfirmPage } from "./confirmPage.tsx";
import { diskHolds, diskName, isOffered } from "./diskWords.ts";
import { DiskRow } from "./diskRow.tsx";
import { EndPage } from "./endPage.tsx";
import { InstallerPage } from "./installerPage.tsx";
import { noteWords } from "./noteWords.ts";
import { ProgressPage } from "./progressPage.tsx";
import { useInstaller } from "./useInstaller.ts";
import { WelcomePage } from "./welcomePage.tsx";

//
// Props.
//

export interface InstallerProps {
  /** In the program's own window; else a drawn frame, as on the canvas. */
  readonly isAppWindow?: boolean;
}

//
// Style.
//

const Line = tiwi.text`
  whitespace-normal
  text-primary
`;

const Disks = tiwi(Column)`
  gap-2
`;

//
// Component.
//

export const Installer: FC<InstallerProps> = props => {
  const { isAppWindow } = props;
  const { page, choosing, choose, back, start, restart } = useInstaller();
  const [answers, setAnswers] = useState<InstallAnswers>({});
  const [isWelcomed, setIsWelcomed] = useState(false);
  const startWindows = t`Start Windows once, and look that the protection is on for every drive (manage-bde -status).`;

  const shown = () => {
    switch (page.is) {
      case "looking": return (
        <InstallerPage testID="installer-looking" title={t`Looking at this computer`}>
          <Spinner label={t`Looking at this computer`} />
        </InstallerPage>
      );
      case "lost": {
        const unknown = t`Whether an installation is running, or how one ended, is not known. Do not switch the computer off yet. This page changes when the installer answers again.`;
        return (
          <InstallerPage testID="installer-lost" title={t`The installer does not answer`} said={[unknown]}>
            <Line>{unknown}</Line>
          </InstallerPage>
        );
      }
      case "running": return <ProgressPage state={page.state} />;
      case "ended": return <EndPage state={page.state} onRestart={restart} />;
      case "refused": {
        const lines = [noteWords(page.note), t`Nothing was changed.`, ...(page.shouldStartWindows ? [startWindows] : [])];
        return (
          <InstallerPage
            testID="installer-refused"
            title={t`Rouge cannot be installed on this computer`}
            said={lines}
            buttons={<Button testID="installer-restart" onPress={() => restart("system")}><Tr>Restart</Tr></Button>}
          >
            {lines.map((words, place) => <Line key={place}>{words}</Line>)}
          </InstallerPage>
        );
      }
      case "blocked": {
        const why = t`A drive of Windows needs steps that this stick cannot take you through yet. Nothing was changed.`;
        return (
          <InstallerPage testID="installer-blocked" title={t`This disk cannot be used yet`} said={[why]} buttons={<Button testID="installer-back" onPress={back}><Tr>Go Back</Tr></Button>}>
            <Line>{why}</Line>
          </InstallerPage>
        );
      }
      case "confirm": return <ConfirmPage key={page.plan.plan} plan={page.plan} isStarting={page.isStarting} onBack={back} onStart={() => start(answers)} />;
      case "disks": {
        if (!isWelcomed) return <WelcomePage answers={answers} onAnswer={setAnswers} onContinue={() => setIsWelcomed(true)} />;
        const changed = page.hasChanged ? page.note ? noteWords(page.note) : t`The disks are not as they were. Choose again.` : undefined;
        // The keys come to no disk that has no button, so the page says those itself.
        const others = page.disks.filter(disk => !isOffered(disk)).flatMap(disk => [diskName(disk), ...diskHolds(disk), ...(disk.note ? [noteWords(disk.note)] : [])]);
        return (
          <InstallerPage
            testID="installer-disks"
            title={t`Where should Rouge go?`}
            said={[changed, ...others, page.shouldStartWindows ? startWindows : undefined].filter(words => words !== undefined)}
            buttons={<Button testID="installer-back" onPress={() => setIsWelcomed(false)}><Tr>Go Back</Tr></Button>}
          >
            {changed ? <Line role="status">{changed}</Line> : undefined}
            <Disks>
              {page.disks.map(disk => <DiskRow key={disk.id} disk={disk} isBusy={choosing !== undefined} onChoose={choose} />)}
            </Disks>
            {page.shouldStartWindows ? <Line>{startWindows}</Line> : undefined}
          </InstallerPage>
        );
      }
    }
  };

  return (
    <WindowFrame title={t`Install Rouge`} isAppWindow={isAppWindow} width={720} height={600} testID="installer">
      {shown()}
    </WindowFrame>
  );
};
