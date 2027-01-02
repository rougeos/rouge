import { useContext, useLayoutEffect, useMemo, useRef, type FC, type ReactNode } from "react";
import type { SidebarAction, SidebarSection } from "@rouge-kit/components";
import { eject, hardDrive, lock, type Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale } from "@rouge-kit/intl";
import type { Disks } from "@rouge-kit/system/disks";
import { DiskProblemDialog } from "./diskProblemDialog.tsx";
import { FilesBrowser } from "./filesBrowser.tsx";
import { placesOf } from "./places.ts";
import { useDockFolders } from "./useDockFolders.ts";
import { useExternalDisks, type ExternalDisk, type VolumeLocation } from "./useExternalDisks.ts";
import type { VolumeFolders } from "./folderCache.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import type { VisitHandler } from "./useNavigation.ts";
import { useSidebar } from "./useSidebar.ts";
import { useStandardFolders } from "./useStandardFolders.ts";
import { useTrashPlace } from "./useTrashPlace.ts";
import { useTrashRemoval } from "./useTrashRemoval.ts";

//
// Types.
//

export interface VolumeRequest {
  readonly location: VolumeLocation;
  readonly name: string;
  readonly folders: VolumeFolders;
}

/** T2985, a design preview. The account folder above Files: paths then count from it, so the empty
 *  path is Home. The real build has no such window yet. */
export interface AccountPlaces {
  readonly filesPath: string;
  readonly appsPath: string;
  /** The sign of Files in the sidebar, while it is being chosen. */
  readonly filesIcon?: IconData;
  readonly isReadOnly: (path: string) => boolean;
}

//
// Constants.
//

function ejectLabel(drive: ExternalDisk) {
  return drive.number === undefined ? t`Eject “${drive.name}”` : t`Eject Disk ${drive.number}`;
}

//
// Props.
//

export interface FilesProps {
  readonly isAppWindow?: boolean;
  readonly initialColumn?: "modified" | "size";
  readonly size?: readonly [number, number];
  readonly disks?: Disks;
  readonly initialVolume?: VolumeLocation;
  readonly testID: string;
  readonly account?: AccountPlaces;
  /** A preview's stand-in for the desktop's menu bar, drawn over the window. */
  readonly menuBar?: ReactNode;
  readonly onNewWindow?: (location?: VolumeRequest) => void;
  readonly onVisit?: VisitHandler;
  readonly onSearch?: () => void;
}

//
// Style.
//

// Each browser inherits the active root and draws the same window frame.

//
// Component.
//

export const Files: FC<FilesProps> = props => {
  const { isAppWindow, initialColumn, size, disks, initialVolume, testID, account, menuBar, onNewWindow, onVisit, onSearch } = props;
  const filesPath = account?.filesPath ?? "";
  const sidebar = useSidebar();
  const sidebarFocus = useRef(false);
  const home = useContext(FolderCacheContext);
  const { language } = useLocale();
  const { destinations, hints } = useStandardFolders();
  const { snapshot } = useFolder(filesPath, hints);
  const { action } = useDockFolders();
  const hasTrash = useTrashPlace();
  const removal = useTrashRemoval();
  const external = useExternalDisks(!sidebar.isCollapsed, disks, initialVolume);
  const locations = external?.disks;
  const active = external?.active;

  // A desktop reveal always names something in the Files folder. Let its original
  // browser handle it, even if a disk request is still pending.
  const lastVisit = useRef(onVisit);
  useLayoutEffect(() => {
    if (onVisit && onVisit !== lastVisit.current) external?.leave();
    lastVisit.current = onVisit;
  }, [onVisit]);

  // The dock's menu acts on a place that is a folder at the top of Files.
  const favorites = useMemo(() => new Map(snapshot?.entries
    .filter(entry => entry.kind === "directory" && destinations.some(place => place.path === entry.name))
    .map(entry => [entry.name, entry])), [snapshot, destinations]);
  const { sections, targets, actions } = useMemo(() => {
    const sections: SidebarSection[] = [{
      id: "favorites", title: t`Favorites`,
      items: placesOf(destinations).map(({ kind, path, label, icon }) => {
        const id = !account ? path : kind === "files" ? filesPath : `${filesPath}/${path}`;
        return { id, label, icon: kind === "files" && account?.filesIcon || icon, actions: [] };
      }),
    }];
    const targets = new Map<string, ExternalDisk>();
    const actions: SidebarAction[] = [];
    if (locations?.some(drive => drive.volumes.length)) {
      sections.push({
        id: "external", title: t`External Disks`,
        items: locations.flatMap(drive => {
          const isClosing = drive.status === "ejecting";
          return drive.volumes.map(part => {
            const id = `disk-${part.id}`;
            targets.set(id, drive);
            return {
              id, label: part.name, icon: part.isReadOnly ? lock : hardDrive,
              // Only drives of the same name need telling apart.
              badge: drive.number === undefined ? undefined : t.string`Disk ${drive.number}`,
              isOpenable: isClosing || !part.isDisabled && !part.isOpening,
              actions: part.isOpening ? [] : ["eject"],
              busyAction: isClosing ? "eject" : undefined,
            };
          });
        }),
      });
      actions.push({
        id: "eject", icon: eject,
        label: item => {
          const drive = targets.get(item.id);
          return drive ? ejectLabel(drive) : t`Eject Disk`;
        },
      });
    }
    return { sections, targets, actions };
  }, [destinations, locations, language, account, filesPath]);

  const selected = active && `disk-${active.volume}`;
  const drive = selected ? targets.get(selected) : undefined;
  const volume = drive?.volumes.find(part => part.id === active?.volume);
  const root = active?.folders ?? home;
  const opening = root && "volumeOpening" in root ? root.volumeOpening : undefined;
  const problem = external?.problem;
  const troubled = problem && locations?.find(disk => disk.id === problem.id || disk.volumes.some(part => part.id === problem.id));

  return (
    <FolderCacheContext value={root}>
      <FilesBrowser
        key={active ? `volume-${active.volume}-${opening}` : "home"}
        isAppWindow={isAppWindow}
        initialColumn={initialColumn}
        size={size}
        sections={sections}
        favorites={favorites}
        homeListing={snapshot}
        hasTrash={hasTrash}
        removal={removal}
        dockAction={action}
        actions={actions}
        sidebarWidth={sidebar.width}
        sidebarFocus={sidebarFocus}
        isSidebarCollapsed={sidebar.isCollapsed}
        openingVolume={external?.opening}
        volume={volume}
        initialPath={active?.initial?.path}
        ejectLabel={drive && drive.status !== "ejecting" ? ejectLabel(drive) : undefined}
        testID={testID}
        account={account}
        menuBar={menuBar}
        onNewWindow={onNewWindow && (path => onNewWindow(active?.initial && volume
          ? { location: { ...active.initial, path }, folders: active.folders, name: volume.name }
          : undefined))}
        onVisit={active ? undefined : onVisit}
        onSearch={onSearch}
        onResizeSidebar={sidebar.resize}
        onCollapseSidebar={sidebar.setCollapsed}
        onOpenVolume={external?.open}
        onLeaveVolume={external?.leave}
        onEject={id => {
          const target = targets.get(id);
          if (target && target.status !== "ejecting") external?.eject(target.id);
        }}
      >
        {external && problem && troubled ? (
          <DiskProblemDialog
            disk={troubled}
            kind={problem.kind}
            testID={`${testID}-disk-problem`}
            onTryAgain={external.retryProblem}
            onCancel={external.dismissProblem}
          />
        ) : undefined}
      </FilesBrowser>
    </FolderCacheContext>
  );
};
