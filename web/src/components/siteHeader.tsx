import {Collapsible} from "@base-ui/react/collapsible";
import {Link} from "@tanstack/react-router";
import type {FC} from "react";
import {useEffect, useState} from "react";
import tiwi from "tiwi";
import {BRAND} from "../brand";
import {stripLocalePrefix, useLocale} from "../i18n";
import {AppearanceSwitch} from "./appearanceSwitch";

//
// Props.
//

interface SiteHeaderProps {
  readonly activePath: string;
}

//
// Style.
//

const Bar = tiwi.header`
  z-chrome
  border-line-0
  bg-material
  backdrop-material
  sticky
  top-0
  border-b
`;

const Inner = tiwi.div`
  mx-auto
  flex
  h-14
  max-w-5xl
  items-center
  justify-between
  gap-4
  px-4
  sm:px-6
`;

const BrandGroup = tiwi.div`
  flex
  min-w-0
  items-center
  gap-6
`;

const Wordmark = tiwi(Link)`
  text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-11
  items-center
  rounded-md
  px-1
  text-sm
  font-semibold
  focus-visible:ring-2

  focus-visible:outline-none
  md:min-h-0
  md:py-1
`;

const DesktopNav = tiwi.nav`
  hidden
  items-center
  gap-1
  md:flex
`;

const DesktopInternalLink = tiwi(Link)`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  items-center
  rounded-lg
  px-2.5
  py-1.5
  text-xs
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none

  ${{
    active: `
      bg-fill-2
      text-primary
      hover:bg-fill-2
    `,
  }}
`;

const DesktopExternalLink = tiwi.a`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  items-center
  rounded-lg
  px-2.5
  py-1.5
  text-xs
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const DesktopControls = tiwi.div`
  hidden
  items-center
  md:flex
`;

const MenuTrigger = tiwi(Collapsible.Trigger)`
  text-primary
  hover:bg-fill-1
  active:bg-fill-2
  focus-visible:ring-focus-ring
  inline-flex
  h-11
  w-11
  items-center
  justify-center
  rounded-lg
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  md:hidden
`;

const MenuIcon = tiwi.svg`
  h-5
  w-5
`;

const MobilePanel = tiwi(Collapsible.Panel)`
  border-line-0
  bg-surface-1
  shadow-menu
  border-t
  px-4
  pt-3
  pb-5
  md:hidden
`;

const MobileNav = tiwi.nav`
  flex
  flex-col
  gap-1
`;

const MobileInternalLink = tiwi(Link)`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  flex
  min-h-11
  items-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none

  ${{
    active: `
      bg-fill-2
      text-primary
      hover:bg-fill-2
    `,
  }}
`;

const MobileExternalLink = tiwi.a`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  flex
  min-h-11
  items-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const MobileAppearanceSection = tiwi.div`
  border-line-0
  mt-4
  space-y-2
  border-t
  pt-4
`;

const MobileAppearanceLabel = tiwi.p`
  text-secondary
  px-1
  text-xs
  font-medium
`;

//
// Component.
//

function isPathActive(activePath: string, href: string): boolean {
  const cleanActive = stripLocalePrefix(activePath);
  if (href === "/") {
    return cleanActive === "/";
  }
  return cleanActive === href || cleanActive.startsWith(`${href}/`);
}

export const SiteHeader: FC<SiteHeaderProps> = props => {
  const {activePath} = props;
  const {t, localize} = useLocale();
  const [isMenuOpen, setIsMenuOpen] = useState(false);

  useEffect(() => {
    if (!isMenuOpen) {
      return;
    }
    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        setIsMenuOpen(false);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [isMenuOpen]);

  return (
    <Bar>
      <Collapsible.Root open={isMenuOpen} onOpenChange={setIsMenuOpen}>
        <Inner>
          <BrandGroup>
            <Wordmark to={localize("/")}>{BRAND.name}</Wordmark>

            <DesktopNav aria-label={t("shell.primaryNav")}>
              {BRAND.nav.map(item => {
                if (item.isExternal) {
                  return (
                    <DesktopExternalLink
                      key={item.href}
                      href={item.href}
                      target="_blank"
                      rel="noreferrer"
                    >
                      {t(item.labelKey)}
                    </DesktopExternalLink>
                  );
                }

                const isActive = isPathActive(activePath, item.href);

                return (
                  <DesktopInternalLink
                    key={item.href}
                    to={localize(item.href)}
                    $active={isActive}
                    aria-current={isActive ? "page" : undefined}
                  >
                    {t(item.labelKey)}
                  </DesktopInternalLink>
                );
              })}
            </DesktopNav>
          </BrandGroup>

          <DesktopControls>
            <AppearanceSwitch />
          </DesktopControls>

          <MenuTrigger
            aria-label={isMenuOpen ? t("shell.closeMenu") : t("shell.openMenu")}
          >
            <MenuIcon
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              aria-hidden="true"
            >
              {isMenuOpen ? (
                <>
                  <line x1="6" y1="6" x2="18" y2="18" />
                  <line x1="18" y1="6" x2="6" y2="18" />
                </>
              ) : (
                <>
                  <line x1="4" y1="8" x2="20" y2="8" />
                  <line x1="4" y1="16" x2="20" y2="16" />
                </>
              )}
            </MenuIcon>
          </MenuTrigger>
        </Inner>

        <MobilePanel>
          <MobileNav aria-label={t("shell.mobileNav")}>
            {BRAND.nav.map(item => {
              if (item.isExternal) {
                return (
                  <MobileExternalLink
                    key={item.href}
                    href={item.href}
                    target="_blank"
                    rel="noreferrer"
                    onClick={() => setIsMenuOpen(false)}
                  >
                    {t(item.labelKey)}
                  </MobileExternalLink>
                );
              }

              const isActive = isPathActive(activePath, item.href);

              return (
                <MobileInternalLink
                  key={item.href}
                  to={localize(item.href)}
                  $active={isActive}
                  aria-current={isActive ? "page" : undefined}
                  onClick={() => setIsMenuOpen(false)}
                >
                  {t(item.labelKey)}
                </MobileInternalLink>
              );
            })}
          </MobileNav>

          <MobileAppearanceSection>
            <MobileAppearanceLabel>
              {t("shell.appearanceGroup")}
            </MobileAppearanceLabel>
            <AppearanceSwitch isFullWidth />
          </MobileAppearanceSection>
        </MobilePanel>
      </Collapsible.Root>
    </Bar>
  );
};
