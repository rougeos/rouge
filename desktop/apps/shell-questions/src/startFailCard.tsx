// The dialog of an app that closed before it showed a window: its icon, one sentence with its name,
// "OK" and "Try Again". Escape is OK.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { StartFailQuestion } from "./useStartFailQuestion.ts";

//
// Props.
//

interface StartFailCardProps {
  readonly question: StartFailQuestion;
  readonly onTryAgain: () => void;
  readonly onClose: () => void;
  /** A press on a part of the card that is no control: it can be dragged by it. */
  readonly onMove: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-96
  max-w-full
  max-h-full
  py-5
  gap-3
  rounded-[20px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

const Inside = tiwi(Column)`
  gap-3
  shrink
  min-h-0
`;

const Title = tiwi.text`
  shrink-0
  mx-5
  text-xl
  font-semibold
  truncate-fade
`;

const Said = tiwi(Row)`
  items-start
  gap-3
  shrink-0
  mx-5
`;

const Sentence = tiwi.text`
  flex-1
  min-w-0
  text-xs
  leading-[19px]
  whitespace-normal
`;

const Actions = tiwi(Row)`
  flex-wrap
  justify-end
  shrink-0
  gap-2
  mx-5
`;

// Tab stays inside, as in the library's modal dialog: a stop before the first control and one after
// the last, each sending the focus to the other end.
const Stop = tiwi.view`
  absolute
  size-px
`;

//
// Component.
//

export const StartFailCard: FC<StartFailCardProps> = props => {
  const { question, onTryAgain, onClose, onMove } = props;
  const { appName, icon, reached } = question;
  const inside = useRef<HostNode>(null);
  const actions = useRef<HostNode>(null);
  useEffect(() => {
    if (reached > 0 && inside.current) {
      void native.focusFirst(inside.current);
    }
  }, [reached]);
  const title = t`This App Couldn’t Open`;
  const sentence = t.string`“${appName}” closed before showing a window.`;

  return (
    <Panel isWindowMaterial role="dialog" aria-label={[String(title), sentence].join("\n")} testID="start-failed-card" takesPointer keys={["Escape"]} onKeyDown={onClose}
      // The library gives a press to the innermost that listens: a control keeps its own.
      onTrack={e => e.phase === "down" ? onMove() : undefined}>
      {reached > 0 ? <Stop role="none" focusable onFocus={() => void (actions.current && native.focusFirst(actions.current))} /> : undefined}
      <Inside ref={inside} role="none">
        <Title role="heading">{title}</Title>
        <Said role="none">
          <AppIcon icon={icon} size={48} />
          <Sentence testID="start-failed-sentence">{sentence}</Sentence>
        </Said>
        <Actions ref={actions} role="none">
          <Button size="large" testID="start-failed-ok" onPress={onClose}>{t`OK`}</Button>
          <Button size="large" variant="primary" isDefault testID="start-failed-again" onPress={onTryAgain}>{t`Try Again`}</Button>
        </Actions>
      </Inside>
      {reached > 0 ? <Stop role="none" focusable onFocus={() => void (inside.current && native.focusFirst(inside.current))} /> : undefined}
    </Panel>
  );
};
