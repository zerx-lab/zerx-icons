import { AppSidebar } from "./_app.tsx";
import { Frame, Page } from "./_shared.tsx";

export default function PeekClick() {
  return (
    <Frame peek="click" defaultOpen={false}>
      <AppSidebar />
      <Page title="Home" note="Click the left edge to float the sidebar. Press Escape or click outside to put it away." />
    </Frame>
  );
}
