import { Banner, BannerTitle } from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";

const bell = { viewBox: "0 0 24 24", paths: ["M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 21h4"] } as const;

export default function CustomIcon() {
  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <Banner status="info" icon={<Icon glyph={bell} />}>
        <BannerTitle>3 components added since your last visit</BannerTitle>
      </Banner>
    </div>
  );
}
