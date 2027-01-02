// The inventory, image choices and links come from separate reads. A missed
// reading of one must not erase the other two or turn an unknown count into 0.
import { useState, type FC } from "react";
import {
  Button,
  Column,
  EnvironmentIcon,
  Row,
  Section,
  SectionRow,
} from "@rouge-kit/components";
import { plus } from "@rouge-kit/icons";
import { plural, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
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
import { EnvironmentEnd } from "./environmentEnd.tsx";
import { EnvironmentFolders } from "./environmentFolders.tsx";
import { EnvironmentRestart } from "./environmentRestart.tsx";
import { whatStops } from "./environmentWords.ts";
import { SettingsPage } from "./settingsPage.tsx";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments } from "./useEnvironments.ts";
import { useEnvironmentWork } from "./useEnvironmentWork.ts";
import { useProjectsFolder } from "./useProjectsFolder.ts";

//
// Props.
//

export interface EnvironmentPageProps {
  readonly environmentsService: Pick<
    DevelopmentEnvironmentsService,
    "create" | "rename" | "setColor" | "setFolders"
  >;
  readonly linksService: Pick<EnvironmentLinksService, "link" | "unlink">;
  /** The environment whose page is shown first. */
  readonly defaultSelected?: string;
}

//
// Style.
//

const List = tiwi(Column)`
  w-full
  gap-fields
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

//
// Component.
//

export const EnvironmentPage: FC<EnvironmentPageProps> = (props) => {
  const { environmentsService, linksService, defaultSelected } = props;
  const {
    environments,
    images,
    pastImages,
    status,
    imagesStatus,
    problem,
    refusedFolder,
    isSaving,
    restartNeeded,
    create,
    rename,
    setFolders,
    setColor,
    clearProblem,
    refresh,
  } = useEnvironments(environmentsService);
  const links = useEnvironmentLinks(linksService);
  const work = useEnvironmentWork();
  const projects = useProjectsFolder();
  const [{ selected: chosen, isRemoving, editing }, navigate] = useState<{
    readonly selected?: string;
    /** Its removal was asked for here: the list follows its page, which would be about nothing. */
    readonly isRemoving?: boolean;
    readonly editing?: { readonly before: DevelopmentEnvironment | undefined };
  }>({ selected: defaultSelected });
  const item = environments.find((one) => one.id === chosen);
  const selected = item || !isRemoving ? chosen : undefined;
  const itemWork = item && work.workOf(item.id);
  const ending = item && whatStops(item, links.apps);
  const environmentName = item && isolated(cleaned(item.name));
  const isBusy = isSaving || !!links.saving;
  const hasImages = imagesStatus === "ready" && images.some((image) => image.isDefault);
  const testID = "settings-environments";

  const imageName = (one: DevelopmentEnvironment) => {
    const image =
      [...images, ...pastImages].find((option) => option.image === one.image)?.name ?? one.image;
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
                      : problem
                        ? t`The change couldn’t be saved. Try again later.`
                        : undefined;

  const open = (id?: string) => {
    clearProblem();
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
              {item.setup.kind !== "ready" && work.download && (
                <EnvironmentDownload
                  name={environmentName}
                  setup={item.setup}
                  testID={`${testID}-download`}
                  onDownload={() => work.download?.(item.id)}
                />
              )}
              {imagesStatus !== "unsupported" && (
                <SectionRow label={t`Color`} >
                  <EnvironmentColors
                    value={item.color}
                    isDisabled={isBusy || imagesStatus !== "ready"}
                    testID={`${testID}-color`}
                    onChange={(color) => setColor(item, color)}
                  />
                </SectionRow>
              )}
            </Section>
            <EnvironmentFolders
              key={item.id}
              folders={item.folders}
              isDisabled={isBusy}
              testID={`${testID}-folders`}
              onChange={(folders) => setFolders(item, folders)}
            >
              {restartNeeded.includes(item.id) && (
                <EnvironmentRestart
                  name={environmentName}
                  hasFolders={item.folders.length > 0}
                  work={itemWork}
                  ending={ending}
                  testID={`${testID}-restart`}
                  onRestart={work.restart && (() => work.restart?.(item.id))}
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
            {work.remove && (
              <EnvironmentEnd
                key={`${item.id}-end`}
                name={environmentName}
                hasFolders={item.folders.length > 0}
                work={itemWork}
                ending={ending}
                testID={testID}
                onRebuild={
                  work.rebuild && item.setup.kind === "ready" && work.canRebuild(item.id)
                    ? () => work.rebuild?.(item.id)
                    : undefined
                }
                onCancelRebuild={work.cancelRebuild && (() => work.cancelRebuild?.(item.id))}
                onRemove={() => {
                  navigate((current) => ({ ...current, isRemoving: true }));
                  work.remove?.(item.id);
                }}
              />
            )}
          </>
        ) : selected ? (
          <Section>
            <SectionRow label={t`This environment is no longer available.`} isStatus />
          </Section>
        ) : (
          <List role="none">
            <Section>
              {environments.length === 0 && (
                <SectionRow
                  label={t`Terminal needs an environment to open in.`}
                  testID={`${testID}-none`}
                />
              )}
              {environments.map((one) => {
                const folders = one.folders.length;
                const atWork = work.workOf(one.id);
                const doing = atWork?.kind;
                const hasFailed = one.setup.kind === "failed" || doing === "rebuildFailed";
                return (
                  <SectionRow
                    key={one.id}
                    label={isolated(cleaned(one.name))}
                    detail={
                      doing === "removing"
                        ? t`Removing…`
                        : doing === "restarting"
                          ? t`Restarting…`
                          : atWork?.kind === "rebuilding"
                            ? atWork.isWaitingForNetwork
                              ? t`Waiting for the network…`
                              : t`Rebuilding…`
                            : doing === "rebuildFailed"
                              ? t`Couldn’t rebuild`
                              : one.setup.kind === "fetching"
                                ? one.setup.isWaitingForNetwork
                                  ? t`Waiting for the network…`
                                  : t`Downloading…`
                                : one.setup.kind === "failed"
                                  ? t`Download failed`
                                  : restartNeeded.includes(one.id)
                                    ? t`Restart needed`
                                    : imageName(one)
                    }
                    isWarning={hasFailed}
                    value={
                      folders === 0
                        ? t`No folders`
                        : t`${plural(folders, { one: "# folder", other: "# folders" })}`
                    }
                    picture={<EnvironmentIcon color={one.color} size="medium" label={undefined} />}
                    testID={`${testID}-${one.id}`}
                    onPress={() => open(one.id)}
                  />
                );
              })}
              {imageProblem && (
                <SectionRow label={imageProblem} isStatus testID={`${testID}-images-status`}>
                  {imagesStatus !== "loading" && (
                    <Button isDisabled={isBusy} onPress={refresh}>
                      <Tr>Check Again</Tr>
                    </Button>
                  )}
                </SectionRow>
              )}
            </Section>
            <Actions role="none">
              <Button
                icon={plus}
                testID={`${testID}-new`}
                isDisabled={isBusy || !hasImages || projects.isPending}
                onPress={edit}
              >
                <Tr>Add Environment…</Tr>
              </Button>
            </Actions>
          </List>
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
