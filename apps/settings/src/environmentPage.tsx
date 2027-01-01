// The inventory, image choices and links come from separate reads. A missed
// reading of one must not erase the other two or turn an unknown count into 0.
import { useState, type FC } from "react";
import {
  Button,
  environmentColorName,
  EnvironmentIcon,
  Section,
  SectionRow,
} from "@rouge-kit/components";
import { plural, t, Tr } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import { cleaned, isolated } from "@rouge-kit/system";
import type {
  DevelopmentEnvironment,
  DevelopmentEnvironmentsService,
  EnvironmentLinksService,
} from "@rouge-kit/system/environments";
import { EnvironmentApps } from "./environmentApps.tsx";
import { EnvironmentColors } from "./environmentColors.tsx";
import { EnvironmentDialog } from "./environmentDialog.tsx";
import { EnvironmentDownload } from "./environmentDownload.tsx";
import { EnvironmentFolders } from "./environmentFolders.tsx";
import { EnvironmentStopDialog } from "./environmentStopDialog.tsx";
import { EnvironmentStopRow } from "./environmentStopRow.tsx";
import { endsSomething, whatStops } from "./environmentStop.ts";
import { setupSummary } from "./environmentSetup.ts";
import { SettingsPage } from "./settingsPage.tsx";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments } from "./useEnvironments.ts";
import { useProjectsFolder } from "./useProjectsFolder.ts";

//
// Props.
//

export interface EnvironmentPageProps {
  readonly environmentsService: Pick<
    DevelopmentEnvironmentsService,
    "create" | "rename" | "setColor" | "setFolders" | "fetch" | "stop"
  >;
  readonly linksService: Pick<EnvironmentLinksService, "link" | "unlink">;
}

interface EnvironmentPageViewProps extends EnvironmentPageProps {
  /** The environment whose page is shown first. */
  readonly defaultSelected?: string;
  /** The question before stopping that environment is open. */
  readonly isInitiallyAsking?: boolean;
}

//
// Style.
//

// Share the title and scrolling content with the other pages of Settings.

//
// Component.
//

