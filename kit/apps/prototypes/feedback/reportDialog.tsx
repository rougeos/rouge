// Form B of the report (T1902): an ordinary dialog, modal, with the picture under the text. After
// Send it says the same as the panel.
import type { FC } from "react";
import { Dialog, TextArea } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { ReportDetails } from "./reportDetails.tsx";
import { ReportPicture } from "./reportPicture.tsx";
import type { ReportController } from "./useReport.ts";

//
// Props.
//

interface ReportDialogProps {
  readonly draft: ReportController;
  readonly isOnline: boolean;
  /** The app that quit, when the report is opened from that notice. */
  readonly quitApp: string | undefined;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Component.
//

export const ReportDialog: FC<ReportDialogProps> = props => {
  const { draft, isOnline, quitApp, testID, onClose } = props;
  const { report, write, setPicture, setLeftOut, setAddress, send, clear } = draft;

  if (report.stage !== "writing") {
    return (
      <Dialog
        title={report.stage === "kept" ? t`Kept for Later` : t`Sent`}
        description={report.stage === "kept" ? t`There is no network. Your report will be sent when you are back online.` : t`Thank you. If you left an address, an answer goes there.`}
        confirmLabel={t`Done`}
        testID={`${testID}-sent`}
        onConfirm={() => { clear(); onClose(); }}
        onCancel={() => { clear(); onClose(); }}
      />
    );
  }

  return (
    <Dialog
      isWide
      title={t`Report Feedback`}
      confirmLabel={t`Send`}
      isConfirmDisabled={report.text.trim() === ""}
      testID={testID}
      onConfirm={() => send(isOnline)}
      onCancel={onClose}
    >
      <TextArea label={t`What happened?`} placeholder={quitApp ? t`What were you doing when ${quitApp} quit?` : t`What happened?`} minLines={4} maxLines={8} value={report.text} shouldAutoFocus testID={`${testID}-text`} onChange={write} onSubmit={() => report.text.trim() && send(isOnline)} />
      <ReportPicture picture={report.picture} width={480} height={240} testID={`${testID}-picture`} onChange={setPicture} />
      <ReportDetails leftOut={report.leftOut} address={report.address} quitApp={quitApp} testID={`${testID}-details`} onChangeLeftOut={setLeftOut} onChangeAddress={setAddress} />
    </Dialog>
  );
};
