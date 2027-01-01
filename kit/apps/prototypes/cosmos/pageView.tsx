// What a tab shows: a sample page, or the start of a new one.
import type { FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Journal } from "./journal.tsx";
import type { Page } from "./types.ts";

//
// Props.
//

interface PageViewProps {
  readonly pages: readonly Page[];
  readonly page: Page | undefined;
  readonly onVisit: (page: Page) => void;
}

//
// Style.
//

const Start = tiwi(Column)`
  flex-1
  items-center
  justify-center
  gap-4
`;

const Name = tiwi.text`
  text-primary
  font-semibold
  text-[26px]
`;

const Links = tiwi(Row)`
  gap-2
`;

//
// Component.
//

export const PageView: FC<PageViewProps> = props => {
  const { pages, page, onVisit } = props;

  if (page) {
    return <Journal pages={pages} page={page} onVisit={onVisit} />;
  }
  return (
    <Start role="main">
      <Name><Tr>New Tab</Tr></Name>
      <Links role="navigation" aria-label={t`Pages`}>
        {pages.slice(0, 4).map(item => (
          <Button key={item.address} icon={item.icon} size="large" onPress={() => onVisit(item)}>{item.title}</Button>
        ))}
      </Links>
    </Start>
  );
};
