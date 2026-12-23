// One source of the emoji sizes' comparison (T131), a dev-only trial on its branch, not to land as
// it is: which picture the emoji come from, the drawn line at its actual size in light and in
// dark, and its first six emoji three times larger with every pixel kept.
import type { FC, ReactNode } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";

//
// Props.
//

interface SizeRowProps {
  /** The folder of the pictures, cut from the off-screen drawings. */
  readonly folder: string;
  /** The text's size in points, which begins the pictures' names. */
  readonly size: number;
  /** The font the line was drawn from: "48", "lanczos", "64" or "exact". */
  readonly source: string;
  readonly title: ReactNode;
  readonly detail: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-6
`;

const Words = tiwi(Column)`
  w-[250px]
  gap-0.5
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Detail = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const SizeRow: FC<SizeRowProps> = props => {
  const { folder, size, source, title, detail } = props;
  // A pixel of the picture is a pixel of a 2x display: each box is half its picture's size.
  const enlarged = { 13: 288, 14: 309, 16: 354 }[size] ?? 0;
  const name = `${folder}/${size}-${source}`;

  return (
    <Layout>
      <Words>
        <Title>{title}</Title>
        <Detail>{detail}</Detail>
      </Words>
      <Image source={{ path: `${name}-light.png` }} label={t.string`Drawn at its actual size, light`} style={{ w: 334, h: 30 }} />
      <Image source={{ path: `${name}-dark.png` }} label={t.string`Drawn at its actual size, dark`} style={{ w: 334, h: 30 }} />
      <Image source={{ path: `${name}-light-x3.png` }} label={t.string`The first six, three times larger`} style={{ w: enlarged, h: 63 }} />
    </Layout>
  );
};
