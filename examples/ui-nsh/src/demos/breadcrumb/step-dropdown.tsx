import { signal } from "nsh";
import {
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
} from "zerx-ui-nsh";

const sections = ["Components", "Guides", "Design tokens", "Changelog"];

export default function StepDropdown() {
  const section = signal("Components");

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
