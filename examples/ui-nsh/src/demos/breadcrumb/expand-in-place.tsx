import { signal, View } from "nsh";
import {
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  Button,
} from "zerx-ui-nsh";

const hidden = ["Workspace", "Projects", "Design system"];

export default function ExpandInPlace() {
  const expanded = signal(false);

  return (
    <View class="items-center gap-3">
      <Breadcrumb>
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink href="#home">Home</BreadcrumbLink>
          </BreadcrumbItem>
          <If
            when={expanded()}
            else={
              <BreadcrumbItem>
                <BreadcrumbButton label="Show 3 hidden steps" onClick={() => expanded.set(true)}>
                  <BreadcrumbEllipsis />
                </BreadcrumbButton>
              </BreadcrumbItem>
            }
          >
            <Each of={hidden}>
              {(name, index) => (
                <BreadcrumbItem>
                  <BreadcrumbLink href={`#${name()}`} autoFocus={index() === 0}>
                    {name()}
                  </BreadcrumbLink>
                </BreadcrumbItem>
              )}
            </Each>
          </If>
          <BreadcrumbItem>
            <BreadcrumbLink href="#components">Components</BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbItem>
            <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <Button variant="ghost" size="compact" disabled={!expanded()} onClick={() => expanded.set(false)}>
        Collapse path
      </Button>
    </View>
  );
}
