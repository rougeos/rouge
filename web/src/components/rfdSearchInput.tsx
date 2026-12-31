import {Button as BaseButton} from "@base-ui/react/button";
import {Input as BaseInput} from "@base-ui/react/input";
import type {ChangeEvent, FC} from "react";
import tiwi from "tiwi";
import {useRfdsTranslations} from "../i18n/messages/rfds";

//
// Props.
//

interface RfdSearchInputProps {
  readonly value: string;
  readonly onChange: (nextValue: string) => void;
}

//
// Style.
//

const FieldWrapper = tiwi.div`
  relative
  flex
  w-full
  items-center
`;

const SearchIcon = tiwi.svg`
  text-secondary-solid
  pointer-events-none
  absolute
  start-3
  h-4
  w-4
`;

const StyledInput = tiwi(BaseInput)`
  border-line-1
  bg-surface-1
  text-primary
  placeholder:text-secondary
  hover:border-line-2
  focus-visible:ring-focus-ring
  min-h-11
  w-full
  rounded-lg
  border
  py-2
  ps-9
  pe-9
  text-sm
  transition-colors

  focus-visible:ring-2
  focus-visible:outline-none
  sm:min-h-10
`;

const ClearButton = tiwi(BaseButton)`
  text-secondary
  hover:bg-fill-1
  hover:text-primary
  focus-visible:ring-focus-ring
  absolute
  end-1.5
  inline-flex
  h-8
  w-8
  items-center
  justify-center
  rounded-md

  transition-colors
  focus-visible:ring-2
  focus-visible:outline-none
`;

const ClearIcon = tiwi.svg`
  h-3.5
  w-3.5
`;

//
// Component.
//

export const RfdSearchInput: FC<RfdSearchInputProps> = props => {
  const {value, onChange} = props;
  const t = useRfdsTranslations();

  const handleChange = (event: ChangeEvent<HTMLInputElement>): void => {
    onChange(event.target.value);
  };

  return (
    <FieldWrapper>
      <SearchIcon
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.75}
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        <circle cx="11" cy="11" r="7" />
        <line x1="20" y1="20" x2="16.65" y2="16.65" />
      </SearchIcon>

      <StyledInput
        type="search"
        value={value}
        onChange={handleChange}
        placeholder={t("rfds.filter.searchPlaceholder")}
        aria-label={t("rfds.filter.searchLabel")}
      />

      {value.length > 0 ? (
        <ClearButton
          type="button"
          aria-label={t("rfds.filter.clearSearch")}
          onClick={() => onChange("")}
        >
          <ClearIcon
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            aria-hidden="true"
          >
            <line x1="6" y1="6" x2="18" y2="18" />
            <line x1="18" y1="6" x2="6" y2="18" />
          </ClearIcon>
        </ClearButton>
      ) : undefined}
    </FieldWrapper>
  );
};
