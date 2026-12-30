/** 官网内嵌预览的入口:`vite build` 产出 `dist/live.js`。示例在 `./demos/<组件>/<id>.vue`。 */
import { findDemo, liveScope, loadStylesheet, type Mount } from "@zerx-ui/core/live";
import "@zerx-ui/core/styles/base.css";
import { portalKey } from "@zerx-ui/vue/adapter";
import { createApp, h, shallowRef, type Component } from "vue";

const demos = import.meta.glob<{ default: Component }>("./demos/*/*.vue");

export const mount: Mount = (host, component, demo, config, props = {}) => {
  const load = findDemo(demos, component, demo);
  const styles = import.meta.env.PROD
    ? loadStylesheet(new URL(/* @vite-ignore */ "./live.css", import.meta.url).href)
    : Promise.resolve();
  const scope = liveScope(host, config);
  const Demo = shallowRef<Component | null>(null);
  const current = shallowRef(props);
  const app = createApp({ render: () => (Demo.value ? h(Demo.value, current.value) : null) });
  app.provide(portalKey, scope.portal);
  app.mount(host);

  let unmounted = false;
  void Promise.all([load(), styles]).then(([module]) => {
    if (!unmounted) Demo.value = module.default;
  });

  return {
    update(next, nextProps) {
      scope.apply(next);
      if (nextProps) current.value = nextProps;
    },
    unmount() {
      unmounted = true;
      app.unmount();
      scope.destroy();
    },
  };
};
