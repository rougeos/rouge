// Form A of the report (T1902): a panel over the desktop, as the launcher. The text on the left has
// the keyboard at once, the picture is beside it, and there is one button. It is not modal: the
// windows stay as they are, Escape or a press outside puts the panel away, and what was typed is
// still there the next time.
import { useEffect, useRef, type FC } from "react";
import { Button, Column, Row, SegmentedControl, TextArea } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ReportDetails } from "./reportDetails.tsx";
import { ReportPicture } from "./reportPicture.tsx";
import { ReportSent } from "./reportSent.tsx";
import type { ReportController } from "./useReport.ts";

//
// Props.
//

interface ReportPanelProps {
  readonly draft: ReportController;
  /** With the choice between a problem and an idea. */
  readonly hasKind?: boolean;
  readonly isOnline: boolean;
  /** The app that quit, when the report is opened from that notice. */
  readonly quitApp: string | undefined;
  /** Previews only: the line of what goes with it, open. */
  readonly isInitiallyDetailed?: boolean;
  /** The field takes the keyboard as the panel opens. The canvas ignores a field that asks for it
   *  at start, so the app asks; an entry that draws several panels does not. */
  readonly isTyping?: boolean;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Plate = tiwi(Column)`
  w-[720px]
  p-4
  gap-3
  rounded-[18px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  backdrop-material
  border-hairline
  border-line-1
  shadow-floating
  text-primary
`;

const Head = tiwi(Row)`
  items-center
  justify-between
  h-6
  gap-3
`;

const Title = tiwi.text`
  text-sm
  font-semibold
`;

// As tall with a picture as without, so that the panel does not move when it is left out.
const Body = tiwi(Row)`
  h-[302px]
  gap-4

  ${{
    bare: `
      flex-col
      gap-2
    `,
  }}
`;

const Words = tiwi(Column)`
  w-[288px]

  ${{
    wide: "w-full",
  }}
`;

const Foot = tiwi(Row)`
  items-center
  justify-between
  gap-3
`;

const Keys = tiwi.text`
  text-xs
  text-tertiary
`;

//
// Component.
//

export const ReportPanel: FC<ReportPanelProps> = props => {
  const { draft, hasKind, isOnline, quitApp, isInitiallyDetailed, isTyping, testID, onClose } = props;
  const { report, write, setKind, setPicture, setLeftOut, setAddress, send, clear } = draft;
  const isEmpty = report.text.trim() === "";
  const words = useRef<HostNode>(null);
  useEffect(() => {
    if (isTyping && words.current) {
      void native.focusFirst(words.current);
    }
  }, [report.stage]);

  return (
    <Plate role="dialog" aria-label={t`Report Feedback`} isFloatingPanel testID={testID} keys={["Escape"]} onKeyDown={onClose}>
      {report.stage === "writing" ? (
        <>
          <Head role="none">
            <Title><Tr>Report Feedback</Tr></Title>
            {hasKind ? (
              <SegmentedControl size="small" label={t`Kind`} options={[{ value: "problem", label: t`Problem` }, { value: "idea", label: t`Idea` }]} value={report.kind} testID={`${testID}-kind`} onChange={to => setKind(to as "problem" | "idea")} />
            ) : null}
          </Head>
          <Body role="none" $bare={!report.picture.isIncluded}>
            <Words ref={words} role="none" $wide={!report.picture.isIncluded}>
              <TextArea
                label={t`What happened?`}
                placeholder={hasKind && report.kind === "idea" ? t`What would be better?` : quitApp ? t`What were you doing when ${quitApp} quit?` : t`What happened?`}
                minLines={report.picture.isIncluded ? 17 : 16}
                maxLines={report.picture.isIncluded ? 17 : 16}
                value={report.text}
                testID={`${testID}-text`}
                onChange={write}
                onSubmit={() => !isEmpty && send(isOnline)}
              />
            </Words>
            <ReportPicture picture={report.picture} width={384} height={240} testID={`${testID}-picture`} onChange={setPicture} />
          </Body>
          <ReportDetails leftOut={report.leftOut} address={report.address} quitApp={quitApp} isInitiallyOpen={isInitiallyDetailed} testID={`${testID}-details`} onChangeLeftOut={setLeftOut} onChangeAddress={setAddress} />
          <Foot role="none">
            <Keys><Tr>Esc closes and keeps your text</Tr></Keys>
            <Button variant="primary" isDisabled={isEmpty} testID={`${testID}-send`} onPress={() => send(isOnline)}>{t`Send`}</Button>
          </Foot>
        </>
      ) : (
        <ReportSent isKept={report.stage === "kept"} testID={`${testID}-sent`} onDone={() => { clear(); onClose(); }} />
      )}
    </Plate>
  );
};
