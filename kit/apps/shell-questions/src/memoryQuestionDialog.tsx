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
import { PausedAppRow, type PausedApp } from "./pausedAppRow.tsx";

//
// Types.
//

export interface MemoryQuestion {
  /** The person's own, the largest first. */
  readonly apps: readonly PausedApp[];
  /** What the apps of other people hold together; 0 where they have none. */
  readonly otherBytes: number;
  /** One was ended, and there is still too little. */
  readonly needsMore: boolean;
}

//
// Props.
//

interface MemoryQuestionDialogProps {
  readonly question: MemoryQuestion;
  readonly onEnd: (id: string) => void;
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

//
// Component.
//

export const MemoryQuestionDialog: FC<MemoryQuestionDialogProps> = props => {
  const { question, onEnd, onResume } = props;
  const { apps, otherBytes, needsMore } = question;
  let description;
  if (apps.length === 0) {
    description = t`Everything is paused, and nothing is lost. Only the other people who are signed in can quit what takes up the memory.`;
  } else if (needsMore) {
    description = t`That was not enough. Force quit one more app to make room. What you have not saved in it will be lost.`;
  } else {
    description = t`Everything is paused, and nothing is lost. Force quit an app to make room. What you have not saved in it will be lost.`;
  }

  return (
    <Dialog title={t`Your Computer Is Out of Memory`} description={description} confirmLabel={t`Resume`} isWide shouldFocusButtons testID="memory-question" onConfirm={onResume}>
      <Lists role="none">
        {apps.length > 0 ? (
          <Section testID="memory-apps">
            {apps.map(app => <PausedAppRow key={app.id} app={app} onEnd={onEnd} />)}
          </Section>
        ) : undefined}
        {otherBytes > 0 ? (
          <Section testID="memory-others">
            <SectionRow label={t`Other People’s Apps`} detail={t`Only they can quit them.`} value={formatSize(otherBytes)} isAlignedNumber picture={<Glyph role="none"><Icon icon={users} size={20} /></Glyph>} />
          </Section>
        ) : undefined}
      </Lists>
    </Dialog>
  );
};
