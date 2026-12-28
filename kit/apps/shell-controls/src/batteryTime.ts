// A battery's time left, or until full, in words: the column's tile and the bar's menu say it alike.
import { t, type Msg } from "@rouge-kit/intl";

export function batteryTime(seconds: number): Msg {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return hours === 0 ? t`${minutes} min`
    : minutes === 0 ? t`${hours} h`
    : t`${hours} h ${minutes} min`;
}
