import { readFile } from "node:fs/promises";
import { render, ShellSurface } from "@rouge-kit/react";
import { computer, network } from "@rouge-kit/system";
import { ComputerSetup } from "./computerSetup.tsx";
import { computerDraft, installerSuggestions } from "./computerAnswers.ts";

// The stick and Personal setup in a signed-in session each have a program of their own.
if (process.env.ROUGE_SETUP !== "computer") {
  process.exit(1);
}

const text = await readFile("/run/rouge/setup/suggestions.json", "utf8").catch(() => undefined);
render(
  <ShellSurface name="setup" level="aboveAll" keyboard="whileShown">
    <ComputerSetup draft={computerDraft()} suggestions={installerSuggestions(text)} settings={computer} network={network} />
  </ShellSurface>,
);
