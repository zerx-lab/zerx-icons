import {
  BREADCRUMB_MENU,
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

const sections = ["Components", "Guides", "Design tokens", "Changelog"];

export default function StepDropdown() {
  const [section, setSection] = createSignal("Components");

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger openOnHover closeDelay={150}>
              <BreadcrumbButton>{section()}</BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent class={BREADCRUMB_MENU}>
              <For each={sections}>
                {(name) => (
                  <MenuItem value={name} label={name} checked={name === section()} onSelect={() => setSection(name)} />
                )}
              </For>
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  );
}
