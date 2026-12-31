import { t } from "@rouge-kit/intl";
import { bookOpen, camera, codeXml, gamepad2, listTodo, music, palette, wrench } from "@rouge-kit/icons";

export const categories = [
  { id: "create", label: t`Graphics & Design`, icon: palette },
  { id: "photos", label: t`Photo & Video`, icon: camera },
  { id: "music", label: t`Music & Audio`, icon: music },
  { id: "work", label: t`Productivity`, icon: listTodo },
  { id: "learn", label: t`Education`, icon: bookOpen },
  { id: "games", label: t`Games`, icon: gamepad2 },
  { id: "code", label: t`Developer Tools`, icon: codeXml },
  { id: "tools", label: t`Utilities`, icon: wrench },
];

// Sample editorial collections, in the order of the sidebar.
export const selections = [
  { title: t`A Designer’s Toolkit`, summary: t`From a rough sketch to a finished poster.` },
  { title: t`Behind the Lens`, summary: t`Capture a scene, refine the colors and make the final cut.` },
  { title: t`Build a Home Studio`, summary: t`Lay down a beat, find a harmony and record a set.` },
  { title: t`A More Organized Week`, summary: t`Keep notes, budgets and deadlines under control.` },
  { title: t`10 Apps for Students`, summary: t`Tools for research, revision and life on campus.` },
  { title: t`Games for a Rainy Day`, summary: t`Unwind with a quiet puzzle or a new adventure.` },
  { title: t`From Code to Release`, summary: t`Edit, debug and share your next project.` },
  { title: t`Small Tools for Daily Tasks`, summary: t`Quick conversions, clocks and desktop essentials.` },
];
