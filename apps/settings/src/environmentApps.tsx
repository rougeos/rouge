// Commands run in the first environment linked to the app (T2726, D457).
import { useEffect, useState, type FC } from "react";
import { Dialog, Section, SectionRow, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import type { DevelopmentEnvironment } from "@rouge-kit/system/environments";
import type { EnvironmentLinksController } from "./useEnvironmentLinks.ts";
import { useSettingsDialog } from "./useSettingsDialog.ts";

//
// Types.
//

interface Choice {
  readonly environmentId: string;
  readonly app: EnvironmentLinksController["apps"][number];
  readonly shouldLink: boolean;
  readonly changeLink: EnvironmentLinksController["changeLink"];
}

//
// Props.
//

interface EnvironmentAppsProps {
  readonly environment: DevelopmentEnvironment;
  readonly environments: EnvironmentLinksController["environments"];
  readonly apps: EnvironmentLinksController["apps"];
  readonly saving: EnvironmentLinksController["saving"];
  readonly problem: EnvironmentLinksController["problem"];
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onChangeLink: EnvironmentLinksController["changeLink"];
}

//
// Style.
//

// Use the same rows and switches as App Permissions.

//
// Component.
//

export const EnvironmentApps: FC<EnvironmentAppsProps> = (props) => {
  const { environment, environments, apps, saving, problem, isDisabled, testID, onChangeLink } =
    props;
  const [choice, setChoice] = useState<Choice>();
  const environmentName = environments.find((item) => item.id === environment.id)?.name;
  const canChange = !isDisabled && !saving && environmentName !== undefined;
  const app = apps.find((item) => item.id === choice?.app.id);
  const appName = app?.name;
  const remaining = app?.linked.find((id) => id !== environment.id);
  const nextName = environments.find((item) => item.id === remaining)?.name;

  // Each reading has its own change handler. A reinstall can keep the same app id.
  const canConfirm =
    canChange &&
    choice?.environmentId === environment.id &&
    choice.changeLink === onChangeLink &&
    app !== undefined &&
    app.name === choice.app.name &&
    app.linked === choice.app.linked &&
    choice.shouldLink !== app.linked.includes(environment.id) &&
    (remaining === undefined || nextName !== undefined);
  useEffect(() => {
    if (choice && !canConfirm) {
      setChoice(undefined);
    }
  }, [choice, canConfirm]);

  const note =
    problem === "changed"
      ? t`The app or its links changed. Check the current setting and try again.`
      : problem === "notKnown"
        ? t`The computer couldn’t confirm your change. Check the app’s switch before trying again.`
        : problem === "notInstalled"
          ? t`The app is no longer installed.`
          : problem === "noEnvironment"
            ? t`This environment is no longer available.`
            : problem === "notInDevMode"
              ? t`Developer Mode is off.`
              : problem === "notAllowed"
                ? t`You don’t have permission to change app links.`
                : problem
                  ? t`The app’s links couldn’t be changed. Try again later.`
                  : undefined;

  useSettingsDialog(!!(canConfirm && appName));
  return (
    <>
      <Section title={t`Apps`} note={note} isStatus testID={`${testID}-apps`}>
        {apps.length === 0 && (
          <SectionRow
            label={t`No installed apps ask to run commands in an environment.`}
            testID={`${testID}-apps-empty`}
          />
        )}
        {apps.map((editor) => {
          const isSaving = saving?.appId === editor.id && saving.environmentId === environment.id;
          return (
            <SectionRow
              key={editor.id}
              label={editor.name}
              detail={isSaving ? t`Saving…` : undefined}
              isLabelOfControl
              isStatus={isSaving}
            >
              <Switch
                label={editor.name}
                isChecked={editor.linked.includes(environment.id)}
                isDisabled={!canChange}
                testID={`${testID}-${editor.id}`}
                onChange={(shouldLink) =>
                  setChoice({
                    environmentId: environment.id,
                    app: editor,
                    shouldLink,
                    changeLink: onChangeLink,
                  })
                }
              />
            </SectionRow>
          );
        })}
      </Section>
      {canConfirm && appName && (
        <Dialog
          title={choice.shouldLink ? t`Link App?` : t`Unlink App?`}
          description={
            choice.shouldLink
              ? nextName
                ? t`${appName} can read and change everything in ${environmentName}, including what you type in its terminals. Commands still run in ${nextName}. Reopen ${appName} to use the folders.`
                : t`${appName} can read and change everything in ${environmentName}, including what you type in its terminals. Commands will run there. Reopen ${appName} to use the folders.`
              : app.linked[0] === environment.id && nextName
                ? t`${appName}’s commands in ${environmentName} will stop. New commands will run in ${nextName}. ${appName} can still use the folders in ${environmentName} until it quits.`
                : nextName
                  ? t`${appName} will stay linked to ${nextName}. Any commands it’s running in ${environmentName} will stop. It can still use the folders in ${environmentName} until it quits.`
                  : t`${appName}’s commands in ${environmentName} will stop. ${appName} can still use the folders in ${environmentName} until it quits.`
          }
          confirmLabel={choice.shouldLink ? t`Link` : t`Unlink`}
          isDestructive={!choice.shouldLink}
          testID={`${testID}-confirm`}
          onConfirm={() => {
            if (!mayConfirm()) {
              return;
            }
            onChangeLink(app.id, environment.id, choice.shouldLink);
            setChoice(undefined);
          }}
          onCancel={() => setChoice(undefined)}
        />
      )}
    </>
  );
};
