import { signal } from "nsh";
import { Banner, BannerAction, BannerActions, BannerTitle, Button } from "zerx-ui-nsh";
import { Page } from "./page";

export default function Fixed() {
  const open = signal(true);

  return (
    <Page
      height={300}
      action={
        <Button variant="ghost" size="compact" onClick={() => open.set(true)}>
          Replay
        </Button>
      }
      banner={
        <Banner variant="fixed" status="warning" dismissible open={open()} onOpenChange={({ value }) => open.set(value)}>
          <BannerTitle>Scheduled maintenance tonight at 22:00 UTC</BannerTitle>
          <BannerActions>
            <BannerAction>Details</BannerAction>
          </BannerActions>
        </Banner>
      }
    />
  );
}
