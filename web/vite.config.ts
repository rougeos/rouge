import {cloudflare} from "@cloudflare/vite-plugin";
import tailwindcss from "@tailwindcss/vite";
import {tanstackStart} from "@tanstack/react-start/plugin/vite";
import viteReact from "@vitejs/plugin-react";
import {defineConfig} from "vite-plus";
import {rfdsPlugin} from "./scripts/rfds-vite-plugin.mjs";

const generated = [
  "**/.yarn/**",
  "**/dist/**",
  ".wrangler/**",
  ".tanstack/**",
  "src/generated/**",
  "src/routeTree.gen.ts",
  "src/shots/manifest.ts",
];

export default defineConfig({
  fmt: {
    printWidth: 80,
    bracketSpacing: false,
    arrowParens: "avoid",
    trailingComma: "es5",
    sortImports: {newlinesBetween: false},
    sortTailwindcss: {preserveWhitespace: true, functions: ["tiwi"]},
    ignorePatterns: [
      ...generated,
      "**/*.json",
      "**/*.jsonc",
      "**/*.md",
      "**/*.css",
      "**/*.html",
      "**/*.yml",
      "**/yarn.lock",
    ],
  },
  lint: {
    ignorePatterns: generated,
    categories: {correctness: "error"},
    options: {typeAware: true, typeCheck: true},
    rules: {
      curly: "error",
      eqeqeq: "error",
      "no-promise-executor-return": "error",
      "no-unused-vars": [
        "error",
        {
          fix: {imports: "safe-fix"},
          argsIgnorePattern: "^_",
          varsIgnorePattern: "^_",
          caughtErrorsIgnorePattern: "^_",
        },
      ],
      "typescript/no-explicit-any": "error",
      "typescript/no-misused-promises": "error",
      "typescript/switch-exhaustiveness-check": "error",
    },
    overrides: [
      {
        files: ["**/*.{jsx,tsx}", "**/hooks/**", "**/use*.{js,jsx,ts,tsx}"],
        plugins: ["jsx-a11y", "react"],
        rules: {
          "react/exhaustive-deps": "error",
          "react/globals": "error",
          "react/immutability": "error",
          "react/incompatible-library": "error",
          "react/no-unstable-nested-components": "error",
          "react/purity": "error",
          "react/refs": "error",
          "react/rules-of-hooks": "error",
          "react/set-state-in-effect": "error",
          "react/static-components": "error",
        },
      },
      {
        files: ["**/*.{test,spec}.{js,jsx,ts,tsx}"],
        plugins: ["vitest"],
        rules: {"vitest/valid-expect": "error"},
      },
    ],
  },
  test: {include: ["test/**/*.test.ts"]},
  plugins: process.env.VITEST
    ? []
    : [
        rfdsPlugin(),
        cloudflare({viteEnvironment: {name: "ssr"}}),
        tailwindcss(),
        tanstackStart(),
        viteReact(),
      ],
});
