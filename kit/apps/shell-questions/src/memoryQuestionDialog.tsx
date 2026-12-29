// The question when memory runs out (T2487; D173, D197): everything that a person has open is paused
// until they answer. It says that nothing is lost, lists what is paused, the largest first, and
// ends what the person chooses. It never answers by itself, and Resume loses nothing: if memory is
// still short, the question comes back.
//
// The focus starts at Resume. Somebody who types on as the question comes up would otherwise press
// the first Force Quit with Space.
import type { FC } from "react";
import { Column, Dialog, Icon, Row, Section, SectionRow } from "@rouge-kit/components";
import { users } from "@rouge-kit/icons";
import { formatSize, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { PausedAppRow } from "./pausedAppRow.tsx";
import type { MemoryQuestionView, PausedApp } from "./pausedApps.ts";

//
// Props.
//

interface MemoryQuestionDialogProps {
  readonly question: MemoryQuestionView;
  /** The last order was not taken. */
  readonly isFailed: boolean;
  readonly onEnd: (app: PausedApp) => void;
  readonly onResume: () => void;
}

//
// Style.
//

const Lists = tiwi(Column)`
  gap-3
`;

const Glyph = tiwi(Row)`
  size-7
  items-center
  justify-center
  text-secondary
`;

const Failed = tiwi.text`
  text-xs
  text-danger
  whitespace-normal
`;

// Read by assistive technology alone: a status is announced as it is added.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const MemoryQuestionDialog: FC<MemoryQuestionDialogProps> = props => {
  const { question, isFailed, onEnd, onResume } = props;
  const { apps, otherBytes, stage } = question;
  let description;
  if (apps.length === 0) {
    // (The compositor asks nothing while only other people's apps are paused. Better these words than an empty question.)
    description = t`Everything is paused, and nothing is lost. Only the other people who are signed in can quit what takes up the memory.`;
  } else if (stage === "notEnough") {
    description = t`That was not enough. Force quit one more app to make room. What you have not saved in it will be lost.`;
  } else if (stage === "roomAgain") {
    description = t`There is room again. Resume, or force quit one more app. What you have not saved in it will be lost.`;
  } else {
    description = t`Everything is paused, and nothing is lost. Force quit an app to make room. What you have not saved in it will be lost.`;
  }

  return (
    <Dialog title={t`Your Computer Is Out of Memory`} description={description} confirmLabel={t`Resume`} isWide shouldFocusButtons hasOwnSurface testID="memory-question" onConfirm={onResume}>
      <Lists role="none">
        {apps.map(({ id, name, isEnding }) => (isEnding ? <Said key={id} role="status" aria-label={t`Quitting ${name}…`} /> : undefined))}
        {stage !== "asking" ? <Said key={stage} role="status" aria-label={description} /> : undefined}
        {apps.length > 0 ? (
          <Section>
            {apps.map(app => <PausedAppRow key={app.id} app={app} onEnd={onEnd} />)}
          </Section>
        ) : undefined}
        {otherBytes > 0 ? (
          <Section>
            <SectionRow label={t`Other People’s Apps`} detail={t`Only they can quit them.`} value={formatSize(otherBytes)} isAlignedNumber picture={<Glyph role="none"><Icon icon={users} size={20} /></Glyph>} testID="memory-others" />
          </Section>
        ) : undefined}
        {isFailed ? <Failed role="alert" testID="memory-failed">{t`That did not work. Try again.`}</Failed> : undefined}
      </Lists>
    </Dialog>
  );
};
