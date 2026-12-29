// For typing_item.py, loaded with NODE_OPTIONS=--require, which reaches the thread of the app's JavaScript: the
// German name of one keyboard layout, in the place of the system's translations, which the runners do not have.
const promises = require("node:fs/promises");
const { compiledTranslations } = require("../../../../../kit/packages/system/test/compiledTranslations.mjs");

const { readFile } = promises;
const german = compiledTranslations({ "English (US)": "Englisch (USA)" });
promises.readFile = async (path, ...rest) => (path === "/usr/share/locale/de/LC_MESSAGES/xkeyboard-config-2.mo" ? german : readFile(path, ...rest));
