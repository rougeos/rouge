// The inventory, image choices and links come from separate reads. A missed
// reading of one must not erase the other two or turn an unknown count into 0.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import {
  Button,
  environmentColorName,
  EnvironmentIcon,
  Section,
  SectionRow,
} from "@rouge-kit/components";
import { plural, t, Tr } from "@rouge-kit/intl";
import { cleaned, isolated } from "@rouge-kit/system";
import type {
  DevelopmentEnvironment,
  DevelopmentEnvironmentsService,
  EnvironmentLinksService,
} from "@rouge-kit/system/environments";
import { EnvironmentApps } from "./environmentApps.tsx";
import { EnvironmentColors } from "./environmentColors.tsx";
import { EnvironmentDialog } from "./environmentDialog.tsx";
import { EnvironmentFolders } from "./environmentFolders.tsx";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments } from "./useEnvironments.ts";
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
}

interface EnvironmentViewProps extends EnvironmentPageProps {
  /** The environment gone into; none: the list of them. */
  readonly selected: string | undefined;
  readonly onSelect: (id: string) => void;
  /** The name of the one gone into, for the window's header. */
  readonly onName: (name: string | undefined) => void;
}

//
// Style.
//

// The window's page holds the title and the scrolling content.

//
// Component.
//

export const EnvironmentPage: FC<EnvironmentViewProps> = (props) => {
  const { environmentsService, linksService, selected, onSelect, onName } = props;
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
  const projects = useProjectsFolder();
  const [editing, setEditing] = useState<{ readonly before: DevelopmentEnvironment | undefined }>();
  const editingNow = useRef(editing);
  useLayoutEffect(() => {
    editingNow.current = editing;
  }, [editing]);
  const item = environments.find((one) => one.id === selected);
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

  // A problem is said on the page where it happened.
  useLayoutEffect(() => {
    clearProblem();
  }, [selected]);
  useLayoutEffect(() => {
    onName(environmentName);
    return () => onName(undefined);
  }, [environmentName]);

  const edit = () => {
    clearProblem();
    setEditing({ before: item });
  };
  const save = async (name: string, image: string, folders: readonly string[]) => {
    if (!editing) {
      return;
    }
    const id = editing.before
      ? (await rename(editing.before, name)) && editing.before.id
      : await create(name, image, folders);
    // Hiding an in-flight request leaves the person on the page they chose.
    if (id && editingNow.current === editing) {
      setEditing(undefined);
      if (id !== selected) {
        onSelect(id);
      }
    }
  };

  return (
    <>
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
            <EnvironmentFolders
              key={item.id}
              folders={item.folders}
              isCreating={false}
              isDisabled={isBusy}
              testID={`${testID}-folders`}
              onChange={(folders) => setFolders(item, folders)}
            />
            {restartNeeded.includes(item.id) && (
              <Section>
                <SectionRow
                  label={t`Restart this environment to apply your folder changes.`}
                  isStatus
                />
              </Section>
            )}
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
                  detail={imageName(one)}
                  value={
                    hasCount
                      ? t`${plural(folders, { one: "# folder", other: "# folders" })}, ${plural(apps, { one: "# app", other: "# apps" })}`
                      : t`${plural(folders, { one: "# folder", other: "# folders" })}`
                  }
                  picture={<EnvironmentIcon color={one.color} size="medium" label={undefined} />}
                  testID={`${testID}-${one.id}`}
                  onPress={() => onSelect(one.id)}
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
          onCancel={() => setEditing(undefined)}
        />
      )}
    </>
  );
};
