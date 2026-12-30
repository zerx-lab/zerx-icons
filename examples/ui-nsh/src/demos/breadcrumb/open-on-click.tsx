import { signal } from "nsh";
import {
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
} from "zerx-ui-nsh";

const hidden = ["Workspace", "Projects", "Design system"];
const sections = ["Components", "Guides", "Design tokens"];

export default function OpenOnClick() {
  const open = signal(false);
  const section = signal("Components");

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu open={open()} onOpenChange={(event) => open.set(event.value)}>
            <Tooltip content="3 hidden steps" side="bottom" open={open() ? false : undefined}>
              <DropdownTrigger>
                <BreadcrumbButton label="Show 3 hidden steps">
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </DropdownTrigger>
            </Tooltip>
            <DropdownContent>
              {hidden.map((name) => (
                <MenuItem value={name} label={name} />
              ))}
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger>
              <BreadcrumbButton>{section()}</BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent>
              {sections.map((name) => (
                <MenuItem value={name} label={name} checked={name === section()} onSelect={() => section.set(name)} />
              ))}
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
