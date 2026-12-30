import { Banner, BannerAction, BannerActions, BannerDescription, BannerTitle } from "@zerx-ui/solid";

export default function Actions() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "100%", "max-width": "520px" }}>
      <Banner status="info">
        <BannerTitle>Like the new components?</BannerTitle>
        <BannerActions>
          <BannerAction variant="primary">Star the repo</BannerAction>
          <BannerAction>Share</BannerAction>
          <BannerAction variant="ghost">Later</BannerAction>
        </BannerActions>
      </Banner>
      <Banner status="info">
        <BannerTitle>New components are available</BannerTitle>
        <BannerDescription>Run the install command again to get the latest versions.</BannerDescription>
        <BannerActions>
          <BannerAction variant="primary">Copy command</BannerAction>
          <BannerAction>Changes</BannerAction>
          <BannerAction variant="ghost">Later</BannerAction>
        </BannerActions>
      </Banner>
    </div>
  );
}
