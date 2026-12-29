// The question that wants an administrator's password (T2380), in the look of the desktop's other questions (the
// library's dialog.tsx, which takes the keyboard and is not for here). What was typed is a count: the
// compositor has the letters and sends them, and Escape is its own.
//
// Every name in it is somebody's text: plain, and in no log.
import type { FC } from "react";
import { Button, Column, Icon, Menu, Pressable, PressableContext, Row } from "@rouge-kit/components";
import { chevronsUpDown } from "@rouge-kit/icons";
import { plural, select, t, type Text } from "@rouge-kit/intl";
import { SecretField } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { calledName } from "./calledName.ts";
import { answer, askForAdministrator, type AdministratorQuestion as Question } from "./lockLine.ts";
import { useBarKeys } from "./useBarKeys.ts";
import { asButton, asMenu, asSelected, useHeard } from "./useHeard.ts";
import { useLayoutNames } from "./useLayoutNames.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";
import { waitMessage } from "./waitMessage.ts";

//
// Constants.
//

/** The `testID` of the element that has all the others in it. */
const ROOM = "question";
const [ADMINISTRATOR, CANCEL, CONFIRM] = ["question-administrator", "question-cancel", "question-confirm"] as const;

function titleOf({ what }: Question): Text {
  switch (what) {
    case "restart": return t`Restart the Computer?`;
    case "shutDown": return t`Shut Down the Computer?`;
    case "forgetNetwork": return t`Forget Network?`;
    case "forgetDevice": return t`Forget Device?`;
    case "appData": return t`Show App Data?`;
  }
}

/** Whole sentences, one after the other. */
function descriptionOf({ what, thing = "", people, morePeople }: Question): Text {
  const count = people.length + morePeople;
  const all = people.map(calledName).join(", ");
  const names = morePeople === 0 ? all : t.string`${all} and ${plural(morePeople, { one: "# more person", other: "# more people" })}`;

  if (what === "appData") {
    return t`This needs an administrator’s password.`;
  }
  if (what === "forgetNetwork" || what === "forgetDevice") {
    const needed = t.string`Forgetting it needs an administrator’s password.`;
    const who = count === 0 ? t.string`Somebody else` : names;
    return what === "forgetNetwork" ? t`${who} saved “${thing}”. ${needed}` : t`${who} paired “${thing}”. ${needed}`;
  }
  const needed = t.string`${select(what, {
    shutDown: "A shutdown needs an administrator’s password.",
    other: "A restart needs an administrator’s password.",
  })}`;
  const then = t.string`${select(what, { shutDown: "The computer shuts down once the windows are closed.", other: "The computer restarts once the windows are closed." })}`;
  if (count === 0) {
    return t`${needed} ${then}`;
  }
  const signedIn = t.string`${names} ${plural(count, { one: "is signed in.", other: "are signed in." })}`;
  return t`${signedIn} ${needed} ${then}`;
}

/** Why a password was not taken, by the service's word for it. */
function cannotMessage(why: string | undefined, name: string): Text {
  switch (why) {
    case "memory": return t`There is not enough memory to check the password. Close something and try again.`;
    // The word is the short code for whoever helps.
    case "account":
    case "image":
    case "repair": return t`The account of ${name} cannot be checked (${why}).`;
    case "not_administrator": return t`${name} is no longer an administrator.`;
    default: return t`The password cannot be checked now.`;
  }
}

//
// Props.
//

