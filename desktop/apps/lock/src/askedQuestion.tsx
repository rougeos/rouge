// The question that wants a password over the open desktop, in the look of the desktop's other questions (the
// library's dialog.tsx, which takes the keyboard and is not for here): an administrator's, for something of the
// computer (T2380), or the person's own, where an app asks whether it is really them (T2530, D475). What was
// typed is a count: the compositor has the letters and sends them, and Escape is its own. Where the app that
// asks was not in front, the keys are not the question's until the person presses it, and it says so.
//
// Every name in it is somebody's text: plain, and in no log. An app's name is never one of our words: it stands
// between our quotes. It is in our sentence only where it is the catalogue's and the line brings it. What is
// installed here says what an app calls itself and no more, as others can write it: that is said to be so, last.
import type { FC } from "react";
import { Button, Column, Icon, Menu, Pressable, PressableContext, Row } from "@rouge-kit/components";
import { chevronsUpDown } from "@rouge-kit/icons";
import { plural, select, t, type Text } from "@rouge-kit/intl";
import { SecretField } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { foreignName, isolated } from "@rouge-kit/system";
import { calledName } from "./calledName.ts";
import { answer, askForAdministrator, type AskedQuestion as Question } from "./lockLine.ts";
import { useAskingName } from "./useAskingName.ts";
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
/** How much of each end of a long id is drawn: what tells two apart may be at either. */
const ID_END = 22;
const [ADMINISTRATOR, CANCEL, CONFIRM] = ["question-administrator", "question-cancel", "question-confirm"] as const;

function titleOf({ what }: Question): Text {
  switch (what) {
    case "reauthenticate": return t`Is It Really You?`;
    case "unlock": return t`Unlock with Your Password?`;
    case "commandLine": return t`Allow a Command in a Terminal?`;
    case "sshAgent": return t`Allow the Use of a Key?`;
    case "else": return t`Enter Your Password?`;
    case "restart": return t`Restart the Computer?`;
    case "shutDown": return t`Shut Down the Computer?`;
    case "forgetNetwork": return t`Forget Network?`;
    case "forgetDevice": return t`Forget Device?`;
    case "appData": return t`Show App Data?`;
  }
}

/** What an app asks for, in whole sentences: one for each thing and for each way of knowing who asks. `name`: the
 *  catalogue's name for the app, between our quotes, where there is one. */
function askedOf({ what, app }: Question, name: string | undefined): Text {
  const isSure = name !== undefined;
  const isApp = !isSure && app?.sure !== "notKnown";
  switch (what) {
    case "reauthenticate":
      return isSure ? t`“${name}” wants to check that it is you.`
        : isApp ? t`An app wants to check that it is you.`
        : t`A program on this computer wants to check that it is you.`;
    case "unlock":
      return isSure ? t`“${name}” asks for your password to unlock.`
        : isApp ? t`An app asks for your password to unlock.`
        : t`A program on this computer asks for your password to unlock.`;
    case "commandLine":
      return isSure ? t`“${name}” wants to let a command typed in a terminal use it.`
        : isApp ? t`An app wants to let a command typed in a terminal use it.`
        : t`A program on this computer wants to let a command typed in a terminal use it.`;
    case "sshAgent":
      return isSure ? t`“${name}” wants to use one of your keys to sign in to another computer.`
        : isApp ? t`An app wants to use one of your keys to sign in to another computer.`
        : t`A program on this computer wants to use one of your keys to sign in to another computer.`;
    default:
      return isSure ? t`“${name}” asks you to type your password.`
        : isApp ? t`An app asks you to type your password.`
        : t`A program on this computer asks you to type your password.`;
  }
}

