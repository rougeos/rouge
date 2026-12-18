import { tiwi } from "@rouge-kit/style";

// A card: our tokens for the surface, the line and the ink; a size group and a boolean variant;
// in dark, a raised surface and a stronger line instead of the shadow.
export const Card = tiwi.view`
  flex flex-col gap-1 w-60 rounded-xl corner-continuous bg-surface-1 border border-line-1 shadow-sm
  dark:bg-surface-2 dark:border-line-2 dark:shadow-none
  ${{
    size: { regular: "p-4", compact: "p-2.5" },
    warning: "bg-notice-fill border-notice-line dark:bg-notice-fill dark:border-notice-line",
    $defaultVariants: { size: "regular" },
  }}
`;
export const CardTitle = tiwi.text`text-sm font-semibold text-primary`;
export const CardBody = tiwi.text`text-xs text-secondary whitespace-normal`;

export function Cards() {
  return (
    <view className="flex flex-row items-start gap-4">
      <Card>
        <CardTitle>Backups</CardTitle>
        <CardBody>Last backup two hours ago.</CardBody>
      </Card>
      <Card $size="compact" $warning>
        <CardTitle>Disk almost full</CardTitle>
        <CardBody className="text-notice-text">2 GB left on this disk.</CardBody>
      </Card>
    </view>
  );
}
