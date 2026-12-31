// A disk that cannot be ejected yet (T111; D88, D456): the desktop says who is using it, and offers to
// ask this person's apps to quit. Nothing is ended by force, and nothing is offered against another
// person's apps. It is the library's Dialog, so Cancel and Escape send no eject.
import type { FC } from "react";
import { Column, Dialog, Section } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { DiskHolderRow } from "./diskHolderRow.tsx";
import { isListed as isListedOf, type DiskApp, type DiskUsers } from "./diskHolders.ts";

//
// Props.
//

interface DiskQuestionDialogProps {
  /** The disk's name, as a sentence has it. */
  readonly disk: Text;
  readonly users: DiskUsers;
  /** How many of the apps have a window: those can be asked to quit. */
  readonly openCount: number;
  /** The apps were asked to quit, or their windows have gone, and the disk is still held. */
  readonly isStillOpen: boolean;
  /** Nothing holds it any more: a press ejects it. */
  readonly hasLetGo: boolean;
  readonly onShow: (app: DiskApp) => void;
  readonly onQuitAndEject: () => void;
  readonly onTryAgain: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Lists = tiwi(Column)`
  gap-3
`;

const More = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const DiskQuestionDialog: FC<DiskQuestionDialogProps> = props => {
  const { disk, users, openCount, isStillOpen, hasLetGo, onShow, onQuitAndEject, onTryAgain, onCancel } = props;
  const { apps, programs, hasEnvironment, hasMore, people } = users;
  const others = programs.length + (hasEnvironment ? 1 : 0);
  const isOneApp = apps.length === 1 && others === 0;
  // Ending our own apps would not free a disk that another person holds.
  const canQuit = !isStillOpen && openCount > 0 && people.length === 0;
  const app = apps[0]?.name ?? "";
  const person = people[0] ?? "";
  const program = programs[0] ?? "";
  // One holder is said in the sentence. More than one stand in a list under it.
  const isListed = isListedOf(users);

  let description: Text;
  // "Still" is said of apps that were asked to quit: what else holds it is named as it is.
  if (hasLetGo) {
    description = t`Nothing is using “${disk}” any more.`;
  } else if (isStillOpen && isOneApp && !isListed) {
    description = t`“${disk}” can’t be ejected yet. ${app} is still open.`;
  } else if (isStillOpen && apps.length > 0) {
    description = t`“${disk}” can’t be ejected yet. It is still in use.`;
  } else if (isListed) {
    description = t`“${disk}” can’t be ejected yet. It is in use by:`;
  } else if (people.length > 0) {
    description = t`“${disk}” can’t be ejected yet. ${person} is using it.`;
  } else if (apps.length > 0) {
    description = t`“${disk}” can’t be ejected yet. ${app} is using it.`;
  } else if (programs.length > 0) {
    description = t`“${disk}” can’t be ejected yet. A program that calls itself “${program}” is using it.`;
  } else if (hasEnvironment) {
    description = t`“${disk}” can’t be ejected yet. A development environment is using it.`;
  } else {
    description = t`“${disk}” can’t be ejected yet. Something is using it, and it can’t be told what. Close what may be using it, then try again.`;
  }

  let confirmLabel: Text = hasLetGo ? t`Eject` : t`Try Again`;
  if (canQuit && isOneApp) {
    confirmLabel = t`Quit and Eject`;
  } else if (canQuit) {
    confirmLabel = others === 0 && openCount === apps.length ? t`Quit All and Eject` : t`Quit Apps and Eject`;
  }

  return (
    <Dialog
      title={t`Disk Not Ejected`}
      description={description}
      confirmLabel={confirmLabel}
      cancelLabel={hasLetGo ? t`Not Now` : undefined}
      alternate={isOneApp && !isListed ? { label: t`Show ${app}`, onPress: () => onShow(apps[0]!) } : undefined}
      testID="disk-question"
      onConfirm={canQuit ? onQuitAndEject : onTryAgain}
      onCancel={onCancel}
    >
      {isListed || hasMore ? (
        <Lists role="none">
          {isListed ? (
            <Section>
              {people.map(name => <DiskHolderRow key={`person-${name}`} kind="person" name={name} />)}
              {apps.map(holder => <DiskHolderRow key={holder.id} kind="app" name={holder.name} icon={holder.icon} onShow={() => onShow(holder)} />)}
              {programs.map(name => <DiskHolderRow key={`program-${name}`} kind="program" name={name} />)}
              {hasEnvironment ? <DiskHolderRow kind="environment" name={undefined} /> : undefined}
            </Section>
          ) : undefined}
          {hasMore ? <More testID="disk-question-more">{t`There may be more than what is shown here.`}</More> : undefined}
        </Lists>
      ) : undefined}
    </Dialog>
  );
};
