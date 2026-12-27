// The dialog of an app's first start (T1734, D443), a design round's copy of the library's Dialog:
// the same panel, title and buttons, with what Dialog lacks (an icon, no default button, not taking
// the keyboard by itself). The real one goes into the library.
//
// Look "app": who asks first (icon, name, source), the warning under it, then the switches.
// Look "buttons": the icon at the title's end, one sentence, and the warning just above the buttons.
import { useEffect, useRef, useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppTile } from "./appTile.tsx";
import { ALWAYS_OFF, ORDER, type FirstCase } from "./cases.ts";
import { PermissionList } from "./permissionList.tsx";
import type { PermissionStrings, Word } from "./strings.ts";

//
// Types.
//

export type Look = "app" | "buttons";

//
// Constants.
//

/** How long the dialog is in sight before a press counts, in ms. */
const IN_SIGHT = 500;

const SOURCE = "Flathub";

//
// Props.
//

interface PermissionDialogProps {
  readonly asking: FirstCase;
  readonly look: Look;
  readonly text: PermissionStrings;
  /** It came from the person's own press: it takes the keyboard. */
  readonly hasKeyboard: boolean;
  /** Saving did not work: it stays and says so. */
  readonly isFailed: boolean;
  readonly testID: string;
  readonly onAnswer: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-96
  max-h-full
  pt-3.5
  pb-4
  gap-3
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

const Heading = tiwi(Row)`
  items-center
  justify-between
  gap-3
  shrink-0
  mx-4
`;

const Title = tiwi.text`
  min-w-0
  text-xl
  font-semibold
  truncate-fade
`;

const Identity = tiwi(Row)`
  items-center
  gap-3
  shrink-0
  mx-4
`;

const Names = tiwi(Column)`
  flex-1
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  whitespace-normal
`;

const Fact = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Sentence = tiwi(Column)`
  shrink-0
  mx-4
  gap-0.5
`;

const Asks = tiwi.text`
  text-xs
  whitespace-normal
`;

const Warning = tiwi.text`
  shrink-0
  mx-4
  text-xs
  font-medium
  text-warning
  whitespace-normal
`;

// The switches scroll when the screen is too low; what is above and below them stays in sight.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
  px-4
  gap-2
  scroll-fade
  scroll-fade-min-0
`;

const Failed = tiwi.text`
  shrink-0
  mx-4
  text-xs
  text-danger
  whitespace-normal
`;

const Actions = tiwi(Row)`
  justify-end
  shrink-0
  gap-2
  mx-4
`;

//
// Component.
//

export const PermissionDialog: FC<PermissionDialogProps> = props => {
  const { asking, look, text, hasKeyboard, isFailed, testID, onAnswer, onClose } = props;
  const { name, claimedId, tile, isConfirmed, publisher, kind, permissions } = asking;
  const panel = useRef<HostNode>(null);
  const [isInSight, setIsInSight] = useState(false);
  const [allowed, setAllowed] = useState<ReadonlySet<Word>>(
    () => new Set(permissions.map(p => p.word).filter(word => isConfirmed && !ALWAYS_OFF.includes(word))),
  );
  useEffect(() => {
    const wait = setTimeout(() => setIsInSight(true), IN_SIGHT);
    return () => clearTimeout(wait);
  }, []);
  useEffect(() => {
    if (hasKeyboard && panel.current) {
      void native.focusFirst(panel.current);
    }
  }, []);
  const isUpdate = kind === "update";
  const title = isUpdate ? text.moreTitle : text.openTitle;
  const listed = [...permissions].sort((a, b) => ORDER.indexOf(a.word) - ORDER.indexOf(b.word));
  const identity = publisher !== undefined ? text.publishedBy(publisher) : isConfirmed ? text.confirmed : claimedId;
  const change = (word: Word, isAllowed: boolean) => {
    if (isInSight) {
      setAllowed(before => new Set(isAllowed ? [...before, word] : [...before].filter(w => w !== word)));
    }
  };
  const answer = () => {
    if (isInSight) {
      onAnswer();
    }
  };
  const close = () => {
    if (isInSight) {
      onClose();
    }
  };

  return (
    <Panel ref={panel} role="dialog" aria-label={title} testID={testID} keys={["Escape"]} onKeyDown={close}>
      <Heading role="none">
        <Title role="heading">{title}</Title>
        {look === "buttons" ? <AppTile tile={tile} size={48} /> : undefined}
      </Heading>
      {look === "app" ? (
        <Identity role="none">
          <AppTile tile={tile} size={48} />
          <Names role="group">
            <Name>{name}</Name>
            <Fact>{text.from(SOURCE)}</Fact>
            {identity !== undefined ? <Fact>{identity}</Fact> : undefined}
          </Names>
        </Identity>
      ) : (
        <Sentence role="group">
          <Asks>{isUpdate ? text.nowAsksTo(name) : permissions.length ? text.asksTo(name, SOURCE) : text.asksNothing(name, SOURCE)}</Asks>
          {identity !== undefined ? <Fact>{identity}</Fact> : undefined}
        </Sentence>
      )}
      {look === "app" && !isConfirmed ? <Warning testID={`${testID}-warning`}>{text.warning}</Warning> : undefined}
      {listed.length ? (
        <Middle testID={`${testID}-middle`}>
          <PermissionList permissions={listed} allowed={allowed} text={text} testID={`${testID}-list`} onChange={change} />
          {isUpdate && allowed.has("files") ? <Fact>{text.filesNextTime(name)}</Fact> : undefined}
        </Middle>
      ) : undefined}
      {look === "buttons" && !isConfirmed ? <Warning testID={`${testID}-warning`}>{text.warning}</Warning> : undefined}
      {isFailed ? <Failed role="alert">{text.failed}</Failed> : undefined}
      <Actions role="none">
        <Button size="large" testID={`${testID}-close`} onPress={close}>{isUpdate ? text.notNow : text.dontOpen}</Button>
        {/* With a warning neither button is the default, and neither is louder than the other. */}
        <Button size="large" variant={isConfirmed ? "primary" : "base"} isDefault={isConfirmed && hasKeyboard} testID={`${testID}-answer`} onPress={answer}>
          {isUpdate ? text.done : text.open}
        </Button>
      </Actions>
    </Panel>
  );
};
