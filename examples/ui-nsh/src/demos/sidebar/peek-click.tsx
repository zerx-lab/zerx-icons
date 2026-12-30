import { AppSidebar } from "./_app";
import { Frame, Page } from "./_shared";

export default function PeekClick() {
  return (
    <Frame peek="click" defaultOpen={false}>
      <AppSidebar />
      <Page title="Home" note="Click the left edge to float the sidebar. Press Escape or click outside to put it away." />
    </Frame>
  );
}
