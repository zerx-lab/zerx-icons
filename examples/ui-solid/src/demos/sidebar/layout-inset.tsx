import { AppSidebar } from "./_app.tsx";
import { Frame, Page } from "./_shared.tsx";

export default function LayoutInset() {
  return (
    <Frame>
      <AppSidebar variant="inset" />
      <Page title="Home" note="The content is the card; the sidebar sits directly on the page." />
    </Frame>
  );
}
