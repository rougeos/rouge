// The keys of an inline `style`: those of the core's `Style` (crates/core/src/style.rs). The core
// drops any other without a word (`top`, `inset`), so in development it is named here (T1944).
// test/style-keys.test.mjs holds these lists equal to that struct.
import { log } from "./platform.ts";

/** The keys that hold a value. */
const VALUES =
  "dir wrap items justify self w h min_w max_w min_h max_h grow shrink basisAuto aspect pt pr pb pl mt mr mb ml " +
  "gap abs hidden fill grad radius corners curve cornerSmoothing bw bws bc bstyle opacity shadow blur " +
  "bblur bsat rot rotateX rotateY perspective transformOrigin scale scaleX scaleY off clip ring bar_top " +
  "bar_bottom bar_start bar_end bar_edge bar_corners bounce_x bounce_y fade fade_s fade_e fade_share " +
  "fade_min_s fade_min_e fade_reveal_s fade_reveal_e fade_inset_s fade_inset_e edge_fade edge_fade_s " +
  "edge_fade_e edge_fade_t edge_fade_b edge_fade_inset_s edge_fade_inset_e edge_fade_inset_t " +
  "edge_fade_inset_b edge_fade_band_s edge_fade_band_e edge_fade_band_t edge_fade_band_b " +
  "edge_fade_band_from_s edge_fade_band_from_e edge_fade_band_from_t edge_fade_band_from_b size weight " +
  "lh lhr tracking color italic mono face liga tabular ul align truncate truncate_fade wrap_text wrap_style lines " +
  "select cursor caret ph sel motion presence enter enter_delay exit exit_delay child_exit blur_fade " +
  "blur_trail loop arc group ring_off";

/** The keys that hold a style themselves: what applies in one state, appearance or width. */
const PARTS =
  "hover press group_press adjacent_press group_focus_visible focus focus_visible open checked selected " +
  "highlighted invalid disabled dark inactive translucent sm md lg xl xxl";

const said = new Set<string>();
// Made at the first call, so that a production bundle, which calls nothing here, holds none of it.
let values: Set<string> | undefined;
let parts: Set<string> | undefined;

/** Names each key of `style` that the core does not know, once for each kind of element. */
export function sayUnknownStyleKeys(type: string, style: Readonly<Record<string, unknown>>, testID: unknown, within = "") {
  values ??= new Set(VALUES.split(" "));
  parts ??= new Set(PARTS.split(" "));
  for (const key in style) {
    const value = style[key];
    if (value === undefined) continue;
    if (parts.has(key)) {
      if (value) sayUnknownStyleKeys(type, value as Record<string, unknown>, testID, `${within}${key}.`);
    } else if (!values.has(key)) {
      const name = within + key;
      if (said.has(`${type} ${name}`)) continue;
      said.add(`${type} ${name}`);
      const which = testID == null ? "" : ` testID="${String(testID)}"`;
      log(`[react] <${type}${which}>: "${name}" is not a style key and is ignored (kit/docs/protocol.md lists them)`);
    }
  }
}
