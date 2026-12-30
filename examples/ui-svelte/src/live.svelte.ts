/** 官网内嵌预览的入口:`vite build` 产出 `dist/live.js`。示例在 `./demos/<组件>/<id>.svelte`。 */
import { findDemo, liveScope, loadStylesheet, type Mount } from "@zerx-ui/core/live";
import "@zerx-ui/core/styles/base.css";
import { portalContext } from "@zerx-ui/svelte/adapter";
import { mount as mountComponent, unmount, type Component } from "svelte";

const demos = import.meta.glob<{ default: Component<Record<string, unknown>> }>("./demos/*/*.svelte");

export const mount: Mount = (host, component, demo, config, props = {}) => {
  const load = findDemo(demos, component, demo);
  const styles = import.meta.env.PROD
    ? loadStylesheet(new URL(/* @vite-ignore */ "./live.css", import.meta.url).href)
    : Promise.resolve();
  const scope = liveScope(host, config);
  const current = $state<Record<string, unknown>>({ ...props });
  let instance: Record<string, unknown> | null = null;
  let unmounted = false;

  void Promise.all([load(), styles]).then(([module]) => {
    if (unmounted) return;
    instance = mountComponent(module.default, { target: host, props: current, context: portalContext(scope.portal) });
  });

  return {
    update(next, nextProps) {
      scope.apply(next);
      if (!nextProps) return;
      for (const key of Object.keys(current)) {
        if (!(key in nextProps)) delete current[key];
      }
      Object.assign(current, nextProps);
    },
    unmount() {
      unmounted = true;
      if (instance) void unmount(instance);
      scope.destroy();
    },
  };
};
