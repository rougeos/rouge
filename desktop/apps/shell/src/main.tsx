// The desktop's one program (T809, D236): the parts of the desktop that are drawn by the framework,
// side by side in one tree. The compositor starts it from its piece file, and again each time it
// ends (kit/docs/shell-surfaces.md); the design is kit/docs/proposals/desktop-program.md.
//
// A part is a component with no props, from a package of its own in kit/apps/, that mounts its
// `<ShellSurface>`s itself. To add one: its package among this one's dependencies, and its line
// below. An error in a part stops at its `<Part>`; a part that would do slow work does it in
// another process, as all of them share this thread.
import { Part, render } from "@rouge-kit/react";
import { ControlCenter } from "@rouge-kit/shell-controls";
import { Dock } from "@rouge-kit/shell-dock";
import { Launcher } from "@rouge-kit/shell-launcher";
import { MenuBar } from "@rouge-kit/shell-menubar";
import { NoticeBanners } from "@rouge-kit/shell-notices";
import { Questions } from "@rouge-kit/shell-questions";
import { MemoryQuestion } from "@rouge-kit/shell-questions/memory";
import { Switcher } from "@rouge-kit/shell-switcher";
import { Words } from "@rouge-kit/shell-words";
import { joinAtLock } from "./joinAtLock.ts";
import { onLauncherWanted } from "./onLauncherWanted.ts";
import { pauseMusicBehind } from "./pauseMusicBehind.ts";
import { startAppsAgain } from "./startAppsAgain.ts";
import { tellReopening } from "./tellReopening.ts";
import { watchLeftApps } from "./watchLeftApps.ts";

render(
  <>
    <Part name="menu-bar"><MenuBar /></Part>
    <Part name="dock"><Dock /></Part>
    <Part name="launcher" comesBackOn={onLauncherWanted}><Launcher /></Part>
    <Part name="control-center"><ControlCenter /></Part>
    <Part name="notices"><NoticeBanners /></Part>
    <Part name="questions"><Questions /></Part>
    <Part name="memory"><MemoryQuestion /></Part>
    <Part name="switcher"><Switcher /></Part>
    <Part name="words"><Words /></Part>
  </>,
);
// The apps of the last session, which the compositor says to start (T426). It draws nothing.
startAppsAgain();
// The setting that turns that off, which the compositor is told (T1806). It draws nothing.
tellReopening();
// What plays, as somebody else's desktop comes to the front (T2489). It draws nothing.
pauseMusicBehind();
// Those with neither a window nor an icon (T486). It draws nothing, and for now it only says which.
watchLeftApps();
// A network that is chosen at the locked screen is joined from here (T2219).
joinAtLock();
