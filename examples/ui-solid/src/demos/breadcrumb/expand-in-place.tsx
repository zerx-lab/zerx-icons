import {
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  Button,
} from "@zerx-ui/solid";
import { createEffect, createSignal, For, Show } from "solid-js";

const hidden = ["Workspace", "Projects", "Design system"];

export default function ExpandInPlace() {
  const [expanded, setExpanded] = createSignal(false);
  let nav: HTMLElement | undefined;

  // 展开后焦点交给第一个露出来的链接。
  createEffect(() => {
    if (expanded()) nav?.querySelectorAll("a")[1]?.focus();
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <Breadcrumb ref={(node) => (nav = node)}>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          <Show
            when={expanded()}
            fallback={
              <BreadcrumbItem>
                <BreadcrumbButton label="Show 3 hidden steps" onClick={() => setExpanded(true)}>
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </BreadcrumbItem>
            }
          >
            <For each={hidden}>
              {(name) => (
                <BreadcrumbItem>
                  <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
                </BreadcrumbItem>
              )}
            </For>
          </Show>
          <BreadcrumbItem>
            <BreadcrumbLink href="#components">Components</BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <Button variant="ghost" size="compact" disabled={!expanded()} onClick={() => setExpanded(false)}>
        Collapse path
      </Button>
    </div>
  );
}
