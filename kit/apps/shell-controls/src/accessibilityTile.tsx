// The Accessibility tile: contrast and motion in its menu. A press turns off what is on, and the
// next one turns the same back on (with nothing seen on before, contrast).
import { useRef, type FC, type Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { accessibility, circleDot, contrast } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { QuickTile } from "./quickTile.tsx";
import { useAccessibility } from "./useAccessibility.ts";

//
// Props.
//

interface AccessibilityTileProps {
  readonly toggleRef: Ref<HostNode>;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Component.
//

export const AccessibilityTile: FC<AccessibilityTileProps> = props => {
  const { toggleRef, isMenuInitiallyOpen, testID } = props;
  const { aids, setContrastHigh, setMotionReduced } = useAccessibility();
  const before = useRef({ isContrastHigh: true, isMotionReduced: false });
  if (aids === undefined) {
    return null;
  }
  const { isContrastHigh, isMotionReduced } = aids;
  const isOn = isContrastHigh || isMotionReduced;
  const status = isContrastHigh && isMotionReduced ? t`Contrast, Motion`
    : isContrastHigh ? t`Increase Contrast`
    : isMotionReduced ? t`Reduce Motion`
    : t`Off`;
  const toggle = () => {
    if (isOn) {
      before.current = aids;
      if (isContrastHigh) {
        setContrastHigh(false);
      }
      if (isMotionReduced) {
        setMotionReduced(false);
      }
      return;
    }
    if (before.current.isContrastHigh) {
      setContrastHigh(true);
    }
    if (before.current.isMotionReduced) {
      setMotionReduced(true);
    }
  };

  return (
    <QuickTile
      label={t`Accessibility`}
      status={status}
      icon={accessibility}
      state={isOn ? "on" : "off"}
      menuLabel={t`Accessibility Options`}
      menu={[
        { value: "contrast", label: t`Increase Contrast`, icon: contrast, isChecked: isContrastHigh },
        { value: "motion", label: t`Reduce Motion`, icon: circleDot, isChecked: isMotionReduced },
      ]}
      isMenuInitiallyOpen={isMenuInitiallyOpen}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={toggle}
      onMenu={value => (value === "contrast" ? setContrastHigh(!isContrastHigh) : setMotionReduced(!isMotionReduced))}
    />
  );
};
