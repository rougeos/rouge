// The design tokens (kit/design/tokens.md, theme.css) as entries. Switch light and dark with the
// stage's Appearance control (or D) to see both values of every colour.
import type { ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";

// Classes are written out in full: the style compiler resolves them at build time.

function Swatch({ name, note, className }: { name: string; note?: string; className?: string }) {
  return (
    <view className="flex flex-col gap-1.5 w-28">
      <view className="h-14 rounded-lg border border-line-1 bg-surface-1" style={{ clip: true }}>
        <view className={className} style={{ w: "full", h: "full" }} />
      </view>
      <text className="text-xs text-primary">{name}</text>
      {note ? <text className="text-xs text-tertiary">{note}</text> : null}
    </view>
  );
}

function Row({ title, children }: { title: string; children: ReactNode }) {
  return (
    <view className="flex flex-col gap-2">
      <text className="text-xs font-medium text-secondary">{title}</text>
      <view className="flex flex-row flex-wrap gap-4">{children}</view>
    </view>
  );
}

export const Colours = entry("Colors", () => (
  <view className="flex flex-col gap-6">
    <Row title="Surfaces">
      <Swatch name="surface-1" note="content" className="bg-surface-1" />
      <Swatch name="surface-2" note="fields, dialogs" className="bg-surface-2" />
      <Swatch name="surface-3" note="wells" className="bg-surface-3" />
      <Swatch name="frosted-1" note="bars, 80%" className="bg-frosted-1" />
      <Swatch name="frosted-2" note="popups, 80%" className="bg-frosted-2" />
    </Row>
    <Row title="Fills: rest, hover, pressed, pressed-selected">
      <Swatch name="fill-1" className="bg-fill-1" />
      <Swatch name="fill-2" className="bg-fill-2" />
      <Swatch name="fill-3" className="bg-fill-3" />
      <Swatch name="fill-4" className="bg-fill-4" />
    </Row>
    <Row title="Lines">
      <Swatch name="line-0" note="separators" className="bg-line-0" />
      <Swatch name="line-1" note="hairlines" className="bg-line-1" />
      <Swatch name="line-2" note="emphasis" className="bg-line-2" />
      <Swatch name="line-3" note="strongest" className="bg-line-3" />
    </Row>
    <Row title="Accent, inverse">
      <Swatch name="accent" className="bg-accent" />
      <Swatch name="accent-active" className="bg-accent-active" />
      <Swatch name="focus-ring" className="bg-focus-ring" />
      <Swatch name="selection" className="bg-selection" />
      <Swatch name="inverse" className="bg-inverse" />
      <Swatch name="on-inverse" className="bg-on-inverse" />
      <Swatch name="on-accent" className="bg-on-accent" />
    </Row>
    <Row title="Status, notice, scrim">
      <Swatch name="positive" className="bg-positive" />
      <Swatch name="danger" className="bg-danger" />
      <Swatch name="warning" className="bg-warning" />
      <Swatch name="status-violet" className="bg-status-violet" />
      <Swatch name="notice-fill" className="bg-notice-fill" />
      <Swatch name="notice-line" className="bg-notice-line" />
      <Swatch name="notice-text" className="bg-notice-text" />
      <Swatch name="scrim" className="bg-scrim" />
    </Row>
  </view>
), { group: "Foundations/Color", size: "1280x800", padding: 32 });

function Ink({ name, className, solid }: { name: string; className?: string; solid?: boolean }) {
  return (
    <view className="flex flex-row items-center gap-4 h-8">
      <text className="text-xs text-tertiary w-36">{name}</text>
      <text className={className}>{solid ? "The quick brown fox, on an opaque surface" : "The quick brown fox jumps over the lazy dog"}</text>
    </view>
  );
}

export const TextLadder = entry("Text colors", () => (
  <view className="flex flex-row gap-8">
    <view className="flex flex-col p-4 rounded-xl bg-surface-1">
      <text className="text-xs font-medium text-secondary mb-2">Translucent, over any surface</text>
      <Ink name="primary" className="text-sm text-primary" />
      <Ink name="secondary" className="text-sm text-secondary" />
      <Ink name="tertiary" className="text-sm text-tertiary" />
    </view>
    <view className="flex flex-col p-4 rounded-xl bg-surface-2 border border-line-0">
      <text className="text-xs font-medium text-secondary-solid mb-2">Solid twins, on opaque surfaces</text>
      <Ink name="primary-solid" className="text-sm text-primary-solid" solid />
      <Ink name="secondary-solid" className="text-sm text-secondary-solid" solid />
      <Ink name="tertiary-solid" className="text-sm text-tertiary-solid" solid />
    </view>
  </view>
), { group: "Foundations/Color", background: "sunken" });

export const Specimen = entry("Specimen: Inter and Fira Code", () => (
  <view className="flex flex-col gap-5">
    <view className="flex flex-col gap-1">
      <text className="text-xs text-tertiary">Interface · Inter</text>
      <text className="text-xl font-semibold text-primary">Sphinx of black quartz, judge my vow</text>
      <text className="text-sm text-primary">ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789</text>
      <text className="text-sm text-primary">àéîõü ß Æ Ø Œ « » “ ” ‘ ’ – — … € £ ¥ ©</text>
      <text className="text-xs text-secondary">Il1| O0 rn m — 13 px, 18 px lines: the workhorse size of every control.</text>
    </view>
    <view className="flex flex-col gap-1 p-3 rounded-lg bg-surface-3">
      <text className="text-xs text-tertiary">Code · Fira Code, ligatures off</text>
      <text className="font-mono text-code-sm text-primary">{"=> -> <= >= != !== === :: <> </ /> || && ++ -- ** ..."}</text>
      <text className="font-mono text-code-sm text-primary">{"fn main() { let x = a != b && c >= d; }"}</text>
      <text className="font-mono text-code-sm text-primary">{"0O Il1| {} [] () ~ @ # $ % ^ & * _ + = \\ ; : ' \" , . ? /"}</text>
    </view>
  </view>
), { group: "Foundations/Type", size: "800x600", padding: 32 });

const SPACES = [["0.5", "w-0.5"], ["1", "w-1"], ["1.5", "w-1.5"], ["2", "w-2"], ["3", "w-3"], ["4", "w-4"], ["5", "w-5"], ["6", "w-6"], ["8", "w-8"], ["10", "w-10"], ["12", "w-12"], ["16", "w-16"], ["24", "w-24"]] as const;

export const Spacing = entry("Spacing", () => (
  <view className="flex flex-col gap-1.5">
    <SpaceBar label="0.5 · 2 px" className="h-3 w-0.5 bg-accent" />
    <SpaceBar label="1 · 4 px" className="h-3 w-1 bg-accent" />
    <SpaceBar label="1.5 · 6 px" className="h-3 w-1.5 bg-accent" />
    <SpaceBar label="2 · 8 px" className="h-3 w-2 bg-accent" />
    <SpaceBar label="3 · 12 px" className="h-3 w-3 bg-accent" />
    <SpaceBar label="4 · 16 px" className="h-3 w-4 bg-accent" />
    <SpaceBar label="5 · 20 px" className="h-3 w-5 bg-accent" />
    <SpaceBar label="6 · 24 px" className="h-3 w-6 bg-accent" />
    <SpaceBar label="8 · 32 px" className="h-3 w-8 bg-accent" />
    <SpaceBar label="10 · 40 px" className="h-3 w-10 bg-accent" />
    <SpaceBar label="12 · 48 px" className="h-3 w-12 bg-accent" />
    <SpaceBar label="16 · 64 px" className="h-3 w-16 bg-accent" />
    <SpaceBar label="24 · 96 px" className="h-3 w-24 bg-accent" />
    <text className="text-xs text-tertiary mt-2">{`${SPACES.length} steps of the 4 px unit, quarter steps where optics need them`}</text>
  </view>
), { group: "Foundations/Layout", size: "popup", background: "window", center: false });

function SpaceBar({ label, className }: { label: string; className?: string }) {
  return (
    <view className="flex flex-row items-center gap-3 h-4">
      <text className="text-xs text-secondary w-24">{label}</text>
      <view className={className} />
    </view>
  );
}

function Lift({ name, className }: { name: string; className?: string }) {
  return (
    <view className="flex flex-col items-center gap-3 w-36">
      <view className={className} />
      <text className="text-xs text-secondary">{name}</text>
    </view>
  );
}

export const Shadows = entry("Shadows", () => (
  <view className="flex flex-col gap-4">
    <view className="flex flex-row flex-wrap gap-8">
      <Lift name="shadow-xs · tooltip" className="h-20 w-32 rounded-xl bg-surface-1 shadow-xs" />
      <Lift name="shadow-sm · thumb" className="h-20 w-32 rounded-xl bg-surface-1 shadow-sm" />
      <Lift name="shadow-menu · menus" className="h-20 w-32 rounded-xl bg-surface-1 shadow-menu border-hairline border-line-1" />
      <Lift name="shadow-lg" className="h-20 w-32 rounded-xl bg-surface-1 shadow-lg" />
      <Lift name="shadow-window" className="h-20 w-32 rounded-xl bg-surface-1 shadow-window" />
      <Lift name="shadow-dialog" className="h-20 w-32 rounded-4xl bg-surface-1 shadow-dialog" />
      <Lift name="floating (hairline)" className="h-20 w-32 rounded-2xl bg-surface-1 shadow-dialog border-hairline border-line-2" />
    </view>
    <text className="text-xs text-tertiary">Two-part shadows draw their larger part only; shadow-floating's inset hairline is drawn as a 0.5 px border here.</text>
  </view>
), { group: "Foundations/Shadows", size: "800x600", background: "sunken", padding: 40 });
