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
  Tooltip,
} from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

const hidden = ["Workspace", "Projects", "Design system"];
const sections = ["Components", "Guides", "Design tokens"];

export default function OpenOnClick() {
  const [open, setOpen] = createSignal(false);
  const [section, setSection] = createSignal("Components");

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu open={open()} onOpenChange={setOpen}>
            <Tooltip content="3 hidden steps" side="bottom" open={open() ? false : undefined}>
              <DropdownTrigger>
                <BreadcrumbButton label="Show 3 hidden steps">
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </DropdownTrigger>
            </Tooltip>
            <DropdownContent class={BREADCRUMB_MENU}>
              <For each={hidden}>{(name) => <MenuItem value={name} label={name} />}</For>
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger>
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
