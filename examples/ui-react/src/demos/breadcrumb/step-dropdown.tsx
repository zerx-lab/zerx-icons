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
} from "@zerx-ui/react";
import { useState } from "react";

const sections = ["Components", "Guides", "Design tokens", "Changelog"];

export default function StepDropdown() {
  const [section, setSection] = useState("Components");

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger openOnHover closeDelay={150}>
              <BreadcrumbButton>{section}</BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent className={BREADCRUMB_MENU}>
              {sections.map((name) => (
                <MenuItem key={name} value={name} label={name} checked={name === section} onSelect={() => setSection(name)} />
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
