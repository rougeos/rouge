// The minimal app has no data sources; the build still requires this module and its two exports.
import type { Answer } from './app.contract.d.ts';

export const grants = '';

export const answer: Answer = (source) => {
  throw new Error(`no data source ${String(source)}`);
};