export const EnvironmentPage: FC<EnvironmentPageViewProps> = (props) => {
  const { environmentsService, linksService, defaultSelected, isInitiallyAsking } = props;
  const {
    environments,
    images,
    status,
    imagesStatus,
    problem,
    refusedFolder,
    isSaving,
    stopRequest,
    create,
    rename,
    setFolders,
    setColor,
    stop,
    clearProblem,
    refresh,
    download,
  } = useEnvironments(environmentsService);
  const links = useEnvironmentLinks(linksService);
  const projects = useProjectsFolder();
  const [{ selected, editing }, navigate] = useState<{
    readonly selected?: string;
    readonly editing?: { readonly before: DevelopmentEnvironment | undefined };
  }>({ selected: defaultSelected });
  const [isAsking, setAsking] = useState(!!isInitiallyAsking);
  const item = environments.find((one) => one.id === selected);
  const environmentName = item && isolated(cleaned(item.name));
  const isBusy = isSaving || !!links.saving;
  const stopState = item && stopRequest?.environment === item.id ? stopRequest.state : undefined;
  const ending = item && whatStops(item, links.status, links.apps);
  const hasImages = imagesStatus === "ready" && images.some((image) => image.isDefault);
  const testID = "settings-environments";

  const imageName = (one: DevelopmentEnvironment) => {
    const image = images.find((option) => option.image === one.image)?.name ?? one.image;
    return image && isolated(cleaned(image));
  };
  const unavailable =
    status === "refused"
      ? t`You don’t have permission to view environments.`
      : status === "failed"
        ? t`Your environments couldn’t be read.`
        : status === "unavailable"
          ? t`Environments are unavailable.`
          : undefined;
  const imageProblem =
    imagesStatus === "refused"
      ? t`You don’t have permission to view base images.`
      : imagesStatus === "unsupported"
        ? t`Update the system to choose a base image.`
        : imagesStatus === "loading"
          ? t`Checking base images…`
          : !hasImages
            ? t`Base images are unavailable.`
            : undefined;
  const linkProblem =
    links.status === "refused"
      ? t`You don’t have permission to view app links.`
      : links.status === "unsupported"
        ? t`Update the system to choose which apps can run commands.`
        : links.status === "unavailable"
          ? t`App links are unavailable.`
          : links.status === "failed"
            ? t`App links couldn’t be read.`
            : links.status === "loading"
              ? t`Checking apps…`
              : undefined;
  const folder = refusedFolder && isolated(cleaned(refusedFolder));
  const warning =
    problem === "changed"
      ? t`This environment changed. Check its details and try again.`
      : problem === "notKnown"
        ? t`The computer couldn’t confirm the change. Check your environments before trying again.`
        : problem === "folder" && folder
          ? t`This environment can’t use ${folder}. Choose another folder.`
          : problem === "folder"
            ? t`One of these folders can’t be used. Choose another folder.`
            : problem === "name"
              ? t`Choose another name for this environment.`
              : problem === "noEnvironment"
                ? t`This environment is no longer available.`
                : problem === "image"
                  ? t`This base image is no longer available.`
                  : problem === "notAllowed"
                    ? t`You don’t have permission to change environments.`
                    : problem === "unsupported"
                      ? t`Update the system to make this change.`
                      : problem === "download"
                        ? t`The download couldn’t be started. Try again later.`
                      : problem
                        ? t`The change couldn’t be saved. Try again later.`
                        : undefined;

  const open = (id?: string) => {
    clearProblem();
    setAsking(false);
    navigate({ selected: id });
  };
  const edit = () => {
    clearProblem();
    navigate({ selected, editing: { before: item } });
  };
  const save = async (name: string, image: string, folders: readonly string[]) => {
    if (!editing) {
      return;
    }
    const id = editing.before
      ? (await rename(editing.before, name)) && editing.before.id
      : await create(name, image, folders);
    if (id) {
      // Hiding an in-flight request leaves the person on the page they chose.
      navigate((current) => (current.editing === editing ? { selected: id } : current));
    }
  };

  return (
    <>
      <SettingsPage
        key={selected ?? "list"}
        title={environmentName ?? t`Environments`}
        onBack={selected ? () => open() : undefined}
      >
        {warning && !editing && (
          <Section>
            <SectionRow label={warning} isStatus testID={`${testID}-problem`}>
              <Button
                isDisabled={isBusy}
                onPress={() => {
                  clearProblem();
                  refresh();
                }}
              >
                <Tr>Check Again</Tr>
              </Button>
            </SectionRow>
          </Section>
        )}
        {status !== "ready" ? (
          <Section>
            <SectionRow
              label={unavailable ?? t`Checking environments…`}
              isStatus
              testID={`${testID}-status`}
            >
              {unavailable && (
                <Button isDisabled={isBusy} onPress={refresh}>
                  <Tr>Check Again</Tr>
                </Button>
              )}
            </SectionRow>
          </Section>
        ) : item && environmentName ? (
          <>
            <Section>
              <SectionRow
                label={environmentName}
                detail={imageName(item)}
                picture={<EnvironmentIcon color={item.color} size="medium" label={undefined} />}
              >
                <Button
                  isDisabled={isBusy}
                  label={t`Rename ${environmentName}`}
                  testID={`${testID}-rename`}
                  onPress={edit}
                >
                  <Tr>Rename…</Tr>
                </Button>
              </SectionRow>
              {imagesStatus !== "unsupported" && (
                <SectionRow label={t`Color`} detail={environmentColorName(item.color)} isStatus>
                  <EnvironmentColors
                    value={item.color}
                    isDisabled={isBusy || imagesStatus !== "ready"}
                    testID={`${testID}-color`}
                    onChange={(color) => setColor(item, color)}
                  />
                </SectionRow>
              )}
            </Section>
            <EnvironmentDownload
              name={environmentName}
              setup={item.setup}
              isDisabled={isBusy}
              testID={testID}
              onDownload={() => download(item.id)}
            />
            <EnvironmentFolders
              key={item.id}
              folders={item.folders}
              isCreating={false}
              isDisabled={isBusy}
              testID={`${testID}-folders`}
              onChange={(folders) => setFolders(item, folders)}
            >
              {ending && (item.isRestartNeeded || stopState === "stopping" || stopState === "stopped") && (
                <EnvironmentStopRow
                  name={environmentName}
                  state={stopState}
                  isAsked={endsSomething(ending)}
                  isDisabled={isBusy}
                  testID={`${testID}-stop`}
                  onStop={() => (endsSomething(ending) ? setAsking(true) : stop(item.id))}
                />
              )}
            </EnvironmentFolders>
            {links.status === "ready" && (
              <EnvironmentApps
                environment={item}
                environments={links.environments}
                apps={links.apps}
                saving={links.saving}
                problem={links.problem}
                isDisabled={isSaving}
                testID={testID}
                onChangeLink={links.changeLink}
              />
            )}
          </>
        ) : selected ? (
          <Section>
            <SectionRow label={t`This environment is no longer available.`} isStatus />
          </Section>
        ) : (
          <Section>
            <SectionRow
              label={t`Add an Environment`}
              detail={imageProblem}
              isStatus={!!imageProblem}
            >
              <Button
                label={t`Add an Environment`}
                testID={`${testID}-new`}
                isDisabled={isBusy || !hasImages || projects.isPending}
                onPress={edit}
              >
                <Tr>Add…</Tr>
              </Button>
            </SectionRow>
            {!hasImages && imagesStatus !== "loading" && (
              <SectionRow label={t`Base Images`}>
                <Button isDisabled={isBusy} onPress={refresh}>
                  <Tr>Check Again</Tr>
                </Button>
              </SectionRow>
            )}
            {environments.map((one) => {
              const folders = one.folders.length;
              const apps = links.apps.filter((app) => app.linked.includes(one.id)).length;
              const hasCount =
                links.status === "ready" && links.environments.some((link) => link.id === one.id);
              return (
                <SectionRow
                  key={one.id}
                  label={isolated(cleaned(one.name))}
                  detail={
                    setupSummary(one.setup) ??
                    (one.isRestartNeeded ? t`Folder changes not applied` : imageName(one))
                  }
                  isWarning={one.setup.kind === "failed"}
                  value={
                    hasCount
                      ? t`${plural(folders, { one: "# folder", other: "# folders" })}, ${plural(apps, { one: "# app", other: "# apps" })}`
                      : t`${plural(folders, { one: "# folder", other: "# folders" })}`
                  }
                  picture={<EnvironmentIcon color={one.color} size="medium" label={undefined} />}
                  testID={`${testID}-${one.id}`}
                  onPress={() => open(one.id)}
                />
              );
            })}
          </Section>
        )}
        {status === "ready" && linkProblem && (
          <Section title={t`Apps`}>
            <SectionRow label={linkProblem} isStatus testID={`${testID}-apps-status`}>
              {links.status !== "loading" && (
                <Button isDisabled={isBusy} onPress={links.refresh}>
                  <Tr>Check Again</Tr>
                </Button>
              )}
            </SectionRow>
          </Section>
        )}
      </SettingsPage>
      {isAsking && item?.isRestartNeeded && environmentName && ending && endsSomething(ending) && (
        <EnvironmentStopDialog
          name={environmentName}
          ending={ending}
          testID={`${testID}-stop`}
          onConfirm={() => {
            if (!mayConfirm()) {
              return;
            }
            setAsking(false);
            stop(item.id);
          }}
          onCancel={() => setAsking(false)}
        />
      )}
      {editing && (
        <EnvironmentDialog
          environment={editing.before}
          environments={environments}
          images={images}
          projects={projects.path}
          problem={warning ?? unavailable}
          isSaving={isSaving}
          testID={testID}
          isAvailable={
            status === "ready" && problem !== "notKnown" && problem !== "changed" && !links.saving
          }
          onSave={save}
          onCancel={() => navigate({ selected })}
        />
      )}
    </>
  );
};
