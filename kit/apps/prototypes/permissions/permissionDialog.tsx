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
import { Warning } from "./warning.tsx";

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
  py-5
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
  mx-5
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
  mx-5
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
  mx-5
  gap-0.5
`;

const Asks = tiwi.text`
  text-xs
  whitespace-normal
`;

// The switches scroll when the screen is too low; what is above and below them stays in sight.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
  px-5
  gap-2
  scroll-fade
  scroll-fade-min-0
`;

// What failed stands left of the buttons, or on a line of its own above them when it does not fit.
const Actions = tiwi(Row)`
  flex-wrap
  items-center
  justify-end
  shrink-0
  gap-2
  mx-5

  ${{
    failed: "justify-start",
  }}
`;

const Failed = tiwi.text`
  min-w-0
  max-w-full
  text-xs
  text-danger
  whitespace-normal
`;

const Pair = tiwi(Row)`
  justify-end
  grow
  gap-2
`;

const Nothing = tiwi.text`
  shrink-0
  mx-5
  text-xs
  text-secondary
`;

// Keeps Tab inside, as the library's modal dialog does: a stop before the first control and one
// after the last, each sending the focus to the other end.
// The answer's own box, for the focus to be sent to.
const Last = tiwi.view`
  flex
`;

const Stop = tiwi.view`
  absolute
  size-px
`;

const Inside = tiwi(Column)`
  gap-3
  min-h-0
`;

//
// Component.
//

export const PermissionDialog: FC<PermissionDialogProps> = props => {
  const { asking, look, text, hasKeyboard, isFailed, testID, onAnswer, onClose } = props;
  const { name, claimedId, tile, isConfirmed, publisher, kind, permissions } = asking;
  const inside = useRef<HostNode>(null);
  const last = useRef<HostNode>(null);
  const [isInSight, setIsInSight] = useState(false);
  const [allowed, setAllowed] = useState<ReadonlySet<Word>>(
    () => new Set(permissions.map(p => p.word).filter(word => isConfirmed && !ALWAYS_OFF.includes(word))),
  );
  useEffect(() => {
    const wait = setTimeout(() => setIsInSight(true), IN_SIGHT);
    return () => clearTimeout(wait);
  }, []);
  useEffect(() => {
    if (hasKeyboard && inside.current) {
      void native.focusFirst(inside.current);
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
    <Panel role="dialog" aria-label={title} testID={testID} keys={["Escape"]} onKeyDown={close}>
      {hasKeyboard ? <Stop role="none" focusable onFocus={() => void (last.current && native.focusFirst(last.current))} /> : undefined}
      <Inside ref={inside} role="none">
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
      {look === "app" && !isConfirmed ? <Warning words={text.warning} testID={`${testID}-warning`} /> : undefined}
      {look === "app" && !listed.length ? <Nothing>{text.noPermissions}</Nothing> : undefined}
      {listed.length ? (
        <Middle testID={`${testID}-middle`}>
          <PermissionList permissions={listed} allowed={allowed} text={text} testID={`${testID}-list`} onChange={change} />
          {isUpdate && allowed.has("files") ? <Fact>{text.filesNextTime(name)}</Fact> : undefined}
        </Middle>
      ) : undefined}
      {look === "buttons" && !isConfirmed ? <Warning words={text.warning} testID={`${testID}-warning`} /> : undefined}
      <Actions role="none" $failed={isFailed}>
        {isFailed ? <Failed role="alert">{text.failed}</Failed> : undefined}
        <Pair role="none">
          <Button size="large" testID={`${testID}-close`} onPress={close}>{isUpdate ? text.notNow : text.dontOpen}</Button>
          {/* With a warning neither button is the default, and neither is louder than the other. */}
          <Last ref={last} role="none">
            <Button size="large" variant={isConfirmed ? "primary" : "base"} isDefault={isConfirmed && hasKeyboard} testID={`${testID}-answer`} onPress={answer}>
              {isUpdate ? text.done : text.open}
            </Button>
          </Last>
        </Pair>
      </Actions>
      </Inside>
      {hasKeyboard ? <Stop role="none" focusable onFocus={() => void (inside.current && native.focusFirst(inside.current))} /> : undefined}
    </Panel>
  );
};
