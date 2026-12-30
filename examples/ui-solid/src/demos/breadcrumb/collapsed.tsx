import {
  BREADCRUMB_MENU,
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/solid";
import { For } from "solid-js";

const hidden = ["Workspace", "Projects", "Design system"];

export default function Collapsed() {
  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger openOnHover closeDelay={150}>
              <BreadcrumbButton label="Show 3 hidden steps">
                <BreadcrumbEllipsis />
              </BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent class={BREADCRUMB_MENU}>
              <For each={hidden}>{(name) => <MenuItem value={name} label={name} />}</For>
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbLink href="#components">Components</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  );
}
