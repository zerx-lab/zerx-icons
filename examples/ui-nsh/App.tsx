import { host, mount, Scroll, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Page, Typography, ZxTheme } from "zerx-ui-nsh";

import { demos, findDemo, type LiveState } from "./src/demos";

function App() {
  const state = signal<LiveState | null>(null);

  if (host.available()) {
    const apply = (next: LiveState) => {
      state.set(next);
      if (next.component && !findDemo(next.component, next.demo)) {
        host.post("zerx.error", `no demo ${next.component}/${next.demo}`);
      }
    };
    host.on<LiveState>("zerx.config", apply);
    host
      .call<LiveState>("zerx.state")
      .then((next) => {
        apply(next);
        host.post("zerx.ready");
      })
      .catch((error: unknown) => host.post("zerx.error", String(error)));
  }

  const component = () => state()?.component ?? "";
  // 总览只给原生运行用:有宿主时参数是异步到达的,先画全部演示既浪费,
  // 也会让网页预览停在总览上、切不到指定的演示。
  const fallback = () => (host.available() ? null : <Gallery />);

  return (
    <ZxTheme
      mode={state()?.config?.theme ?? "system"}
      accent={state()?.config?.accent ?? ""}
      radius={state()?.config?.radius ?? "rounded"}
      size={state()?.config?.size ?? "default"}
    >
      <Page>
        {component() ? <Live component={component()} demo={state()?.demo ?? ""} props={state()?.props} /> : fallback()}
      </Page>
    </ZxTheme>
  );
}

/** One demo, centered. */
function Live(props: { component: string; demo: string; props?: Record<string, unknown> }) {
  const view = () => {
    const Demo = findDemo(props.component, props.demo);
    return Demo ? <Demo {...(props.props ?? {})} /> : null;
  };
  // 同 CSS 的 `safe center`:内层至少撑满可用高度;演示更高时内层跟着长高,从顶部内边距开始。
  return (
    <View class="flex-1 p-4">
      <View class="grow shrink-0 items-center justify-center">{view()}</View>
    </View>
  );
}

/** Every demo, for native runs. */
function Gallery() {
  return (
    <Scroll class="flex-1">
      <View class="gap-8 p-6">
        {demos.map((entry) => {
          const Demo = entry.view;
          return (
            <View class="gap-3">
              <Typography variant="caption" muted text={`${entry.component} / ${entry.demo}`} />
              <View class="items-center">
                <Demo />
              </View>
            </View>
          );
        })}
      </View>
    </Scroll>
  );
}

mount(() => <Window id="main">{App}</Window>);
