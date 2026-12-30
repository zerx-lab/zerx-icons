import { AppSidebar } from "./_app";
import { Frame, Page } from "./_shared";

export default function LayoutSidebar() {
  return (
    <Frame>
      <AppSidebar />
      <Page title="Home" note="The sidebar is a column with a border, and the page sits beside it." />
    </Frame>
  );
}
