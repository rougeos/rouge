import type { FC, ReactNode } from "react";
import {
  barMetrics,
  Column,
  IconButton,
  Row,
  TOOLBAR_INSET,
  useMetrics,
} from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SettingsPageProps {
  readonly title: Text;
  readonly children: ReactNode;
  readonly onBack?: () => void;
}

//
// Style.
//

// It lies over the window's empty bar. A control over a bar that moves the window keeps its
// press only as a descendant of a mover, so the header says that it is one.
const Header = tiwi(Row)`
  items-center
  shrink-0
  w-full
  px-3
`;

const HeaderTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
  min-w-0
  px-1
  inactive:text-secondary
`;

const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Page = tiwi(Column)`
  gap-section
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

export const SettingsPage: FC<SettingsPageProps> = (props) => {
  const { title, children, onBack } = props;
  const bar = barMetrics(useMetrics("large").height);

  return (
    <>
      <Header role="none" style={{ h: 2 * (bar.lightCentre - TOOLBAR_INSET) }} movesWindow>
        {onBack && (
          <IconButton icon={chevronLeft} label={t`Back`} testID="settings-back" onPress={onBack} />
        )}
        <HeaderTitle role="heading" testID="settings-title">
          {title}
        </HeaderTitle>
      </Header>
      <PageScroll role="none" testID="settings-scroll">
        <Page role="group" aria-label={title}>
          {children}
        </Page>
      </PageScroll>
    </>
  );
};