interface AdministratorQuestionProps {
  readonly question: Question;
  readonly onSubmit: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  size-full
  items-center
  justify-center
`;

const Panel = tiwi(Column)`
  w-96
  gap-fields
  p-dialog
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

const Words = tiwi(Column)`
  gap-2.5
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  truncate-fade
`;

const Description = tiwi.text`
  text-xs
  leading-[19px]
  text-secondary
  whitespace-normal
`;

const Who = tiwi(Row)`
  w-full
  items-center
  justify-between
  gap-controls
`;

const Name = tiwi.text`
  min-w-0
  shrink
  text-xs
  text-primary
  truncate-fade
`;

// As the library's pop-up button (select.tsx), whose list has no way to be told of its keys.
const Chosen = tiwi(Pressable)`
  flex
  flex-row
  items-center
  min-w-0
  h-6
  px-2
  gap-1.5
  rounded-[9px]
  corner-continuous
  text-primary
  bg-fill-2
  active:bg-fill-4
  open:bg-fill-4
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled
`;

const Chevron = tiwi.view`
  shrink-0
  text-secondary
`;

// Its height is there with nothing to say, so that the buttons stay where they are.
const Message = tiwi(Column)`
  w-full
  min-h-6
  pt-1.5
`;

const MessageText = tiwi.text`
  text-xs
  leading-[19px]
  text-primary
  whitespace-normal
`;

const Note = tiwi(MessageText)`
  text-secondary
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

//
// Component.
//

export const AdministratorQuestion: FC<AdministratorQuestionProps> = props => {
  const { question, onSubmit } = props;
  const { administrators, check, chosen, isCapsLockOn, layouts, moreAdministrators, typed, until, what, why } = question;
  const name = calledName(administrators[chosen]!);
  const isChecking = check === "checking";
  const { left, isUnknown } = useWait(until, true);
  const { isSlow } = useSlowCheck(isChecking);
  const { names } = useLayoutNames(layouts);
  const canChoose = administrators.length > 1 && !isChecking;
  const canSubmit = typed > 0 && !isChecking;
  const cancel = () => answer(false);
  const { keys, menu, highlight } = useBarKeys([
    ...(canChoose ? [{ id: ADMINISTRATOR }] : []),
    { id: CANCEL, onPress: cancel },
    ...(canSubmit ? [{ id: CONFIRM, onPress: onSubmit }] : []),
  ], false, ROOM);
  const title = titleOf(question);
  const message = isChecking ? (isSlow ? t`Still checking. This takes longer than usual.` : t`Checking…`)
    : left !== undefined ? waitMessage(left)
    : isUnknown && check !== "ready" ? t`Too many attempts. Try again later.`
    : check === "cannot" ? cannotMessage(why, name)
    : check === "ready" && isCapsLockOn ? t`Caps Lock is on`
    : check === "wrong" ? t`Incorrect password. Try again.`
    : check === "wait" && until === undefined ? t`Another check is going on. Try again in a moment.`
    : undefined;
  const description = descriptionOf(question);
  const more = moreAdministrators > 0 ? t`${plural(moreAdministrators, { one: "# more administrator", other: "# more administrators" })} can do this from their own account.` : undefined;
  const confirm = t`${select(what, { restart: "Restart", shutDown: "Shut Down", appData: "Show", other: "Forget" })}`;
  const layout = layouts ? names[layouts.on] : undefined;
  const marked = highlight === undefined ? undefined : calledName(administrators[Number(highlight)]!);
  useHeard(title, description, more);
  // Where the keys are, in words.
  useHeard(
    menu !== undefined ? marked && (Number(highlight) === chosen ? asSelected(marked) : marked)
    : keys.stop === ADMINISTRATOR ? asMenu(t`Administrator: ${name}`)
    : keys.stop === CANCEL ? asButton(t`Cancel`)
    : keys.stop === CONFIRM ? asButton(confirm)
    : t`Password for ${name}`,
  );
  useHeard(message);
  useHeard(layout === undefined ? undefined : t`Keyboard Layout: ${layout}`);

  return (
    <Layout role="none" testID={ROOM}>
      <Panel role="dialog" aria-label={title} testID="question-panel">
        <Words role="none">
          <Title>{title}</Title>
          <Description>{description}</Description>
        </Words>
        <Who role="none">
          <Name>{t`Administrator`}</Name>
          {administrators.length > 1 ? (
            <Menu
              label={t`Administrator`}
              align="end"
              entries={administrators.map((person, i) => ({ value: String(i), label: calledName(person), isChecked: i === chosen }))}
              openRequest={keys.request?.stop === ADMINISTRATOR ? keys.request.number : undefined}
              keysTo={keys.menuKeys}
              onHighlight={keys.onHighlight}
              hasKeys={keys.stop === ADMINISTRATOR}
              within={ROOM}
              testID={ADMINISTRATOR}
              trigger={(
                <Chosen label={t`Administrator: ${name}`} isDisabled={isChecking}>
                  <Name role="none">{name}</Name>
                  <Chevron role="none"><Icon icon={chevronsUpDown} size={14} stroke={1.75} /></Chevron>
                </Chosen>
              )}
              onAction={place => askForAdministrator(Number(place))}
              onOpenChange={isOpen => keys.onOpenChange(ADMINISTRATOR, isOpen)}
            />
          ) : <Name testID={ADMINISTRATOR}>{name}</Name>}
        </Who>
        {layouts ? (
          <Who role="none">
            <Name>{t`Keyboard Layout`}</Name>
            <Name testID="question-layout">{layout}</Name>
          </Who>
        ) : undefined}
        <Column role="none">
          <SecretField
            label={t`Password for ${name}`}
            placeholder={t`Password`}
            size="large"
            typed={typed}
            hasKeys={keys.stop === undefined}
            isInvalid={check === "wrong" && left === undefined}
            isClosed={left !== undefined && typed === 0 && !isChecking}
            testID="question-field"
          />
          <Message role="group" aria-label={message ?? ""} testID="question-message">
            {message ? <MessageText role="none">{message}</MessageText> : undefined}
          </Message>
          {moreAdministrators > 0 ? (
            <Note testID="question-more">{more}</Note>
          ) : undefined}
        </Column>
        <Actions role="none">
          <PressableContext.Provider value={{ hasKeys: keys.stop === CANCEL }}>
            <Button size="large" testID={CANCEL} onPress={cancel}>{t`Cancel`}</Button>
          </PressableContext.Provider>
          <PressableContext.Provider value={{ hasKeys: keys.stop === CONFIRM }}>
            <Button size="large" variant="primary" isDisabled={!canSubmit} testID={CONFIRM} onPress={onSubmit}>
              {confirm}
            </Button>
          </PressableContext.Provider>
        </Actions>
      </Panel>
    </Layout>
  );
};
