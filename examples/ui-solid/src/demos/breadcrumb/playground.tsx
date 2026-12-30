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
} from "@zerx-ui/solid";
import { createMemo, createSignal, For, Show } from "solid-js";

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

function Folder() {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z" />
    </svg>
  );
}

export default function Playground(props: Props) {
  return (
    // 换设置时重建,展开状态与测量从头来。
    <Show when={`${props.steps ?? "6"}-${props.collapse ?? "overflow"}-${props.reveal ?? "menu"}`} keyed>
      {(_key) => <Path {...props} />}
    </Show>
  );
}

function Path(props: Props) {
  const count = Number(props.steps ?? "6");
  const collapse = props.collapse ?? "overflow";
  const reveal = props.reveal ?? "menu";
  const openOnHover = () => props.openOnHover ?? true;
  const [measured, setMeasured] = createSignal(0);
  const [expanded, setExpanded] = createSignal(false);
  const [open, setOpen] = createSignal(false);
  const [sibling, setSibling] = createSignal("Components");

  // 首页加上最后 count - 1 步。
  const path = createMemo(() => {
    const steps = [names[0] as string, ...names.slice(names.length - count + 1)];
    if (props.longName && count > 2) steps[count - 2] = long;
    return steps;
  });
  const hidden = () =>
    expanded() || collapse === "never" ? 0 : collapse === "always" ? Math.max(0, count - 3) : measured();
  const middle = () => path().slice(hidden() + 1, -1);

  const ellipsis = () => (
    <BreadcrumbButton
      label={`Show ${hidden()} hidden steps`}
      onClick={reveal === "expand" ? () => setExpanded(true) : undefined}
    >
      <BreadcrumbEllipsis />
    </BreadcrumbButton>
  );
  const icon = () => (
    <Show when={props.icons}>
      <Folder />
    </Show>
  );

  return (
    <div style={{ width: "360px", "max-width": "100%" }}>
      <Breadcrumb separator={props.separator === "slash" ? "/" : undefined}>
        <BreadcrumbList
          count={collapse === "overflow" && !expanded() ? count : undefined}
          onHiddenChange={setMeasured}
        >
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">
              {icon()}
              {path()[0]}
            </BreadcrumbLink>
          </BreadcrumbItem>
          <Show when={hidden() > 0}>
            <BreadcrumbItem>
              <Show
                when={reveal === "menu"}
                fallback={ellipsis()}
              >
                <DropdownMenu open={open()} onOpenChange={setOpen}>
                  <Tooltip
                    content={`${hidden()} hidden steps`}
                    side="bottom"
                    open={openOnHover() || open() ? false : undefined}
                  >
                    <DropdownTrigger openOnHover={openOnHover()} closeDelay={150}>
                      {ellipsis()}
                    </DropdownTrigger>
                  </Tooltip>
                  <DropdownContent class={BREADCRUMB_MENU}>
                    <For each={path().slice(1, hidden() + 1)}>{(name) => <MenuItem value={name} label={name} />}</For>
                  </DropdownContent>
                </DropdownMenu>
              </Show>
            </BreadcrumbItem>
          </Show>
          <For each={middle()}>
            {(name, index) => (
              <BreadcrumbItem>
                <Show
                  when={(props.stepDropdown ?? true) && index() === middle().length - 1}
                  fallback={
                    <BreadcrumbLink href={`#${name}`}>
                      {icon()}
                      {name}
                    </BreadcrumbLink>
                  }
                >
                  <DropdownMenu>
                    <DropdownTrigger openOnHover={openOnHover()} closeDelay={150}>
                      <BreadcrumbButton>
                        {icon()}
                        {name === "Components" ? sibling() : name}
                      </BreadcrumbButton>
                    </DropdownTrigger>
                    <DropdownContent class={BREADCRUMB_MENU}>
                      <For each={siblings}>
                        {(option) => (
                          <MenuItem
                            value={option}
                            label={option}
                            checked={option === sibling()}
                            onSelect={() => setSibling(option)}
                          />
                        )}
                      </For>
                    </DropdownContent>
                  </DropdownMenu>
                </Show>
              </BreadcrumbItem>
            )}
          </For>
          <BreadcrumbItem>
            <BreadcrumbPage>
              {icon()}
              {path()[count - 1]}
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
    </div>
  );
}
