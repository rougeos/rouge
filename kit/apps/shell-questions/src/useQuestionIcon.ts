// The icon of the app that a question is about, by the app's id, from what the system says is
// installed: undefined for an app with none, and until that is known.
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface QuestionIconController {
  readonly icon: AppIconFile | undefined;
}

//
// Controller.
//

export const useQuestionIcon = controller(function useQuestionIcon(id: string): QuestionIconController {
  const installed = useSystemValue(apps.names);
  return { icon: installed.kind === "value" ? installed.value.icons.get(id) : undefined };
});
