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
} from "@zerx-ui/react";
import { useState } from "react";

const hidden = ["Workspace", "Projects", "Design system"];
const sections = ["Components", "Guides", "Design tokens"];

export default function OpenOnClick() {
  const [open, setOpen] = useState(false);
  const [section, setSection] = useState("Components");

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu open={open} onOpenChange={setOpen}>
            <Tooltip content="3 hidden steps" side="bottom" open={open ? false : undefined}>
              <DropdownTrigger>
                <BreadcrumbButton label="Show 3 hidden steps">
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </DropdownTrigger>
            </Tooltip>
            <DropdownContent className={BREADCRUMB_MENU}>
              {hidden.map((name) => (
                <MenuItem key={name} value={name} label={name} />
              ))}
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger>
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
