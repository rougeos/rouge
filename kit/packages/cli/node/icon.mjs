// An app's icon (`kit.icon`), as `kit-react package` and `kit-react service-files` hand it over: the
// one drawing the app has in its folder, at the place where every desktop looks for the icon named
// `<id>`, which is what both commands write as the desktop entry's `Icon=`.
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { resolve, sep } from "node:path";

/** Where the icon of the app `id` is, under a folder of data (/usr/share, a Flatpak's export/share). */
export const iconPath = (id) => `icons/hicolor/scalable/apps/${id}.svg`;

/** The icon's drawing: a square SVG inside the app's folder. */
export function readIcon(dir, icon) {
  const file = resolve(dir, icon);
  if (!existsSync(file)) throw new Error(`kit.icon: ${icon} is not there`);
  if (!realpathSync(file).startsWith(realpathSync(dir) + sep)) throw new Error(`kit.icon: ${icon} is outside the app's folder`);
  const drawing = readFileSync(file);
  if (!isSvg(drawing)) throw new Error(`kit.icon: ${icon} is not an SVG drawing`);
  // Flatpak's export refuses an icon that is not square (seen, 1.18.6).
  if (!isSquare(drawing)) throw new Error(`kit.icon: ${icon} is not square: its <svg> gives a width and a height that are equal, or a viewBox whose sides are`);
  return drawing;
}

const isSvg = (bytes) => /^\uFEFF?\s*(<\?xml[^>]*\?>\s*)?(<!--[\s\S]*?-->\s*)*<svg[\s>]/.test(bytes.toString("utf8"));

/** Whether a drawing's own `<svg>` says it is square: by its width and height when it has both,
 *  and by its viewBox when it has one. */
function isSquare(bytes) {
  const tag = /<svg[\s>][^>]*/.exec(bytes.toString("utf8"))[0];
  const of = (name) => new RegExp(`\\s${name}\\s*=\\s*["']([^"']*)["']`).exec(tag)?.[1].trim();
  const [width, height] = [of("width"), of("height")];
  const box = of("viewBox")?.split(/[\s,]+/).map(Number);
  if (width !== height || (width === undefined && !box)) return false;
  return !box || (box.length === 4 && box[2] > 0 && box[2] === box[3]);
}
