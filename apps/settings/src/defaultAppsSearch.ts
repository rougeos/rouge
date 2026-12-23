import type { AppsResult } from "@rouge-kit/apps";

export type DefaultApp = Omit<Extract<AppsResult, { kind: "apps" }>, "kind"> & {
  readonly group: "file" | "web" | "mail";
  readonly name: string | undefined;
  readonly extensions: readonly string[];
};

/** Prepare once per list or language change. Pass Kit's languageTag and the
 *  same translated labels Settings displays for the browser and mail rows. */
export function prepareDefaultAppsSearch(
  rows: readonly DefaultApp[],
  locale: string,
  labelFor: (group: "web" | "mail") => string,
) {
  // Localize case for human names. Technical identifiers like IMAGE/TIFF
  // need the same spelling in every locale. Keep all originals for display.
  const nameKey = (value: string) => value.normalize("NFC").toLocaleLowerCase(locale).normalize("NFC");
  const typeKey = (value: string) => value.normalize("NFC").toLowerCase().normalize("NFC");
  const entries = rows.map(row => ({
    row,
    canonical: row.fileKind,
    name: nameKey(row.group === "file" ? row.name ?? "" : labelFor(row.group)),
    type: typeKey(row.fileKind),
    extensions: row.extensions.map(typeKey),
  }));

  return (query: string, selectedKind?: string) => {
    const term = query.trim();
    const name = nameKey(term);
    const type = typeKey(term);
    const dotted = type.startsWith(".");
    const extension = dotted ? type.slice(1) : type;
    const matches = entries.filter(entry =>
      (!dotted && (entry.name.includes(name) || entry.type.includes(type))) ||
      (extension.length > 0 && entry.extensions.some(ext => ext.includes(extension)))
    );
    // A filter can hide the selection. Resolve it against the complete
    // current list so a refresh never retains an old app or preference.
    return {
      rows: matches.map(entry => entry.row),
      selected: entries.find(entry => entry.canonical === selectedKind)?.row,
    };
  };
}
