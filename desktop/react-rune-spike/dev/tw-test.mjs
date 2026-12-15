// Quick check of the Tailwind resolver and transform:  node dev/tw-test.mjs [classes...]
import { createResolver } from "tailwind-rune/resolve";
import { transformSource, formatDiagnostic } from "tailwind-rune/transform";

const resolver = await createResolver({ cssFile: new URL("../app/src/app.css", import.meta.url).pathname });
const lists = process.argv.length > 2 ? [process.argv.slice(2)] : [
  ["px-4", "py-2", "rounded-lg", "bg-red-500/50", "text-sm", "font-semibold", "flex", "items-center", "gap-2.5"],
  ["bg-surface", "text-ink", "dark:bg-black", "hover:bg-raised", "active:scale-95", "focus-visible:ring-2", "ring-accent", "disabled:opacity-40"],
  ["w-[420px]", "bg-[#f25966]", "shadow-lg", "shadow-black/20", "transition", "duration-300", "ease-out", "translate-x-2", "rotate-45", "backdrop-blur-md"],
  ["bg-linear-to-r", "from-pink-500", "to-violet-500", "rounded-t-xl", "sm:px-8", "md:flex-row", "group-hover:bg-red-500", "peer-checked:bg-red-500"],
  ["animate-spin", "spring-bouncy", "enter-scale", "exit-fade", "z-10", "uppercase", "space-x-2", "bogus-class", "absolute", "top-2", "left-4", "tracking-tight", "leading-6", "truncate", "line-clamp-2"],
];
for (const l of lists) {
  const { style, issues } = resolver.resolveClasses(l);
  console.log(l.join(" "));
  console.log("  ->", JSON.stringify(style));
  for (const i of issues) console.log("    ", i.level, i.cls, "-", i.message);
}

const src = `import { cn } from "./cn";
export function Row({ done, title, className }: any) {
  const card = tw\`rounded-xl p-4\`;
  return (
    <view className="flex items-center gap-2 px-3 h-10 rounded-lg hover:bg-raised">
      <view className={cn("size-4 rounded border", done && "bg-accent border-accent")} />
      <text className={\`text-sm \${done ? "text-muted" : "text-ink"} truncate\`}>{title}</text>
      <view className={className} />
      <view className={\`px-\${3}\`} />
      <Button className="mt-2" />
    </view>
  );
}`;
const out = transformSource(src, "/app/src/Row.tsx", resolver);
console.log(out.code);
for (const d of out.diagnostics) console.log(formatDiagnostic(d));
