import { AppSidebar } from "./_app.tsx";
import { Frame, Page } from "./_shared.tsx";

export default function LayoutFloating() {
  return (
    <Frame>
      <AppSidebar variant="floating" />
      <Page title="Home" note="The sidebar is a raised card floating over the page." />
    </Frame>
  );
}
