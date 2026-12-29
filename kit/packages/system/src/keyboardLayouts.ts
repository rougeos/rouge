// The keyboard layouts that the system has, each with its name (T2481): the list that the X keyboard
// database comes with, and that list's own translations, read in the app's own process. Both change only
// with the system itself, so they are read once, at the first use, and again if the app's language changes.
//
// The names in English are the ones in the keymaps too, which is where the compositor takes the name that
// it tells the menu bar: the bar finds the layout by it.
import { currentLanguage, languageTag, onLanguageChange } from "@rouge-kit/intl";
import type { OwnSource, SystemValue } from "./sources.ts";

//
// Types.
//

/** A layout, or a variant of one, as the X keyboard database names it: `ch`, with the variant `fr`. */
export interface KeyboardLayout {
  readonly layout: string;
  /** `""` for the layout itself. */
  readonly variant: string;
  /** In the app's language, or in English where the list has no translation: "Französisch (Schweiz)". */
  readonly name: string;
  /** "French (Switzerland)". A few layouts of different countries share one. */
  readonly englishName: string;
}

//
// Constants.
//

const LIST = "X11/xkb/rules/evdev.lst";
const TRANSLATIONS = "LC_MESSAGES/xkeyboard-config-2.mo";
/** The list's entry for a layout that a person writes themselves: there is none on the image. */
const OWN = "custom";

//
// Functions.
//

/** The layouts in the list's text, in its order: the layouts, then the variants. */
function layoutsIn(list: string, translations: ReadonlyMap<string, string>): readonly KeyboardLayout[] {
  let section = "";
  return list.split("\n").flatMap(line => {
    if (line.startsWith("! ")) {
      section = line.slice(2).trim();
      return [];
    }
    // "  ch   German (Switzerland)", and of a variant "  fr   ch: French (Switzerland)".
    const [, code, of, englishName] = (section === "layout" ? /^\s+(\S+)()\s+(.+)$/ : section === "variant" ? /^\s+(\S+)\s+([^\s:]+): (.+)$/ : /^$/).exec(line) ?? [];
    if (englishName === undefined || code === OWN) {
      return [];
    }
    const names = { name: translations.get(englishName) ?? englishName, englishName };
    return [section === "layout" ? { layout: code, variant: "", ...names } : { layout: of, variant: code, ...names }];
  });
}

/** What a compiled file of gettext's translates: two tables of lengths and places, the English and the other. */
function translationsIn(file: Buffer): ReadonlyMap<string, string> {
  const numberAt = (at: number) => file.readUInt32LE(at);
  const textAt = (at: number) => file.toString("utf8", numberAt(at + 4), numberAt(at + 4) + numberAt(at));
  const [count, english, translated] = [numberAt(8), numberAt(12), numberAt(16)];
  return new Map(Array.from({ length: count }, (_, i) => [textAt(english + 8 * i), textAt(translated + 8 * i)]));
}

/** The folders that may have the translations of a language, as gettext names them, the best first: for `pt-PT`
 *  `pt_PT`, then `pt`; and `zh_CN` for Chinese in simplified characters of any country. */
function foldersOf(tag: string): readonly string[] {
  const { language, script, region } = new Intl.Locale(tag).maximize();
  const usual = new Intl.Locale(`${language}-${script}`).maximize().region;
  return [`${language}_${region}`, language, `${language}_${usual}`];
}

/** Undefined: there is no such list. */
async function read(share: string, language: string): Promise<readonly KeyboardLayout[] | undefined> {
  const { readFile } = process.getBuiltinModule("node:fs/promises");
  const fileOf = (path: string) => readFile(`${share}/${path}`).catch(() => undefined);
  const list = await fileOf(LIST);
  if (list === undefined) {
    return undefined;
  }
  for (const folder of language === "en" ? [] : foldersOf(language)) {
    const file = await fileOf(`locale/${folder}/${TRANSLATIONS}`);
    if (file !== undefined) {
      return layoutsIn(list.toString(), translationsIn(file));
    }
  }
  return layoutsIn(list.toString(), new Map());
}

/** The layouts of the system whose shared files are in `share`. */
export function keyboardLayoutsAt(share: string): OwnSource<readonly KeyboardLayout[]> {
  let kept: { readonly language: string; readonly layouts: Promise<readonly KeyboardLayout[] | undefined> } | undefined;
  return {
    family: "keyboard-layouts",
    name: "layouts",
    observe: (onValue, onNoService) => {
      let isOver = false;
      const look = async () => {
        const language = languageTag(currentLanguage());
        if (kept?.language !== language) {
          kept = { language, layouts: read(share, language) };
        }
        const asked = kept;
        const layouts = await asked.layouts;
        if (isOver || asked !== kept) {
          return;
        }
        if (layouts === undefined) {
          onNoService();
        } else {
          onValue(layouts);
        }
      };
      void look();
      const stop = onLanguageChange(() => void look());
      return () => {
        isOver = true;
        stop();
      };
    },
  };
}

/** The layouts of this system. `noService` on a Mac. */
export const keyboardLayouts = keyboardLayoutsAt("/usr/share");

/** The name in the app's language of a layout that the compositor tells by its English one: that one still where
 *  the list is not read or has no translation, so there always is a name. */
export function translatedLayout(layouts: SystemValue<readonly KeyboardLayout[]>, englishName: string): string {
  return (layouts.kind === "value" ? layouts.value.find(one => one.englishName === englishName)?.name : undefined) ?? englishName;
}

/** The name of a saved layout, an account's or the computer's: of the first one, where it is a list.
 *  Undefined: the system has no such layout. */
export function layoutName(layouts: readonly KeyboardLayout[], keyboard: Pick<KeyboardLayout, "layout" | "variant">): string | undefined {
  const [layout, variant] = [keyboard.layout.split(",")[0], keyboard.variant.split(",")[0]];
  return layouts.find(one => one.layout === layout && one.variant === variant)?.name;
}
