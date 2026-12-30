import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage } from "@zerx-ui/solid";
import { splitProps, type JSX } from "solid-js";

// 代替路由库的链接组件:收下 `ref` 和原生属性即可。
function Link(props: JSX.AnchorHTMLAttributes<HTMLAnchorElement> & { to: string }) {
  const [local, rest] = splitProps(props, ["to"]);
  return <a {...rest} href={`#${local.to}`} />;
}

export default function FrameworkLinks() {
  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink asChild={(props) => <Link {...props} to="/" />}>Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbLink asChild={(props) => <Link {...props} to="/settings" />}>Settings</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>Members</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  );
}
