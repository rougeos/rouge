import {Link} from "@tanstack/react-router";
import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../brand";
import {useLocale} from "../i18n";

//
// Props.
//

interface SiteFooterProps {
  readonly isCompact?: boolean;
}

//
// Style.
//

const Container = tiwi.footer`
  border-line-0
  bg-surface-2
  border-t
`;

const Inner = tiwi.div`
  mx-auto
  max-w-5xl
  px-4
  py-10
  sm:px-6
  sm:py-12

  ${{
    compact: `
      py-8
    `,
  }}
`;

const TopGrid = tiwi.div`
  grid
  gap-8
  sm:gap-10
  md:grid-cols-12
`;

const BrandColumn = tiwi.div`
  space-y-3
  md:col-span-5
`;

const BrandName = tiwi.p`
  text-primary
  text-sm
  font-semibold
`;

const BrandSummary = tiwi.p`
  text-secondary
  max-w-sm
  text-xs
  leading-relaxed
`;

const ColumnsGrid = tiwi.div`
  grid
  grid-cols-2
  gap-8
  sm:grid-cols-3
  md:col-span-7
`;

const LinkColumn = tiwi.div`
  space-y-3
`;

const ColumnHeading = tiwi.h2`
  text-primary
  text-xs
  font-semibold
`;

const LinkList = tiwi.ul`
  space-y-1
  sm:space-y-2
`;

const LinkItem = tiwi.li`
  text-xs
`;

const InternalLink = tiwi(Link)`
  text-secondary
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-9
  items-center
  rounded-sm
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const ExternalLink = tiwi.a`
  text-secondary
  hover:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-9
  items-center
  rounded-sm
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-0
`;

const BottomBar = tiwi.div`
  border-line-0
  text-secondary
  mt-8
  flex
  flex-wrap
  items-center
  justify-between
  gap-x-6
  gap-y-2
  border-t
  pt-6
  text-xs
  sm:mt-10
`;

const LicenseLink = tiwi(InternalLink)`
  text-code-xs
  text-secondary-solid
  flex-wrap
  gap-x-4
`;

//
// Component.
//

export const SiteFooter: FC<SiteFooterProps> = props => {
  const {isCompact} = props;
  const {t, localize} = useLocale();

  return (
    <Container>
      <Inner $compact={isCompact}>
        <TopGrid>
          <BrandColumn>
            <BrandName>{BRAND.name}</BrandName>
            <BrandSummary>{t("brand.tagline")}</BrandSummary>
          </BrandColumn>

          <ColumnsGrid>
            {BRAND.footerColumns.map(column => (
              <LinkColumn key={column.headingKey}>
                <ColumnHeading>{t(column.headingKey)}</ColumnHeading>
                <LinkList>
                  {column.links.map(link => (
                    <LinkItem key={link.href}>
                      {link.isExternal || link.href.startsWith("/api/") ? (
                        <ExternalLink
                          href={link.href}
                          target={link.isExternal ? "_blank" : undefined}
                          rel={link.isExternal ? "noreferrer" : undefined}
                        >
                          {t(link.labelKey)}
                        </ExternalLink>
                      ) : (
                        <InternalLink to={localize(link.href)}>
                          {t(link.labelKey)}
                        </InternalLink>
                      )}
                    </LinkItem>
                  ))}
                </LinkList>
              </LinkColumn>
            ))}
          </ColumnsGrid>
        </TopGrid>

        <BottomBar>
          <span>
            {BRAND.name} &middot; {t("footer.statusNote")}
          </span>
          <LicenseLink to={localize("/rfds/D477")}>
            <span>{t("footer.defaultLicense", {license: BRAND.license})}</span>
            <span>
              {t("footer.kitLicense", {license: BRAND.frameworkLicense})}
            </span>
          </LicenseLink>
        </BottomBar>
      </Inner>
    </Container>
  );
};
