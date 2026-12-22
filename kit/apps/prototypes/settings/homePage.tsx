// The home page of the "Home first" structure, which is also where search happens (one surface):
// what is used every day, live (Wi-Fi, Bluetooth, the volume and where sound goes, brightness,
// Do Not Disturb, the power mode); what needs a look (the system's update, the last backup);
// then every area with what it holds, to go into. Typing anywhere fills the search
// field above it and turns the page into results (settings.tsx).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { placedOf } from "./catalog.ts";
import { contentsOf, areasOf, type Structure } from "./structures.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { FormGroup } from "./formGroup.tsx";
import { ItemRows } from "./itemRows.tsx";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";

//
// Props.
//

interface HomePageProps {
  readonly structure: Structure;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
  readonly onOpenArea: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-2
  pb-8
`;








//
// Component.
//

export const HomePage: FC<HomePageProps> = props => {
  const { structure, values, testID, onChange, onOpenArea } = props;
  const home = structure.home ?? { daily: [], attention: [] };

  return (
    <Layout role="group" aria-label={strings.home} testID={testID}>
      <FormGroup title={strings.everyday} footnote={undefined} testID={`${testID}-daily`}>
        {home.daily.map((id, i) => (
          <SettingRow key={id} setting={placedOf(id).setting} values={values} isFirst={i === 0} isMarked={false} testID={`${testID}-${id}`} onChange={onChange} onOpenApp={() => {}} />
        ))}
      </FormGroup>
      <FormGroup title={strings.needsALook} footnote={undefined} testID={`${testID}-attention`}>
        {home.attention.map((id, i) => (
          <SettingRow key={id} setting={placedOf(id).setting} values={values} isFirst={i === 0} isMarked={false} testID={`${testID}-${id}`} onChange={onChange} onOpenApp={() => {}} />
        ))}
      </FormGroup>
      <FormGroup title={strings.everything} footnote={undefined} testID={`${testID}-areas`}>
        <ItemRows testID={`${testID}-area`} onOpen={onOpenArea} items={areasOf(structure).map((area) => ({
          id: area.id, title: area.title, detail: contentsOf(area), tile: { icon: area.icon, hue: area.hue }, goesIn: true,
        }))} />
      </FormGroup>
    </Layout>
  );
};
