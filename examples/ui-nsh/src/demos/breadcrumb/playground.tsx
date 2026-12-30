import { signal, View } from "nsh";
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
  Icon,
  MenuItem,
  Tooltip,
} from "zerx-ui-nsh";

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
const folder = "M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z";

/** 换设置时示例整个重建,展开状态与测量从头来。 */
export default function Playground(props: Props) {
  const count = Number(props.steps ?? "6");
  const collapse = props.collapse ?? "overflow";
  const reveal = props.reveal ?? "menu";
  const openOnHover = props.openOnHover ?? true;
  const stepDropdown = props.stepDropdown ?? true;
  const measured = signal(0);
  const expanded = signal(false);
  const open = signal(false);
  const sibling = signal("Components");

  // 首页加上最后 count - 1 步。
  const path = [names[0] as string, ...names.slice(names.length - count + 1)];
  if (props.longName && count > 2) path[count - 2] = long;
  const hidden = () =>
    expanded() || collapse === "never" ? 0 : collapse === "always" ? Math.max(0, count - 3) : measured();
  const icon = () => (props.icons ? <Icon d={folder} /> : null);

  const ellipsis = () => (
    <BreadcrumbButton
      label={`Show ${hidden()} hidden steps`}
      onClick={reveal === "expand" ? () => expanded.set(true) : undefined}
    >
      <BreadcrumbEllipsis />
    </BreadcrumbButton>
  );

  return (
    <View class="max-w-full" style={{ width: 360 }}>
      <Breadcrumb separator={props.separator === "slash" ? "/" : undefined}>
        <BreadcrumbList
          count={collapse === "overflow" && !expanded() ? count : undefined}
          onHiddenChange={(event) => measured.set(event.hidden)}
        >
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">
              {icon()}
              {path[0]}
            </BreadcrumbLink>
          </BreadcrumbItem>
          <If when={hidden() > 0}>
            <BreadcrumbItem>
              <If
                when={reveal === "menu"}
                else={ellipsis()}
              >
                <DropdownMenu open={open()} onOpenChange={(event) => open.set(event.value)}>
                  <Tooltip
                    content={`${hidden()} hidden steps`}
                    side="bottom"
                    open={openOnHover || open() ? false : undefined}
                  >
                    <DropdownTrigger openOnHover={openOnHover} closeDelay={150}>
                      {ellipsis()}
                    </DropdownTrigger>
                  </Tooltip>
                  <DropdownContent>
                    <Each of={path.slice(1, hidden() + 1)}>
                      {(name) => <MenuItem value={name()} label={name()} />}
                    </Each>
                  </DropdownContent>
                </DropdownMenu>
              </If>
            </BreadcrumbItem>
          </If>
          <Each of={path.slice(hidden() + 1, -1)}>
            {(name) => (
              <BreadcrumbItem>
                <If
                  when={stepDropdown && name() === path[count - 2]}
                  else={
                    <BreadcrumbLink href={`#${name()}`}>
                      {icon()}
                      {name()}
                    </BreadcrumbLink>
                  }
                >
                  <DropdownMenu>
                    <DropdownTrigger openOnHover={openOnHover} closeDelay={150}>
                      <BreadcrumbButton>
                        {icon()}
                        {name() === "Components" ? sibling() : name()}
                      </BreadcrumbButton>
                    </DropdownTrigger>
                    <DropdownContent>
                      {siblings.map((option) => (
                        <MenuItem
                          value={option}
                          label={option}
                          checked={option === sibling()}
                          onSelect={() => sibling.set(option)}
                        />
                      ))}
                    </DropdownContent>
                  </DropdownMenu>
                </If>
              </BreadcrumbItem>
            )}
          </Each>
          <BreadcrumbItem>
            <BreadcrumbPage>
              {icon()}
              {path[count - 1]}
            </BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
    </View>
  );
}
