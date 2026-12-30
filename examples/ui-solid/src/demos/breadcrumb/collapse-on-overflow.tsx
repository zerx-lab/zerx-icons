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
import { createSignal, For, Show, type JSX } from "solid-js";

const steps = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const MIN = 200;
const MAX = 560;

export default function CollapseOnOverflow() {
  const [hidden, setHidden] = createSignal(0);
  const [width, setWidth] = createSignal(420);
  const resize = (next: number) => setWidth(Math.min(MAX, Math.max(MIN, next)));

  const drag: JSX.EventHandler<HTMLDivElement, PointerEvent> = (event) => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const frame = event.currentTarget.parentElement as HTMLElement;
    resize(event.clientX - frame.getBoundingClientRect().left);
  };

  function nudge(event: KeyboardEvent) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    resize(width() + (event.key === "ArrowLeft" ? -16 : 16));
  }

  return (
    <div
      style={{
        position: "relative",
        width: `${width()}px`,
        "max-width": "100%",
        padding: "12px 20px 12px 12px",
        border: "1px dashed var(--zx-border)",
        "border-radius": "var(--zx-radius-container)",
      }}
    >
      <Breadcrumb>
        <BreadcrumbList count={steps.length} onHiddenChange={setHidden}>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          <Show when={hidden() > 0}>
            <BreadcrumbItem>
              <DropdownMenu>
                <DropdownTrigger openOnHover closeDelay={150}>
                  <BreadcrumbButton label={`Show ${hidden()} hidden steps`}>
                    <BreadcrumbEllipsis />
                  </BreadcrumbButton>
                </DropdownTrigger>
                <DropdownContent class={BREADCRUMB_MENU}>
                  <For each={steps.slice(1, hidden() + 1)}>{(name) => <MenuItem value={name} label={name} />}</For>
                </DropdownContent>
              </DropdownMenu>
            </BreadcrumbItem>
          </Show>
          <For each={steps.slice(hidden() + 1, -1)}>
            {(name) => (
              <BreadcrumbItem>
                <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
              </BreadcrumbItem>
            )}
          </For>
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <div
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize frame"
        aria-valuenow={width()}
        aria-valuemin={MIN}
        aria-valuemax={MAX}
        tabindex={0}
        onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
        onPointerMove={drag}
        onKeyDown={nudge}
        style={{
          position: "absolute",
          top: 0,
          bottom: 0,
          right: "-6px",
          width: "12px",
          cursor: "col-resize",
          "touch-action": "none",
          display: "flex",
          "align-items": "center",
          "justify-content": "center",
        }}
      >
        <span style={{ width: "4px", height: "24px", "border-radius": "2px", background: "var(--zx-neutral)" }} />
      </div>
    </div>
  );
}
