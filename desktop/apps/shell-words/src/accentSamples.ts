// Accents for the letters that the canvas shows, written by hand for the design round (T2699). The true lists,
// by language, are T2693's.

export const ACCENTS: Readonly<Record<string, readonly string[]>> = {
  a: ["à", "á", "â", "ä", "æ", "ã", "å", "ā"],
  c: ["ç", "ć", "č"],
  e: ["è", "é", "ê", "ë", "ē", "ė", "ę"],
  i: ["î", "ï", "í", "ī", "į", "ì"],
  n: ["ñ", "ń"],
  o: ["ô", "ö", "ò", "ó", "œ", "ø", "ō", "õ"],
  s: ["ß", "ś", "š"],
  u: ["û", "ü", "ù", "ú", "ū"],
  y: ["ÿ", "ý"],
  E: ["È", "É", "Ê", "Ë", "Ē", "Ė", "Ę"],
};

/** A language's own come first. */
export const FRENCH_E = ["é", "è", "ê", "ë", "ē", "ė", "ę"];
export const POLISH_E = ["ę", "è", "é", "ê", "ë", "ē", "ė"];
export const SPANISH_N = ["ñ", "ń"];
export const FRENCH_A = ["à", "â", "æ", "á", "ä", "ã", "å", "ā"];
export const VIETNAMESE_A = ["à", "á", "ả", "ã", "ạ", "ă", "â", "ằ", "ắ", "ầ", "ấ"];
