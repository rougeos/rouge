// T1151's trial: stands for Task Manager. Asks every copy of Tasks to quit, with the real `quit`.
import { writeSync } from "node:fs";
import { Button } from "@rouge-kit/components";
import { render, Window } from "@rouge-kit/react";
import { apps, current, quit } from "@rouge-kit/system";
import { watch } from "../../../system/src/family.ts";
import { tiwi } from "@rouge-kit/style";

const Page = tiwi.view`
  flex
  flex-col
  items-start
  p-[20px]
`;

const say = (text: string) => writeSync(2, `TRIAL ${text}\n`);
const tasks = () => {
  const read = current(apps.copies);
  return read.kind === "value" ? read.value.copies.filter(copy => copy.id === "com.rougeos.Tasks") : [];
};
watch(apps.copies, () => say(`copies ${JSON.stringify(current(apps.copies))}`));

const ask = () => {
  const chosen = tasks();
  say(`pressed for ${chosen.length}`);
  void quit(chosen, (_, answering) => say(`kept ${answering}`)).then(said => say(`said ${said.join(" ")}`));
};

render(<Window title="trial"><Page><Button onPress={ask}>Quit</Button></Page></Window>);
