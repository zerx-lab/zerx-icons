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

interface Props {
  steps?: "2" | "3" | "4" | "5" | "6";
  collapse?: "never" | "overflow" | "always";
  reveal?: "menu" | "expand";
  separator?: "chevron" | "slash";
  icons?: boolean;
  stepDropdown?: boolean;
  openOnHover?: boolean;
  longName?: boolean;
}

const names = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const siblings = ["Components", "Guides", "Design tokens"];
const long = "Quarterly planning and roadmap review for the platform team";

const folder = (
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="1.5"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    <path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z" />
  </svg>
);

export default function Playground({
  steps = "6",
  collapse = "overflow",
  reveal = "menu",
  separator = "chevron",
  icons = false,
  stepDropdown = true,
  openOnHover = true,
  longName = false,
}: Props) {
  const count = Number(steps);
  const [measured, setMeasured] = useState(0);
  const [expanded, setExpanded] = useState(false);
  const [open, setOpen] = useState(false);
  const [sibling, setSibling] = useState("Components");

  // 首页加上最后 count - 1 步。
  const path = [names[0] as string, ...names.slice(names.length - count + 1)];
  if (longName && count > 2) path[count - 2] = long;
  const hidden = expanded || collapse === "never" ? 0 : collapse === "always" ? Math.max(0, count - 3) : measured;
  const icon = icons && folder;

  const ellipsis = (
    <BreadcrumbButton
      label={`Show ${hidden} hidden steps`}
      onClick={reveal === "expand" ? () => setExpanded(true) : undefined}
    >
      <BreadcrumbEllipsis />
    </BreadcrumbButton>
  );

  return (
    // 换设置时重建,展开状态与测量从头来。
    <div key={`${steps}-${collapse}-${reveal}`} style={{ width: 360, maxWidth: "100%" }}>
      <Breadcrumb separator={separator === "slash" ? "/" : undefined}>
        <BreadcrumbList
          count={collapse === "overflow" && !expanded ? count : undefined}
          onHiddenChange={setMeasured}
        >
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">
              {icon}
              {path[0]}
            </BreadcrumbLink>
          </BreadcrumbItem>
          {hidden > 0 && (
            <BreadcrumbItem>
              {reveal === "expand" ? (
                ellipsis
              ) : (
                <DropdownMenu open={open} onOpenChange={setOpen}>
                  <Tooltip
                    content={`${hidden} hidden steps`}
                    side="bottom"
                    open={openOnHover || open ? false : undefined}
                  >
                    <DropdownTrigger openOnHover={openOnHover} closeDelay={150}>
                      {ellipsis}
                    </DropdownTrigger>
                  </Tooltip>
                  <DropdownContent className={BREADCRUMB_MENU}>
                    {path.slice(1, hidden + 1).map((name) => (
                      <MenuItem key={name} value={name} label={name} />
                    ))}
                  </DropdownContent>
                </DropdownMenu>
              )}
            </BreadcrumbItem>
          )}
          {path.slice(hidden + 1, -1).map((name, index, rest) => (
            <BreadcrumbItem key={name}>
              {stepDropdown && index === rest.length - 1 ? (
                <DropdownMenu>
                  <DropdownTrigger openOnHover={openOnHover} closeDelay={150}>
                    <BreadcrumbButton>
                      {icon}
                      {name === "Components" ? sibling : name}
                    </BreadcrumbButton>
                  </DropdownTrigger>
                  <DropdownContent className={BREADCRUMB_MENU}>
                    {siblings.map((option) => (
                      <MenuItem
                        key={option}
                        value={option}
                        label={option}
                        checked={option === sibling}
                        onSelect={() => setSibling(option)}
                      />
                    ))}
                  </DropdownContent>
                </DropdownMenu>
              ) : (
                <BreadcrumbLink href={`#${name}`}>
                  {icon}
                  {name}
                </BreadcrumbLink>
              )}
            </BreadcrumbItem>
          ))}
          <BreadcrumbItem>
            <BreadcrumbPage>
              {icon}
              {path[count - 1]}
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
    </div>
  );
}
