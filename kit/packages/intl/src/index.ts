// @rouge-kit/intl: text written in English where it is shown, as messages that can be translated
// (D95, D217; kit/docs/proposals/localization.md). `<Tr>` inside a text element, `t` for a prop,
// `t.string` at the edge toward code that is not ours.
export { Tr } from "./tr.ts";
export { Plural, type PluralProps } from "./plural.ts";
export { Ordinal } from "./ordinal.ts";
export { Select } from "./select.ts";
export { t, plural, ordinal, select, type MessageOptions, type PluralForms, type SelectForms } from "./t.ts";
export { Msg, msg, isMsg, MESSAGE, sourceOf, type Text } from "./msg.ts";
export { wantedLanguages, matchLanguage } from "./catalog.ts";
export { formatDate, formatTime, type DateParts } from "./dates.ts";
export { formatSize } from "./sizes.ts";
export { searchKey } from "./searchKey.ts";
export { useLocale, type Locale } from "./useLocale.ts";
export { currentLanguage, setLanguage, onLanguageChange, languageTag, textEngineTag, type Language } from "./language.ts";
export { parseMessage, writeMessage, formatMessage, MessageSyntaxError, type Message, type FormattedPart } from "./messageFormat.ts";
