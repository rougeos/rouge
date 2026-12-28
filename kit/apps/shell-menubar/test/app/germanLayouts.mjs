// The German name of one keyboard layout, for typing_item.py: loaded into the desktop's program before its own
// code, in the place of the system's translations, which the runners do not have.
import promises from "node:fs/promises";
import { compiledTranslations } from "../../../../packages/system/test/compiledTranslations.mjs";

const { readFile } = promises;
const german = compiledTranslations({ "English (US)": "Englisch (USA)" });
promises.readFile = async (path, ...rest) => (path === "/usr/share/locale/de/LC_MESSAGES/xkeyboard-config-2.mo" ? german : readFile(path, ...rest));
