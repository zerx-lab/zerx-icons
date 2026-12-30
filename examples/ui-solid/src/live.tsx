/** 官网内嵌预览的入口:`vite build` 产出 `dist/live.js`。示例在 `./demos/<组件>/<id>.tsx`。 */
import { findDemo, liveScope, loadStylesheet, type Mount } from "@zerx-ui/core/live";
import "@zerx-ui/core/styles/base.css";
import { PortalContext } from "@zerx-ui/solid/adapter";
import { createSignal, type Component } from "solid-js";
import { Dynamic, render } from "solid-js/web";

const demos = import.meta.glob<{ default: Component<Record<string, unknown>> }>("./demos/*/*.tsx");

export const mount: Mount = (host, component, demo, config, props = {}) => {
  const load = findDemo(demos, component, demo);
  const styles = import.meta.env.PROD
    ? loadStylesheet(new URL(/* @vite-ignore */ "./live.css", import.meta.url).href)
    : Promise.resolve();
  const scope = liveScope(host, config);
  const [Demo, setDemo] = createSignal<Component<Record<string, unknown>>>();
  const [current, setCurrent] = createSignal(props);
  const dispose = render(
    () => (
      <PortalContext.Provider value={scope.portal}>
        <Dynamic component={Demo()} {...current()} />
      </PortalContext.Provider>
    ),
    host,
  );

  let unmounted = false;
  void Promise.all([load(), styles]).then(([module]) => {
    if (!unmounted) setDemo(() => module.default);
  });

  return {
    update(next, nextProps) {
      scope.apply(next);
      if (nextProps) setCurrent(() => nextProps);
    },
    unmount() {
      unmounted = true;
      dispose();
      scope.destroy();
    },
  };
};
