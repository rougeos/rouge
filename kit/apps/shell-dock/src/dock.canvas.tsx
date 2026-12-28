// The dock on the canvas (T780): the bar as it ships, over made-up apps and a wallpaper. The apps'
// windows, the press and the room it keeps are the compositor's, and not here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../../../packages/components/canvas/approvedIcons.ts";
import { WallpaperField } from "../../prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../prototypes/materials/wallpaper-tint.ts";
import { DockBar } from "./dockBar.tsx";
import { surfaceHeight, type DockSize } from "./dockGeometry.ts";
import type { DockApp, DockCondition, DockWindow } from "./dockRow.ts";
import { useDockApps } from "./useDockApps.ts";

//
// Constants.
//

const GROUP = "Desktop/Dock";
const WIDTH = 1440, AREA = 872;

const app = (name: ApprovedApp, condition: DockCondition = "closed"): DockApp => ({
  id: `com.rougeos.${name}`,
  name,
  icon: approvedIconFile(name),
  condition,
  isKept: true,
  isInFront: false,
  state: undefined,
  windows: [],
});

const USUAL: readonly DockApp[] = [
  app("Files", "running"), app("Browser", "running"), app("Mail"), app("Messages", "running"), app("Calendar"), app("Notes"),
  app("Photos"), app("Music", "running"), app("Videos"), app("Terminal"), app("Settings"),
];

/** An app with no icon among them, as another maker's may be. */
const NO_ICON: DockApp = { ...app("Files", "running"), id: "org.example.Chess", name: "Chess", icon: undefined, isKept: false };

const STATES: readonly DockApp[] = [app("Files"), app("Browser", "running"), app("Mail", "starting"), app("Messages", "late"), app("Notes", "stuck"), app("Music", "ended"), NO_ICON];

const MINIMIZED: readonly DockWindow[] = [
  { window: 1, name: "Trip to Lisbon", icon: approvedIconFile("Notes") },
  { window: 2, name: "Chess", icon: undefined },
];

/** More than the screen's width holds at the size that was chosen. */
const MANY: readonly DockApp[] = [0, 1, 2].flatMap(time => USUAL.map(each => ({ ...each, id: `${each.id}-${time}` })));

//
// Props.
//

interface ShownProps {
  readonly apps: readonly DockApp[];
  readonly minimized: readonly DockWindow[];
  readonly size: DockSize;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

/** As tall as the screen under the menu bar: its lower end is what the dock stands on. */
const Wallpaper = tiwi.view`
  absolute
`;

const Bottom = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

const Shown: FC<ShownProps> = props => {
  const { apps, minimized, size } = props;
  const height = surfaceHeight(size);
  const nothing = () => {};

  return (
    <Fakes fakes={[...approvedIconFakes(), fake(useDockApps, () => ({ apps, minimized, onLauncher: nothing, onPress: nothing, onAsk: nothing, onBring: nothing, onKeep: nothing, onDismiss: nothing, onForceQuit: nothing }))]}>
      <Screen role="none" style={{ w: WIDTH, h: height }}>
        <Wallpaper role="none" style={{ abs: [0, height - AREA] }}><WallpaperField wallpaper={WALLPAPERS.warm} w={WIDTH} h={AREA} /></Wallpaper>
        <Bottom role="none"><DockBar size={size} testID="dock" /></Bottom>
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

const show = (title: string, apps: readonly DockApp[], size: DockSize = "regular", more: { readonly moving?: true } = {}, minimized: readonly DockWindow[] = []) =>
  entry(`The dock: ${title}`, () => <Shown apps={apps} minimized={minimized} size={size} />, { group: GROUP, size: "content", ...more });

export const Usual = show("the first apps", USUAL);
export const Small = show("small", USUAL, "small");
export const States = show("each state", STATES, "regular", { moving: true });
export const Empty = show("no app kept", []);
export const Many = show("more than fit", MANY);
export const Minimized = show("two windows minimized", USUAL, "regular", {}, MINIMIZED);
