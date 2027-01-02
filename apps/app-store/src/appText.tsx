import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface AppTextProps {
  /** Paragraphs, and lines that begin with "- ", as a catalog has them. */
  readonly text: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const List = tiwi(Column)`
  gap-1
`;

const Item = tiwi(Row)`
  gap-2
`;

const Words = tiwi.text`
  text-xs
  leading-[19px]
  text-primary
  whitespace-normal

  ${{
    grow: `
      flex-1
      min-w-0
    `,
  }}
`;

//
// Component.
//

export const AppText: FC<AppTextProps> = props => {
  const { text } = props;
  // Lines of a list stand closer together than paragraphs.
  const blocks: { readonly isList: boolean; readonly lines: string[] }[] = [];
  for (const line of text.split("\n").filter(line => line.trim())) {
    const isList = line.startsWith("- ");
    const last = blocks.at(-1);
    if (isList && last?.isList) {
      last.lines.push(line.slice(2));
    } else {
      blocks.push({ isList, lines: [isList ? line.slice(2) : line] });
    }
  }

  return (
    <Layout>
      {blocks.map(({ isList, lines }, i) => isList ? (
        <List key={i}>
          {lines.map((line, j) => (
            <Item key={j}>
              <Words role="none">•</Words>
              <Words $grow>{line}</Words>
            </Item>
          ))}
        </List>
      ) : <Words key={i}>{lines[0]}</Words>)}
    </Layout>
  );
};
