import {
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  Button,
} from "@zerx-ui/react";
import { useEffect, useRef, useState } from "react";

const hidden = ["Workspace", "Projects", "Design system"];

export default function ExpandInPlace() {
  const [expanded, setExpanded] = useState(false);
  const nav = useRef<HTMLElement>(null);

  // 展开后焦点交给第一个露出来的链接。
  useEffect(() => {
    if (expanded) nav.current?.querySelectorAll("a")[1]?.focus();
  }, [expanded]);

  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <Breadcrumb ref={nav}>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          {expanded ? (
            hidden.map((name) => (
              <BreadcrumbItem key={name}>
                <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
              </BreadcrumbItem>
            ))
          ) : (
            <BreadcrumbItem>
              <BreadcrumbButton label="Show 3 hidden steps" onClick={() => setExpanded(true)}>
                <BreadcrumbEllipsis />
              </BreadcrumbButton>
            </BreadcrumbItem>
          )}
          <BreadcrumbItem>
            <BreadcrumbLink href="#components">Components</BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <Button variant="ghost" size="compact" disabled={!expanded} onClick={() => setExpanded(false)}>
        Collapse path
      </Button>
    </div>
  );
}
