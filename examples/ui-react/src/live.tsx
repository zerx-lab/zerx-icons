/** 官网内嵌预览的入口:`vite build` 产出 `dist/live.js`。示例在 `./demos/<组件>/<id>.tsx`。 */
import { findDemo, liveScope, loadStylesheet, type Mount } from "@zerx-ui/core/live";
import "@zerx-ui/core/styles/base.css";
import { PortalContext } from "@zerx-ui/react/adapter";
import type { ComponentType } from "react";
import { createRoot } from "react-dom/client";

const demos = import.meta.glob<{ default: ComponentType<Record<string, unknown>> }>("./demos/*/*.tsx");

export const mount: Mount = (host, component, demo, config, props = {}) => {
  const load = findDemo(demos, component, demo);
  const styles = import.meta.env.PROD
    ? loadStylesheet(new URL(/* @vite-ignore */ "./live.css", import.meta.url).href)
    : Promise.resolve();
  const scope = liveScope(host, config);
  const root = createRoot(host);
  let Demo: ComponentType<Record<string, unknown>> | null = null;
  let current = props;
  let unmounted = false;

  function render(): void {
    if (!Demo || unmounted) return;
    root.render(
      <PortalContext value={scope.portal}>
        <Demo {...current} />
      </PortalContext>,
    );
  }

  void Promise.all([load(), styles]).then(([module]) => {
    Demo = module.default;
    render();
  });

  return {
    update(next, nextProps) {
      scope.apply(next);
      if (!nextProps) return;
      current = nextProps;
      render();
    },
    unmount() {
      unmounted = true;
      root.unmount();
      scope.destroy();
    },
  };
};
