import { Banner, BannerAction, BannerActions, BannerTitle, Button } from "@zerx-ui/solid";
import { createSignal } from "solid-js";
import { Page } from "./page.tsx";

export default function Fixed() {
  const [open, setOpen] = createSignal(true);

  return (
    <Page
      height={300}
      action={
        <Button variant="ghost" size="compact" onClick={() => setOpen(true)}>
          Replay
        </Button>
      }
      banner={
        <Banner variant="fixed" status="warning" dismissible open={open()} onOpenChange={setOpen}>
          <BannerTitle>Scheduled maintenance tonight at 22:00 UTC</BannerTitle>
          <BannerActions>
            <BannerAction>Details</BannerAction>
          </BannerActions>
        </Banner>
      }
    />
  );
}
