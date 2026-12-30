import { View } from "nsh";
import { Banner, BannerTitle, Icon } from "zerx-ui-nsh";

const bell = "M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z M10 21h4";

export default function CustomIcon() {
  return (
    <View class="w-[520px] max-w-full">
      <Banner status="info" icon={<Icon d={bell} />}>
        <BannerTitle>3 components added since your last visit</BannerTitle>
      </Banner>
    </View>
  );
}
