// Three directions for Preview's own icon (T3062), for the owner to choose from: A a loupe over a
// photograph, B a picture in front of a page, C a page with a landscape cut through it. Each is shown
// large, small, and in a dock row beside the other apps' icons, in light and in dark. The drawings are
// in apps/preview/icon-directions, and are drawn here from their files.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The repository's apps folder, found from the folder the canvas runs in. */
const APPS = (() => {
  for (let folder = process.cwd(); ; folder = dirname(folder)) {
    if (existsSync(join(folder, "apps/preview/icon-directions"))) return join(folder, "apps");
    if (dirname(folder) === folder) throw new Error("apps/preview/icon-directions is not found");
  }
})();

const DIRECTIONS = [
  { letter: "A", name: "A loupe over a photograph", file: join(APPS, "preview/icon-directions/a.svg") },
  { letter: "B", name: "A picture and a page", file: join(APPS, "preview/icon-directions/b.svg") },
  { letter: "C", name: "A page with a picture", file: join(APPS, "preview/icon-directions/c.svg") },
] as const;

const appIcon = (app: string) => join(APPS, app, "icon.svg");

/** The dock's neighbors; Preview stands after Files. */
const BEFORE = ["files"].map(appIcon);
const AFTER = ["notes", "terminal", "settings", "task-manager", "app-store", "cosmos"].map(appIcon);

//
// Props.
//

interface IconProps {
  readonly path: string;
  /** Each side, in points. */
  readonly size: number;
}

interface DirectionProps {
  readonly direction: typeof DIRECTIONS[number];
}

interface AppearanceColumnProps {
  readonly appearance: "light" | "dark";
}

//
// Style.
//

const Picture = tiwi(Image)`
  shrink-0
`;

const Appearances = tiwi(Row)`
  items-start
  gap-4
  p-2
`;

const Sheet = tiwi(Column)`
  gap-4
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Block = tiwi(Column)`
  gap-2
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Sizes = tiwi(Row)`
  items-end
  gap-6
`;

const Small = tiwi(Column)`
  items-center
  gap-1
`;

const Measure = tiwi.text`
  text-xs
  text-secondary
  tabular-nums
`;

const Dock = tiwi(Row)`
  self-start
  gap-2
  p-2
  rounded-2xl
  corner-continuous
  border-hairline
  border-line-1
  bg-surface-2
  shadow-menu
`;

//
// Component.
//

const Icon: FC<IconProps> = props => {
  const { path, size } = props;
  return <Picture source={{ path }} isDecorative style={{ w: size, h: size }} />;
};

const Direction: FC<DirectionProps> = props => {
  const { direction } = props;
  return (
    <Block>
      <Heading>{direction.letter}. {direction.name}</Heading>
      <Sizes>
        <Icon path={direction.file} size={192} />
        {[128, 64, 32, 16].map(size => (
          <Small key={size}>
            <Icon path={direction.file} size={size} />
            <Measure>{size}</Measure>
          </Small>
        ))}
      </Sizes>
      <Dock>
        {[...BEFORE, direction.file, ...AFTER].map(path => <Icon key={path} path={path} size={56} />)}
      </Dock>
    </Block>
  );
};

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;
  return (
    <Sheet appearance={appearance}>
      {DIRECTIONS.map(direction => <Direction key={direction.letter} direction={direction} />)}
    </Sheet>
  );
};

const Directions: FC = () => (
  <Appearances>
    <AppearanceColumn appearance="light" />
    <AppearanceColumn appearance="dark" />
  </Appearances>
);

//
// Entries.
//

export const PreviewIcon = entry("Preview icon", () => <Directions />, { group: "Apps/Preview", size: [1180, 990] });
