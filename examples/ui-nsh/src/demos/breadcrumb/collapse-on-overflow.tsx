import { signal, View, type GestureResponderEvent, type KeyEvent } from "nsh";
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
} from "zerx-ui-nsh";

const steps = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const MIN = 200;
const MAX = 560;

export default function CollapseOnOverflow() {
  const hidden = signal(0);
  const width = signal(420);
  const resize = (next: number) => width.set(Math.min(MAX, Math.max(MIN, next)));
  let grab = { x: 0, width: 0 };

  function nudge(event: KeyEvent) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    resize(width() + (event.key === "ArrowLeft" ? -16 : 16));
  }

  return (
    <View
      class="max-w-full rounded-xl border border-dashed border-border py-3 pl-3 pr-5"
      style={{ width: width() }}
    >
      <Breadcrumb>
        <BreadcrumbList count={steps.length} onHiddenChange={(event) => hidden.set(event.hidden)}>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          <If when={hidden() > 0}>
            <BreadcrumbItem>
              <DropdownMenu>
                <DropdownTrigger openOnHover closeDelay={150}>
                  <BreadcrumbButton label={`Show ${hidden()} hidden steps`}>
                    <BreadcrumbEllipsis />
                  </BreadcrumbButton>
                </DropdownTrigger>
                <DropdownContent>
                  <Each of={steps.slice(1, hidden() + 1)}>
                    {(name) => <MenuItem value={name()} label={name()} />}
                  </Each>
                </DropdownContent>
              </DropdownMenu>
            </BreadcrumbItem>
          </If>
          <Each of={steps.slice(hidden() + 1, -1)}>
            {(name) => (
              <BreadcrumbItem>
                <BreadcrumbLink href={`#${name()}`}>{name()}</BreadcrumbLink>
              </BreadcrumbItem>
            )}
          </Each>
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <View
        class="absolute inset-y-0 -right-1.5 w-3 items-center justify-center"
        style={{ cursor: "col-resize" }}
        focusable
        role="adjustable"
        accessibilityLabel="Resize frame"
        accessibilityValue={{ min: MIN, max: MAX, now: width() }}
        onTouchStart={(event: GestureResponderEvent) => {
          grab = { x: event.pageX, width: width() };
        }}
        onTouchMove={(event: GestureResponderEvent) => resize(grab.width + event.pageX - grab.x)}
        onKeyDown={nudge}
      >
        <View class="h-6 w-1 rounded-sm bg-border" />
      </View>
    </View>
  );
}
