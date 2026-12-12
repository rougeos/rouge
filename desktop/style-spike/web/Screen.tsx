// The same test screen as crates/style-demo/src/screen.rs, in TSX, with the same class
// strings. Copied into the React spike (app/style/) to run on its Blitz renderer.
import { useState } from "react";

const BTN_PRIMARY = "rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-fg shadow-sm transition-colors duration-150 hover:bg-primary-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed";
const BTN_SECONDARY = "rounded-lg border border-border bg-surface px-4 py-2 text-sm font-medium text-fg hover:bg-fg/5 active:bg-fg/10 focus-visible:ring-2 focus-visible:ring-primary";
const CARD = "rounded-xl border border-border bg-surface p-5 shadow-md";
const CARD_TITLE = "mb-3 text-xs font-semibold uppercase tracking-widest text-muted";

export function Screen({ initialDark = false }: { initialDark?: boolean }) {
  const [dark, setDark] = useState(initialDark);
  const theme = dark ? "dark" : "light";
  return (
    <div id="root" className={`${theme} min-h-screen bg-bg p-6 font-sans text-fg`}>
      <div className="mx-auto flex max-w-6xl flex-col gap-5">
        <div className="flex items-center justify-between gap-4">
          <div>
            <h1 id="title" className="text-3xl font-bold tracking-tight">Utility classes on Blitz</h1>
            <p className="text-sm text-muted">Every style on this screen is a utility class. No CSS file was written by hand.</p>
          </div>
          <button id="toggle" className={`${BTN_SECONDARY} rounded-full`} onClick={() => setDark(!dark)}>
            {dark ? "Light theme" : "Dark theme"}
          </button>
        </div>
        <div className="grid grid-cols-3 gap-5">
          <div id="card" className={CARD}>
            <h2 className="mb-2 text-xl font-semibold">Card heading</h2>
            <p className="text-sm leading-relaxed text-muted">
              Body text in the muted colour, relaxed leading. The buttons below have hover, focus-visible, active and disabled states.
            </p>
            <div className="mt-4 flex flex-wrap gap-2">
              <button id="btn-primary" className={BTN_PRIMARY}>Primary</button>
              <button id="btn-secondary" className={BTN_SECONDARY}>Secondary</button>
              <button id="btn-disabled" className={BTN_PRIMARY} disabled>Disabled</button>
            </div>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Form row</p>
            <label className="mb-1 block text-sm font-medium" htmlFor="email">Email</label>
            <div className="flex gap-2">
              <input id="email" className="min-w-0 flex-1 rounded-md border border-border bg-bg px-3 py-2 text-sm placeholder:text-muted focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/30" placeholder="you@example.org" />
              <button className={BTN_PRIMARY}>Join</button>
            </div>
            <p className="mt-2 text-xs text-danger">Helper text in the danger colour.</p>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Spacing and sizing</p>
            <div className="flex items-end gap-2">
              {["size-2", "size-4", "size-6", "size-8", "size-12", "size-16"].map((s) => (
                <div key={s} className={`${s} rounded-sm bg-accent`} />
              ))}
            </div>
            <div className="mt-3 space-y-1">
              <div id="bar" className="h-2 w-8 rounded-full bg-accent/70" />
              <div className="h-2 w-16 rounded-full bg-accent/70" />
              <div className="h-2 w-32 rounded-full bg-accent/70" />
              <div className="h-2 w-1/2 rounded-full bg-accent/70" />
              <div className="h-2 w-full rounded-full bg-accent/70" />
            </div>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Typography</p>
            <p className="text-xs">text-xs 12px</p>
            <p className="text-sm">text-sm 14px</p>
            <p className="text-base">text-base 16px</p>
            <p className="text-lg">text-lg 18px</p>
            <p className="text-2xl">text-2xl 24px</p>
            <div className="mt-2 flex flex-wrap gap-x-3 text-sm">
              <span className="font-light">light</span>
              <span className="font-normal">normal</span>
              <span className="font-medium">medium</span>
              <span className="font-semibold">semibold</span>
              <span className="font-bold">bold</span>
              <span className="italic">italic</span>
              <span className="underline decoration-primary decoration-2 underline-offset-4">underline</span>
              <span className="font-mono">mono</span>
            </div>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Colours</p>
            <div className="grid grid-cols-6 gap-2">
              {["bg-primary", "bg-accent", "bg-success", "bg-warning", "bg-danger", "bg-muted", "bg-rose-500", "bg-sky-500",
                "bg-emerald-500", "bg-amber-400", "bg-primary/40", "bg-linear-to-r from-primary to-accent"].map((c) => (
                <div key={c} className={`h-8 rounded-md ${c}`} />
              ))}
            </div>
            <div className="mt-3 rounded-md bg-white p-2 text-sm text-black dark:bg-black dark:text-white">dark: variant flips this box</div>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Borders, radii, shadows, opacity</p>
            <div className="flex gap-2">
              <div className="size-10 rounded-none border-2 border-accent" />
              <div className="size-10 rounded-md border-2 border-dashed border-accent" />
              <div className="size-10 rounded-xl border-4 border-dotted border-accent" />
              <div className="size-10 rounded-full border border-accent ring-2 ring-primary ring-offset-2" />
              <div className="size-10 rounded-lg border-t-4 border-primary bg-primary/10" />
            </div>
            <div className="mt-4 flex gap-3">
              <div className="size-10 rounded-lg bg-surface shadow-sm" />
              <div className="size-10 rounded-lg bg-surface shadow-md" />
              <div className="size-10 rounded-lg bg-surface shadow-xl" />
              <div className="size-10 rounded-lg bg-surface shadow-2xl" />
              <div className="size-10 rounded-lg bg-surface shadow-lg shadow-primary/40" />
            </div>
            <div className="mt-4 flex gap-2">
              <div className="size-6 rounded bg-fg opacity-25" />
              <div className="size-6 rounded bg-fg opacity-50" />
              <div className="size-6 rounded bg-fg opacity-75" />
              <div className="size-6 rounded bg-fg" />
            </div>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Transition and truncation</p>
            <div id="lift" className="rounded-lg border border-border bg-bg p-3 text-sm shadow-sm transition-all duration-300 hover:-translate-y-1 hover:shadow-xl">
              Hover me: I lift and my shadow grows over 300 ms.
            </div>
            <p className="mt-3 w-48 truncate text-sm">A long single line that is cut off with an ellipsis at the end</p>
            <p className="mt-2 line-clamp-2 text-sm text-muted">
              A paragraph clamped to two lines. It goes on long enough to need a third and a fourth line in a card this wide, so the clamp has something to cut.
            </p>
          </div>
          <div className={CARD}>
            <p className={CARD_TITLE}>Grid</p>
            <div className="grid grid-cols-3 gap-2">
              {[1, 2, 3, 4, 5, 6].map((i) => (
                <div key={i} className="rounded-md bg-accent/15 p-2 text-center text-sm">{i}</div>
              ))}
            </div>
            <p className="mt-3 text-xs text-muted">1 column, md: 2, xl: 4 (viewport)</p>
            <div id="responsive" className="mt-1 grid grid-cols-1 gap-1 md:grid-cols-2 xl:grid-cols-4">
              {[1, 2, 3, 4].map((i) => (
                <div key={i} className="rounded bg-success/20 p-1 text-center text-xs">r{i}</div>
              ))}
            </div>
          </div>
          <div className={`${CARD} @container`}>
            <p className={CARD_TITLE}>Container query</p>
            <div id="cq" className="flex flex-col gap-2 @xs:flex-row">
              <div className="flex-1 rounded bg-warning/20 p-2 text-xs">Column below 20rem of container width</div>
              <div className="flex-1 rounded bg-warning/20 p-2 text-xs">Row from 20rem (@xs)</div>
            </div>
            <ul className="mt-3 divide-y divide-border text-sm">
              <li className="py-1">divide-y between</li>
              <li className="py-1">list items</li>
              <li className="py-1">with a border colour token</li>
            </ul>
          </div>
        </div>
      </div>
    </div>
  );
}
