import {Toggle} from "@base-ui/react/toggle";
import {ToggleGroup} from "@base-ui/react/toggle-group";
import type {FC} from "react";
import tiwi from "tiwi";
import {useRfdsTranslations} from "../i18n/messages/rfds";
import type {RfdsKey} from "../i18n/messages/rfds";
import {isValidRfdStatusFilter} from "../lib/rfds";
import type {RfdStatusCounts, RfdStatusFilterValue} from "../lib/rfds";

//
// Constants.
//

const OPTION_KEYS: Record<RfdStatusFilterValue, RfdsKey> = {
  all: "rfds.status.all",
  decided: "rfds.status.decided",
  refined: "rfds.status.refined",
  superseded: "rfds.status.superseded",
  reversed: "rfds.status.reversed",
};

//
// Props.
//

interface RfdStatusFilterProps {
  readonly value: RfdStatusFilterValue;
  readonly counts: RfdStatusCounts;
  readonly onChange: (nextStatus: RfdStatusFilterValue) => void;
}

//
// Style.
//

const Track = tiwi(ToggleGroup)`
  border-line-0
  bg-fill-1
  inline-flex
  flex-wrap
  items-center
  gap-0.5
  rounded-lg
  border
  p-0.5
`;

const Segment = tiwi(Toggle)`
  text-secondary
  hover:text-primary
  data-[pressed]:bg-material-segment
  data-[pressed]:text-primary
  focus-visible:ring-focus-ring
  inline-flex
  min-h-9
  items-center
  gap-1.5
  rounded-md
  px-2.5
  py-1
  text-xs

  font-medium
  transition-colors
  focus-visible:ring-2

  focus-visible:outline-none
  data-[pressed]:shadow-xs
  sm:min-h-8
`;

const Count = tiwi.span`
  text-code-xs
  text-secondary-solid
  font-mono
  tabular-nums
`;

//
// Component.
//

function getCountForOption(
  option: RfdStatusFilterValue,
  counts: RfdStatusCounts
): number {
  if (option === "all") {
    return counts.total;
  }
  return counts[option];
}

export const RfdStatusFilter: FC<RfdStatusFilterProps> = props => {
  const {value, counts, onChange} = props;
  const t = useRfdsTranslations();

  const options: readonly RfdStatusFilterValue[] =
    counts.reversed > 0
      ? ["all", "decided", "refined", "superseded", "reversed"]
      : ["all", "decided", "refined", "superseded"];

  const handleValueChange = (nextValues: readonly string[]): void => {
    const selected = nextValues[0];
    if (selected !== undefined && isValidRfdStatusFilter(selected)) {
      onChange(selected);
    }
  };

  return (
    <Track
      aria-label={t("rfds.filter.statusGroup")}
      value={[value]}
      onValueChange={handleValueChange}
    >
      {options.map(option => (
        <Segment key={option} value={option}>
          <span>{t(OPTION_KEYS[option])}</span>
          <Count>{getCountForOption(option, counts)}</Count>
        </Segment>
      ))}
    </Track>
  );
};
