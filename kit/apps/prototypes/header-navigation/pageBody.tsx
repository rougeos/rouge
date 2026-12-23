// A page's content (T545): its groups of rows, in a column at most 620 pt wide centered on the
// card, as the Settings design draws its pages (T372). The page does not repeat its title: the
// header shows it. Switches keep their own state (nothing is applied); a row that opens a page
// asks the window to show it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Switch } from "@rouge-kit/components";
import { PAGES, type Page } from "./pages.ts";
import { PageGroup } from "./pageGroup.tsx";
import { PageRow } from "./pageRow.tsx";
import { AppIcon } from "../app-grid/appIcon.tsx";

//
// Props.
//

interface PageBodyProps {
  readonly page: Page;
  readonly testID: string;
  readonly onOpen: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-3
  pb-6
`;

const Value = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

//
// Component.
//

export const PageBody: FC<PageBodyProps> = props => {
  const { page, testID, onOpen } = props;

  return (
    <Layout role="none" testID={testID}>
      {page.groups.map((group, g) => (
        <PageGroup key={g} title={group.title} testID={`${testID}-group-${g}`}>
          {group.rows.map((row, r) => {
            const id = `${testID}-${g}-${r}`;
            if (row.kind === "link") {
              return (
                <PageRow key={r} label={PAGES[row.to]?.title ?? row.to} isFirst={r === 0} testID={`${testID}-open-${row.to}`} onOpen={() => onOpen(row.to)}>
                  {row.detail === undefined ? null : <Value>{row.detail}</Value>}
                </PageRow>
              );
            }
            if (row.kind === "switch") {
              return (
                <PageRow key={r} label={row.label} isFirst={r === 0} testID={id}>
                  <Switch label={row.label} isInitiallyChecked={row.isOn} testID={`${id}-switch`} />
                </PageRow>
              );
            }
            if (row.kind === "button") {
              return (
                <PageRow key={r} label={row.label} isFirst={r === 0} testID={id}>
                  <Button testID={`${id}-button`}>{row.button}</Button>
                </PageRow>
              );
            }
            return (
              <PageRow key={r} label={row.label} isFirst={r === 0} icon={row.kind === "app" ? <AppIcon item={row} size="row" /> : undefined} testID={id}>
                <Value>{row.value}</Value>
              </PageRow>
            );
          })}
        </PageGroup>
      ))}
    </Layout>
  );
};
