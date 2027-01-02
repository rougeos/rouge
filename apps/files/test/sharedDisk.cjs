// For check.py, where the disk it runs on cannot share data (ext4): stands in for one that can, as
// btrfs does (T3189). Every copy is made as ever. Only the native module's answer says that the data
// was shared, and takes a moment, so that a folder's copy is long enough to be looked at.
const Module = require("node:module");

const load = Module._extensions[".node"];
Module._extensions[".node"] = (module, file) => {
  load(module, file);
  const copy = module.exports.copyWithoutReplacing;
  if (!copy) return;
  module.exports.copyWithoutReplacing = async (...given) => {
    await new Promise(resolve => setTimeout(resolve, 2));
    const answer = await copy(...given);
    return answer.kind === "copied" ? { ...answer, isShared: true, completedBytes: 0 } : answer;
  };
};
