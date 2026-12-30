import { useContext, useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import type { SidebarAction, SidebarSection } from "@rouge-kit/components";
import { download, eject, fileText, hardDrive, house, lock, monitor } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { Disks } from "@rouge-kit/system/disks";
import { FilesBrowser } from "./filesBrowser.tsx";
import { useExternalDisks, type ExternalDisk, type VolumeLocation } from "./useExternalDisks.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import type { VisitHandler } from "./useNavigation.ts";
import { useSidebar } from "./useSidebar.ts";

//
// Constants.
//

const FAVORITES = new Map([
  ["Desktop", monitor],
  ["Documents", fileText],
  ["Downloads", download],
]);
const FAVORITE_NAMES = Array.from(FAVORITES.keys());

function ejectLabel(drive: ExternalDisk) {
  return drive.number === undefined ? t`Eject “${drive.name}”` : t`Eject Disk ${drive.number}`;
}

//
// Props.
//

export interface FilesProps {
  readonly isAppWindow?: boolean;
  readonly isActive?: boolean;
  readonly initialColumn?: "modified" | "size";
  readonly size?: readonly [number, number];
  readonly disks?: Disks;
  readonly initialVolume?: VolumeLocation;
  readonly testID: string;
  readonly onNewWindow?: (location?: VolumeLocation) => void;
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
  const { isAppWindow, isActive, initialColumn, size, disks, initialVolume, testID, onNewWindow, onVisit, onSearch } = props;
  const sidebar = useSidebar();
  const [hasResized, setResized] = useState(false);
  const sidebarFocus = useRef(false);
  const home = useContext(FolderCacheContext);
  const { snapshot } = useFolder("", FAVORITE_NAMES);
  const external = useExternalDisks(!sidebar.isCollapsed, disks, initialVolume);
  const locations = external?.disks;
  const active = external?.active;
  const problem = external?.problem;

  // A desktop reveal always names something in Home. Let its original
  // browser handle it, even if a disk request is still pending.
  const lastVisit = useRef(onVisit);
  useLayoutEffect(() => {
    if (onVisit && onVisit !== lastVisit.current) external?.leave();
    lastVisit.current = onVisit;
  }, [onVisit]);

  const { sections, targets, actions } = useMemo(() => {
    const folders = new Set(snapshot?.entries.filter(entry => entry.kind === "directory").map(entry => entry.name));
    const sections: SidebarSection[] = [{
      id: "favorites", title: t`Favorites`, items: [
        { id: "/", label: t`Home`, icon: house, actions: [] },
        ...Array.from(FAVORITES).filter(([key]) => folders.has(key)).map(([key, icon]) => ({ id: key, label: key, icon, actions: [] })),
      ],
    }];
    const targets = new Map<string, ExternalDisk>();
    const actions: SidebarAction[] = [];
    if (locations?.some(drive => drive.volumes.length)) {
      const names = new Set<string>();
      const repeated = new Set<string>();
      for (const drive of locations) {
        for (const part of drive.volumes) {
          if (names.has(part.name)) repeated.add(part.name);
          names.add(part.name);
        }
      }
      sections.push({
        id: "external", title: t`External Disks`,
        items: locations.flatMap(drive => {
          const isClosing = drive.status === "ejecting";
          const device = drive.number === undefined ? drive.name : t.string`Disk ${drive.number}`;
          const issue = problem?.id === drive.id ? problem.kind : undefined;
          return drive.volumes.map(part => {
            const id = `disk-${part.id}`;
            targets.set(id, drive);
            const status = isClosing ? t.string`Ejecting…`
              : part.isOpening ? t.string`Opening…`
              : problem?.kind === "open" && problem.id === part.id ? t.string`Couldn’t open`
              : issue === "busy" ? t.string`Try again later`
              : issue === "unknown" ? t.string`Check before unplugging`
              : issue === "write" || issue === "eject" ? t.string`Couldn’t eject`
              : part.unavailable === "locked" ? t.string`Locked`
              : part.unavailable === "unreadable" ? t.string`Can’t read volume`
              : drive.status === "unused" ? t.string`Safe to unplug`
              : part.isDisabled ? t.string`Unavailable`
              : drive.status === "unknown" ? t.string`Eject before unplugging`
              : t.string`In use`;
            const badge = drive.volumes.length > 1 || repeated.has(part.name) ? t.string`${device} · ${status}` : status;
            return {
              id, label: part.name, icon: part.isReadOnly ? lock : hardDrive,
              badge, badgeLabel: part.isReadOnly ? t`Read Only · ${badge}` : badge,
              isDisabled: isClosing, isOpenable: !part.isDisabled && !part.isOpening,
              actions: isClosing || drive.status === "unused" || part.isOpening ? [] : ["eject"],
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
  }, [snapshot, locations, problem]);

  const selected = active && `disk-${active.volume}`;
  const drive = selected ? targets.get(selected) : undefined;
  const volume = drive?.volumes.find(part => part.id === active?.volume);
  const root = active?.folders ?? home;
  const opening = root && "volumeOpening" in root ? root.volumeOpening : undefined;

  return (
    <FolderCacheContext value={root}>
      <FilesBrowser
        key={active ? `volume-${active.volume}-${opening}` : "home"}
        isAppWindow={isAppWindow}
        isActive={isActive}
        initialColumn={initialColumn}
        size={size}
        sections={sections}
        actions={actions}
        sidebarWidth={targets.size && !hasResized && sidebar.width === 200 ? 296 : sidebar.width}
        sidebarFocus={sidebarFocus}
        isSidebarCollapsed={sidebar.isCollapsed}
        openingVolume={external?.opening}
        volume={volume}
        initialPath={active?.initial?.path}
        ejectLabel={drive && drive.status !== "ejecting" && drive.status !== "unused" ? ejectLabel(drive) : undefined}
        testID={testID}
        onNewWindow={onNewWindow && (path => onNewWindow(active?.initial ? { ...active.initial, path } : undefined))}
        onVisit={active ? undefined : onVisit}
        onSearch={onSearch}
        onResizeSidebar={width => {
          setResized(true);
          sidebar.resize(width);
        }}
        onCollapseSidebar={sidebar.setCollapsed}
        onOpenVolume={external?.open}
        onLeaveVolume={external?.leave}
        onEject={id => {
          const target = targets.get(id);
          if (target && target.status !== "ejecting" && target.status !== "unused") external?.eject(target.id);
        }}
      />
    </FolderCacheContext>
  );
};
