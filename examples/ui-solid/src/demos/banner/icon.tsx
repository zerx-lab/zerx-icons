import { Banner, BannerTitle } from "@zerx-ui/solid";

function BellIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z" />
      <path d="M10 21h4" />
    </svg>
  );
}

export default function CustomIcon() {
  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <Banner status="info" icon={<BellIcon />}>
        <BannerTitle>3 components added since your last visit</BannerTitle>
      </Banner>
    </div>
  );
}
