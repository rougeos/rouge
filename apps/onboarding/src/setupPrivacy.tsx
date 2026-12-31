import type { FC } from "react";
import { Column, List, Section, SectionPart, SectionRow, Switch, TextInput } from "@rouge-kit/components";
import { lockKeyhole } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { confirmPrivacy, type PrivacyDraft } from "./privacyAnswers.ts";
import { SetupPanel } from "./setupPanel.tsx";
import { usePrivacyCities } from "./usePrivacyCities.ts";

//
// Props.
//

interface SetupPrivacyProps {
  readonly value: PrivacyDraft;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly onChange: (value: PrivacyDraft) => void;
  readonly onBack: () => void;
  readonly onContinue?: () => void;
}

//
// Style.
//

const Cities = tiwi(Column)`
  h-[226px]
  shrink-0
  p-2
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const Hint = tiwi.text`
  mt-2
  text-[13px]
  leading-[16px]
  text-secondary-solid
  text-center
`;

//
// Component.
//

export const SetupPrivacy: FC<SetupPrivacyProps> = props => {
  const { value, isLarge, isStrong, onChange, onBack, onContinue } = props;
  const canContinue = confirmPrivacy(value) !== undefined;
  const query = canContinue ? "" : value.cityName;
  const { search } = usePrivacyCities(query);
  const items = search.kind === "value" ? search.cities.map(city => ({
    id: `city-${city.number}`,
    title: city.name,
    accessory: city.region ? t.string`${city.region}, ${city.countryName}` : city.countryName,
    isDisabled: search.isOutdated,
    place: city.place,
  })) : [];

  return (
    <SetupPanel
      page="privacy"
      icon={lockKeyhole}
      title={t`Privacy`}
      description={t`Choose what to share. You can turn everything off.`}
      isLarge={isLarge}
      isStrong={isStrong}
      onBack={onBack}
      onContinue={canContinue ? onContinue : undefined}
    >
      <Section>
        <SectionRow
          label={t`Location services`}
          detail={t`Rouge sends data to its servers to estimate your location.`}
          isLabelOfControl
        >
          <Switch
            label={t`Location services`}
            isChecked={value.isLocationOn}
            testID="setup-location"
            onChange={isLocationOn => onChange({ ...value, isLocationOn })}
          />
        </SectionRow>
        {!value.isLocationOn ? (
          <SectionRow label={t`City or town`} isLabelOfControl testID="setup-place-row">
            <TextInput
              label={t`City or town`}
              value={value.cityName}
              placeholder={t`Optional`}
              variant="row"
              spelling="off"
              testID="setup-place"
              onChange={cityName => onChange({ ...value, cityName, place: undefined })}
            />
          </SectionRow>
        ) : undefined}
        {query ? (
          <SectionPart testID="setup-place-results">
            <Cities>
              <List
                label={t`City or town`}
                items={items}
                selected={[]}
                size="large"
                rowHeight={34}
                contentKey={query}
                emptyText={search.kind === "noList" ? t`City list unavailable` : search.kind === "unknown" ? t`Searching…` : t`No cities found`}
                testID="setup-place-matches"
                onSelectionChange={ids => {
                  const item = items.find(row => row.id === ids[0]);
                  if (item && !item.isDisabled) {
                    onChange({ ...value, cityName: item.place.name, place: item.place });
                  }
                }}
              />
            </Cities>
            {search.kind === "value" && search.hasMore ? (
              <Hint role="status"><Tr>Type more to narrow the search</Tr></Hint>
            ) : undefined}
          </SectionPart>
        ) : undefined}
        <SectionRow
          label={t`Share usage data`}
          detail={t`Help the Rouge team understand which features people use.`}
          isLabelOfControl
        >
          <Switch
            label={t`Share usage data`}
            isChecked={value.isUsageDataOn}
            testID="setup-usage"
            onChange={isUsageDataOn => onChange({ ...value, isUsageDataOn })}
          />
        </SectionRow>
        <SectionRow
          label={t`Send error reports`}
          detail={t`Help the Rouge team find and fix errors.`}
          isLabelOfControl
        >
          <Switch
            label={t`Send error reports`}
            isChecked={value.areErrorReportsOn}
            testID="setup-errors"
            onChange={areErrorReportsOn => onChange({ ...value, areErrorReportsOn })}
          />
        </SectionRow>
      </Section>
    </SetupPanel>
  );
};
