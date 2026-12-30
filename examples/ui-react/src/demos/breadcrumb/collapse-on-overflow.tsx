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
} from "@zerx-ui/react";
import { useState, type KeyboardEvent, type PointerEvent } from "react";

const steps = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const MIN = 200;
const MAX = 560;

export default function CollapseOnOverflow() {
  const [hidden, setHidden] = useState(0);
  const [width, setWidth] = useState(420);
  const resize = (next: number) => setWidth(Math.min(MAX, Math.max(MIN, next)));

  function drag(event: PointerEvent<HTMLDivElement>) {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const frame = event.currentTarget.parentElement as HTMLElement;
    resize(event.clientX - frame.getBoundingClientRect().left);
  }

  function nudge(event: KeyboardEvent) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    resize(width + (event.key === "ArrowLeft" ? -16 : 16));
  }

  return (
    <div
      style={{
        position: "relative",
        width,
        maxWidth: "100%",
        padding: "12px 20px 12px 12px",
        border: "1px dashed var(--zx-border)",
        borderRadius: "var(--zx-radius-container)",
      }}
    >
      <Breadcrumb>
        <BreadcrumbList count={steps.length} onHiddenChange={setHidden}>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          {hidden > 0 && (
            <BreadcrumbItem>
              <DropdownMenu>
                <DropdownTrigger openOnHover closeDelay={150}>
                  <BreadcrumbButton label={`Show ${hidden} hidden steps`}>
                    <BreadcrumbEllipsis />
                  </BreadcrumbButton>
                </DropdownTrigger>
                <DropdownContent className={BREADCRUMB_MENU}>
                  {steps.slice(1, hidden + 1).map((name) => (
                    <MenuItem key={name} value={name} label={name} />
                  ))}
                </DropdownContent>
              </DropdownMenu>
            </BreadcrumbItem>
          )}
          {steps.slice(hidden + 1, -1).map((name) => (
            <BreadcrumbItem key={name}>
              <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
            </BreadcrumbItem>
          ))}
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <div
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize frame"
        aria-valuenow={width}
        aria-valuemin={MIN}
        aria-valuemax={MAX}
        tabIndex={0}
        onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
        onPointerMove={drag}
        onKeyDown={nudge}
        style={{
          position: "absolute",
          top: 0,
          bottom: 0,
          right: -6,
          width: 12,
          cursor: "col-resize",
          touchAction: "none",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        }}
      >
        <span style={{ width: 4, height: 24, borderRadius: 2, background: "var(--zx-neutral)" }} />
      </div>
    </div>
  );
}
