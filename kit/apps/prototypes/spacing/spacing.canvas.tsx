// The spacing comparison (T454, stage 1): today's spacing and the four scales proposed in
// kit/docs/proposals/spacing.md, on five screens, with a switch between them. The hidden entries
// draw each set without the switch being pressed, for the pictures the proposal is judged by.
import { entry } from "@rouge-kit/canvas";
import { SpacingPage } from "./spacingPage.tsx";

//
// Constants.
//

const OPTIONS = { group: "Foundations/Spacing", size: [1900, 1096] as [number, number], background: "sunken" as const, padding: 24 };
const LAB = { ...OPTIONS, group: "Lab/Spacing", hidden: true };

//
// Entries.
//

export const SpacingCompare = entry("Spacing: one scale (compare)", () => <SpacingPage defaultSet="d" />, OPTIONS);

export const SpacingToday = entry("Spacing: today", () => <SpacingPage defaultSet="today" />, LAB);
export const SpacingA = entry("Spacing: scale A", () => <SpacingPage defaultSet="a" />, LAB);
export const SpacingB = entry("Spacing: scale B", () => <SpacingPage defaultSet="b" />, LAB);
export const SpacingC = entry("Spacing: scale C", () => <SpacingPage defaultSet="c" />, LAB);
export const SpacingD = entry("Spacing: scale D", () => <SpacingPage defaultSet="d" />, LAB);
export const SpacingD24 = entry("Spacing: scale D, edge 24", () => <SpacingPage defaultSet="d24" />, LAB);
