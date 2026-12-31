// The report as an ordinary window (T1902; the owner, 2026-12-31: "Let's go with the dialog variant
// (but not modal, as its own window)"): the standard title bar and window buttons, the text, the
// picture across the whole width, what goes with it, and Cancel and Send under them. Where the
// window is lower than all that, what is over the buttons scrolls. Escape and Cancel close it and
// keep what was typed.
import { useEffect, useRef, type FC } from "react";
import { Button, Column, Row, TextArea, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ReportDetails } from "./reportDetails.tsx";
import { ReportPicture } from "./reportPicture.tsx";
import { ReportSent } from "./reportSent.tsx";
import type { ReportController } from "./useReport.ts";

//
// Constants.
//

export const REPORT_WIDTH = 520;
/** As tall as all it holds with the whole screen's picture: it opens without a scroll where the
 *  screen has the room. */
export const REPORT_HEIGHT = 642;

//
// Props.
//

interface ReportWindowProps {
  readonly draft: ReportController;
  readonly isOnline: boolean;
  /** The app that quit, when the report is opened from that notice. */
  readonly quitApp: string | undefined;
  readonly isActive: boolean;
  readonly height: number;
  /** The field takes the keyboard as the window opens. The canvas ignores a field that asks for it
   *  at start, so the app asks; an entry that draws a still does not. */
  readonly isTyping?: boolean;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  h-full
  text-primary
`;

const Scroll = tiwi.scroll`
  grow
  min-h-0
`;

const Content = tiwi(Column)`
  p-4
  gap-2
`;

const Actions = tiwi(Row)`
  shrink-0
  justify-end
  gap-controls
  px-4
  py-3
  border-t-hairline
  border-line-1
`;

//
// Component.
//

export const ReportWindow: FC<ReportWindowProps> = props => {
  const { draft, isOnline, quitApp, isActive, height, isTyping, testID, onClose } = props;
  const { report, write, setPicture, setAddress, send, clear } = draft;
  const isEmpty = report.text.trim() === "";
  const isSending = report.stage === "sending";
  const isDone = report.stage === "sent" || report.stage === "kept";
  const words = useRef<HostNode>(null);
  useEffect(() => {
    if (isTyping && words.current) {
      void native.focusFirst(words.current);
    }
  }, [isDone]);
  // A report that has gone is not there the next time the window opens.
  const close = () => {
    if (isDone) {
      clear();
    }
    onClose();
  };

  return (
    <WindowFrame title={t`Report Feedback`} isActive={isActive} isMinimizable={false} width={REPORT_WIDTH} height={height} testID={testID} onClose={close}>
      <Layout role="none" keys={["Escape"]} onKeyDown={close}>
        {isDone ? (
          <ReportSent isKept={report.stage === "kept"} testID={`${testID}-sent`} onDone={close} />
        ) : (
          <>
            <Scroll testID={`${testID}-scroll`}>
              <Content role="none">
                <Column ref={words} role="none">
                  <TextArea
                    label={t`What happened?`}
                    placeholder={quitApp ? t`What were you doing when ${quitApp} quit?` : t`What happened?`}
                    // Without a picture the text has its room.
                    minLines={report.picture.isIncluded ? 3 : 23}
                    maxLines={report.picture.isIncluded ? 8 : 23}
                    value={report.text}
                    isDisabled={isSending}
                    testID={`${testID}-text`}
                    onChange={write}
                    onSubmit={() => !isEmpty && !isSending && send(isOnline)}
                  />
                </Column>
                <ReportPicture picture={report.picture} width={REPORT_WIDTH - 32} testID={`${testID}-picture`} onChange={setPicture} />
                <ReportDetails address={report.address} quitApp={quitApp} testID={`${testID}-details`} onChangeAddress={setAddress} />
              </Content>
            </Scroll>
            <Actions role="none">
              <Button isCancel={isActive} testID={`${testID}-cancel`} onPress={close}>{t`Cancel`}</Button>
              <Button variant="primary" isDisabled={isEmpty || isSending} testID={`${testID}-send`} onPress={() => send(isOnline)}>{isSending ? t`Sending…` : t`Send`}</Button>
            </Actions>
          </>
        )}
      </Layout>
    </WindowFrame>
  );
};
