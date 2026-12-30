import { AppSidebar } from "./_app";
import { Frame, Page } from "./_shared";

export default function LayoutFloating() {
  return (
    <Frame>
      <AppSidebar variant="floating" />
      <Page title="Home" note="The sidebar is a raised card floating over the page." />
    </Frame>
  );
}