/** Whole sentences, one after the other. */
function descriptionOf({ what, thing: said, people, morePeople }: Question): Text {
  const thing = foreignName(said) ?? "";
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

/** An app's id as it is drawn: a long one cut in the middle. */
function shortId(id: string): string {
  return isolated(id.length > 2 * ID_END ? `${id.slice(0, ID_END)}…${id.slice(-ID_END)}` : id);
}

//
// Props.
//

interface AskedQuestionProps {
  readonly question: Question;
  /** What is behind the card is drawn in the same window (the canvas), and the blur of the material is
   *  the renderer's own. On the screen it is the compositor's. */
  readonly isOverPicture?: boolean;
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

// The material of the desktop's other questions (shell-questions' questionCard.tsx).
const Panel = tiwi(Column)`
  w-96
  gap-fields
  p-dialog
  rounded-[20px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  text-primary
  border-hairline
  border-line-2
  shadow-dialog

  ${{
    pictured: `
      bg-material
      backdrop-material
    `,
  }}
`;

const Words = tiwi(Column)`
  gap-2.5
`;

// Round a line that has a name of an app's: nothing of it is drawn past its own height, over another line.
const Clipped = tiwi(Column)`
  overflow-hidden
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

// The app's id: the one thing of it that is sure where its name is only its word. Somebody's text too: one line.
const Id = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-fade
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

// Its height is there with nothing to say, so that the buttons stay where they are. It is also where the
// field's bubble comes, over no button, while it is one line.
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

export const AskedQuestion: FC<AskedQuestionProps> = props => {
  const { question, isOverPicture = false, onSubmit } = props;
  const { administrators, app, check, chosen, hasKeys, isCapsLockOn, layouts, moreAdministrators, typed, until, what, why } = question;
  // With an app that asks, the password is the person's own, and nobody is to be chosen.
  const isOwn = app !== undefined;
  const { name: installed, isRead } = useAskingName(app?.id);
  const catalogued = app?.sure === "catalogue" ? foreignName(app.name) : undefined;
  const appName = foreignName(installed);
  const name = calledName(administrators[chosen]!);
  const isChecking = check === "checking";
  const { left, isUnknown } = useWait(until, true);
  const { isSlow } = useSlowCheck(isChecking);
  const { names } = useLayoutNames(layouts);
  const canChoose = !isOwn && administrators.length > 1 && !isChecking;
  const canSubmit = typed > 0 && !isChecking;
  const cancel = () => answer(false);
  const { keys, menu, highlight } = useBarKeys([
    ...(canChoose ? [{ id: ADMINISTRATOR }] : []),
    { id: CANCEL, onPress: cancel },
    ...(canSubmit ? [{ id: CONFIRM, onPress: onSubmit }] : []),
  ], false, ROOM);
  const title = titleOf(question);
  const isTooMany = left !== undefined || (isUnknown && check !== "ready");
  // Why the password was not taken: in the field's bubble. The rest is no fault, and stands plain.
  const error = isChecking ? undefined
    : left !== undefined ? waitMessage(left)
    : isTooMany ? t`Too many attempts. Try again later.`
    : check === "cannot" ? cannotMessage(why, name)
    : check === "wrong" ? t`Incorrect password. Try again.`
    : check === "wait" && until === undefined ? t`Another check is going on. Try again in a moment.`
    : undefined;
  const note = isChecking ? (isSlow ? t`Still checking. This takes longer than usual.` : t`Checking…`)
    : error === undefined && check === "ready" && isCapsLockOn ? t`Caps Lock is on`
    : undefined;
  // Said beside whatever else there is to say: whoever does not have the keys is told so.
  const hint = hasKeys === false ? t`Click here to type your password.` : undefined;
  const description = isOwn ? askedOf(question, catalogued) : descriptionOf(question);
  const unseen = isOwn ? t`It never sees your password.` : undefined;
  const isClaimed = app !== undefined && app.sure !== "notKnown" && catalogued === undefined;
  // Nothing is said of a name until what is installed is read: it may have one.
  const claimed = !isClaimed || !isRead ? undefined
    : appName === undefined ? t`The app gives no name of its own.`
    : t`The app calls itself “${appName}”. Only the app says so.`;
  const id = isClaimed ? app.id : undefined;
  const more = moreAdministrators > 0 ? t`${plural(moreAdministrators, { one: "# more administrator", other: "# more administrators" })} can do this from their own account.` : undefined;
  const confirm = t`${select(what, { restart: "Restart", shutDown: "Shut Down", appData: "Show", reauthenticate: "Confirm", unlock: "Unlock", commandLine: "Allow", sshAgent: "Allow", else: "Confirm", other: "Forget" })}`;
  const fieldLabel = isOwn ? t`Your password` : t`Password for ${name}`;
  const layout = layouts ? names[layouts.on] : undefined;
  const marked = highlight === undefined ? undefined : calledName(administrators[Number(highlight)]!);
  // Nothing is heard of one until it is known whether it has the keys: a reader may break off what was said
  // for what comes right after, and the first words would be lost.
  const isKnown = hasKeys !== undefined;
  useHeard(...(isKnown ? [title, description, unseen, more] : []));
  // Where the keys are, in words.
  useHeard(
    !hasKeys ? undefined
    : menu !== undefined ? marked && (Number(highlight) === chosen ? asSelected(marked) : marked)
    : keys.stop === ADMINISTRATOR ? asMenu(t`Administrator: ${name}`)
    : keys.stop === CANCEL ? asButton(t`Cancel`)
    : keys.stop === CONFIRM ? asButton(confirm)
    : fieldLabel,
  );
  useHeard(isKnown ? error ?? note : undefined);
  useHeard(isKnown ? hint : undefined);
  useHeard(!isKnown || layout === undefined ? undefined : t`Keyboard Layout: ${layout}`);
  // An app's own words come last, after ours that say whose they are.
  useHeard(...(isKnown ? [claimed, id === undefined ? undefined : t`App ID: ${id}`] : []));

  return (
    <Layout role="none" testID={ROOM}>
      {/* Where the keys are not its own yet, only a press on the card gives them (questionDisplay.tsx). */}
      <Panel isWindowMaterial $pictured={isOverPicture} role="dialog" aria-label={title} testID="question-panel" takesPointer={isOwn}>
        <Words role="none">
          <Title>{title}</Title>
          <Clipped role="none">
            <Description testID="question-asks">{description}</Description>
          </Clipped>
          {unseen ? <Description>{unseen}</Description> : undefined}
          {claimed ? (
            <Clipped role="none" testID="question-claim">
              <Description testID="question-claimed">{claimed}</Description>
            </Clipped>
          ) : undefined}
          {id !== undefined ? <Id testID="question-app">{shortId(id)}</Id> : undefined}
        </Words>
        {isOwn ? undefined : <Who role="none">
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
        </Who>}
        {layouts ? (
          <Who role="none">
            <Name>{t`Keyboard Layout`}</Name>
            <Name testID="question-layout">{layout}</Name>
          </Who>
        ) : undefined}
        <Column role="none">
          <SecretField
            label={fieldLabel}
            placeholder={t`Password`}
            size="large"
            typed={typed}
            hasKeys={hasKeys === true && keys.stop === undefined}
            isInvalid={error !== undefined}
            error={error}
            isClosed={left !== undefined && typed === 0 && !isChecking}
            testID="question-field"
          />
          <Message role="group" aria-label={[note, hint].filter(said => said !== undefined).join(" ")} testID="question-message">
            {note ? <MessageText role="none">{note}</MessageText> : undefined}
            {hint ? <MessageText role="none">{hint}</MessageText> : undefined}
          </Message>
          {moreAdministrators > 0 && !isTooMany ? (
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
