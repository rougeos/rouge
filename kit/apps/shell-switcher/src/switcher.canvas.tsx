// The row of apps on the canvas (T2208), over made-up apps with the stand-in where an icon goes, as
// the canvas has no installed apps. The row as it ships; the compositor's part is not here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { SwitcherRow } from "./switcherRow.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Constants.
//

const GROUP = "Desktop/Switching apps";
const WIDTH = 1280;

const app = (name: string): SwitchItem => ({ id: name, name, icon: undefined, isStuck: false, isAsking: false });

const FIVE: readonly SwitchItem[] = ["Files", "Settings", "Tasks", "Web", "Mail"].map(app);

const MARKED: readonly SwitchItem[] = [app("Files"), { ...app("Video Player"), isStuck: true }, { ...app("Mail"), isAsking: true }, app("Web")];

/** More than one row holds at any size of icon, with names too long for their place. */
const MANY: readonly SwitchItem[] = Array.from({ length: 30 }, (_, i) => app(i === 1 ? "Remote Desktop Connection Manager" : `App ${i + 1}`));

//
// Props.
//

interface ShownProps {
  readonly items: readonly SwitchItem[];
}

//
// Style.
//

const Room = tiwi.view`
  flex
  items-center
  justify-center
`;

//
// Component.
//

const Shown: FC<ShownProps> = props => {
  const { items } = props;

  return (
    <Room style={{ w: WIDTH, h: 340 }}>
      <SwitcherRow items={items} selected={Math.min(1, items.length - 1)} width={WIDTH} testID="switcher" onPick={() => {}} />
    </Room>
  );
};

//
// Entries.
//

export const One = entry("Switching apps: one app", () => <Shown items={FIVE.slice(0, 1)} />, { group: GROUP, size: "content" });
export const Five = entry("Switching apps: five apps", () => <Shown items={FIVE} />, { group: GROUP, size: "content" });
export const Marked = entry("Switching apps: one that does not answer, one that asks", () => <Shown items={MARKED} />, { group: GROUP, size: "content" });
export const Many = entry("Switching apps: more than a row holds", () => <Shown items={MANY} />, { group: GROUP, size: "content" });
