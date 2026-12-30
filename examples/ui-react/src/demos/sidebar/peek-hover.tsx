import { AppSidebar } from "./_app.tsx";
import { Frame, Page } from "./_shared.tsx";

export default function PeekHover() {
  return (
    <Frame peek="hover">
      <AppSidebar />
      <Page
        title="Home"
        note="Drag the edge to resize. Click it or press [ to collapse, then hover the edge to float the sidebar."
      />
    </Frame>
  );
}
