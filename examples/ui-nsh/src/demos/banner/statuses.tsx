import { Text, View } from "nsh";
import { Banner, BannerTitle, type BannerContrast, type BannerStatus } from "zerx-ui-nsh";

const statuses: [BannerStatus, string][] = [
  ["default", "Default"],
  ["info", "Info"],
  ["success", "Success"],
  ["warning", "Warning"],
  ["error", "Error"],
];

const contrasts: BannerContrast[] = ["low", "high"];

export default function Statuses() {
  return (
    <View class="w-[560px] max-w-full flex-row flex-wrap gap-3">
      {contrasts.map((contrast) => (
        <View class="min-w-60 flex-1 gap-2">
          <Text class="text-xs text-muted-foreground">{contrast === "low" ? "Low contrast" : "High contrast"}</Text>
          {statuses.map(([status, label]) => (
            <Banner status={status} contrast={contrast}>
              <BannerTitle>{label}</BannerTitle>
            </Banner>
          ))}
        </View>
      ))}
    </View>
  );
}
