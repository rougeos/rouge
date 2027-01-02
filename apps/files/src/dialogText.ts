// Sentences that the Trash's dialogs put together.
import { currentLanguage, languageTag, plural, t, type Text } from "@rouge-kit/intl";

// As many as a sentence can name and still be read.
const NAMED = 3;

// Two whole sentences, one after the other.
export function followed(text: Text, next: Text): Text {
  return t`${text} ${next}`;
}

// The items by name, and how many more there are.
export function nameList(names: readonly string[]) {
  const listed = names.slice(0, NAMED).map(name => t.string`“${name}”`);
  const rest = names.length - listed.length;
  if (rest) listed.push(t.string`${plural(rest, { one: "# more item", other: "# more items" })}`);
  return new Intl.ListFormat(languageTag(currentLanguage())).format(listed);
}
