// Prints what this framework serves, as `1.0-1.7`: the value of `serves` in the metadata of the
// framework's Flatpak extension (docs/interface-number.md, "Before the download"). The base system's
// element runs it on the commit it builds the extension from. It needs Node and nothing installed.
//
//   node kit/packages/cli/interface/serves.mjs
import { served } from "../node/interface-line.mjs";

console.log(served());
