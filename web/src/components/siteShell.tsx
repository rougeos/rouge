import {useRouterState} from "@tanstack/react-router";
import type {FC, ReactNode} from "react";
import tiwi from "tiwi";
import {useTranslations} from "../i18n";
import {SiteFooter} from "./siteFooter";
import {SiteHeader} from "./siteHeader";

//
// Props.
//

interface SiteShellProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Shell = tiwi.div`
  bg-surface-1
  text-primary
  flex
  min-h-screen
  flex-col
`;

const SkipLink = tiwi.a`
  focus:z-overlay
  focus:bg-inverse
  focus:text-on-inverse
  focus:ring-focus-ring
  sr-only
  focus:not-sr-only
  focus:fixed
  focus:start-4
  focus:top-4
  focus:rounded-lg
  focus:px-3
  focus:py-2
  focus:text-xs
  focus:font-medium
  focus:ring-2
  focus:outline-none
`;

const Main = tiwi.main`
  flex-1
`;

//
// Component.
//

export const SiteShell: FC<SiteShellProps> = props => {
  const {children} = props;
  const t = useTranslations();
  const activePath = useRouterState({
    select: state => state.location.pathname,
  });

  return (
    <Shell>
      <SkipLink href="#main-content">{t("shell.skipToContent")}</SkipLink>
      <SiteHeader key={activePath} activePath={activePath} />
      <Main id="main-content">{children}</Main>
      <SiteFooter />
    </Shell>
  );
};
