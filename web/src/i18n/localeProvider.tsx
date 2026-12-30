import type {FC, ReactNode} from "react";
import {createContext, useContext, useMemo} from "react";
import {DEFAULT_LOCALE, LOCALE_INFO, localizePath} from "./locales";
import type {Locale} from "./locales";
import {createTranslator, formatMessage} from "./translator";
import type {MessageParams, TranslateFn} from "./translator";

//
// Types.
//

interface LocaleContextValue {
  readonly locale: Locale;
  readonly dir: "ltr" | "rtl";
  readonly t: TranslateFn;
  readonly localize: (pathname: string) => string;
}

//
// Constants.
//

const DEFAULT_VALUE: LocaleContextValue = {
  locale: DEFAULT_LOCALE,
  dir: LOCALE_INFO[DEFAULT_LOCALE].dir,
  t: createTranslator(DEFAULT_LOCALE),
  localize: pathname => localizePath(pathname, DEFAULT_LOCALE),
};

const LocaleContext = createContext<LocaleContextValue>(DEFAULT_VALUE);

//
// Props.
//

interface LocaleProviderProps {
  readonly locale: Locale;
  readonly children: ReactNode;
}

//
// Component.
//

export const LocaleProvider: FC<LocaleProviderProps> = props => {
  const {locale, children} = props;

  const value = useMemo<LocaleContextValue>(
    () => ({
      locale,
      dir: LOCALE_INFO[locale].dir,
      t: createTranslator(locale),
      localize: pathname => localizePath(pathname, locale),
    }),
    [locale]
  );

  return (
    <LocaleContext.Provider value={value}>{children}</LocaleContext.Provider>
  );
};

export function useLocale(): LocaleContextValue {
  return useContext(LocaleContext);
}

export function useTranslations(): TranslateFn {
  return useContext(LocaleContext).t;
}

// Keep these catalogs in the route chunks. Only shell and head metadata are
// needed before the router loads the page.
export function createRouteTranslations<Key extends string>(
  catalogs: Record<Locale, Record<Key, string>>
) {
  return function useRouteTranslations() {
    const {locale} = useLocale();
    return (key: Key, params?: MessageParams) =>
      formatMessage(catalogs[locale][key], params);
  };
}
