// The icons for the kinds of file (T1128), for the owner to choose: a page for each way to color the
// signs, with Files' list and large icons, and every size beside the folder and two app icons.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { SignLook } from "./file-drawing.ts";
import { FileSizes } from "./fileSizes.tsx";
import { FileViews } from "./fileViews.tsx";

//
// Constants.
//

const PAGE = { group: "Prototypes/File icons", size: [1488, 672] as [number, number], padding: 0 };

//
// Props.
//

interface FileIconsProps {
  readonly look: SignLook;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-6
  bg-window-content
`;

//
// Component.
//

const FileIcons: FC<FileIconsProps> = props => {
  const { look } = props;
  return (
    <Page>
      <FileViews look={look} />
      <FileSizes look={look} />
    </Page>
  );
};

//
// Entries.
//

export const Gray = entry("File icons: 1 Gray signs", () => <FileIcons look="gray" />, PAGE);

export const Accent = entry("File icons: 2 Signs in the accent", () => <FileIcons look="accent" />, PAGE);

export const Hue = entry("File icons: 3 A color for each kind", () => <FileIcons look="hue" />, PAGE);
