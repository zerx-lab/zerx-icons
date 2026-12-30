// 网页端的宿主:应用通过它读初始参数,接收官网发来的配置,并回报 ready / error。
// 配置变化经 `hostEvent` 送进应用,不需要重新加载。

function initialState() {
  const query = new URLSearchParams(location.search);
  const theme = query.get("theme");
  const hasConfig = theme || query.has("accent") || query.has("radius") || query.has("size");
  let props = {};
  try {
    props = JSON.parse(query.get("props") ?? "{}");
  } catch {
    tell({ type: "zerx:error", message: "invalid props JSON" });
  }
  return {
    component: query.get("component") ?? "",
    demo: query.get("demo") ?? "",
    config: hasConfig
      ? {
          theme: theme ?? "light",
          accent: query.get("accent") ?? "",
          radius: query.get("radius") ?? "rounded",
          size: query.get("size") ?? "default",
        }
      : null,
    props,
  };
}

function tell(message) {
  if (parent !== window) parent.postMessage(message, location.origin);
}

export async function createHost(player) {
  let state = initialState();
  addEventListener("message", (event) => {
    if (event.source !== parent || event.origin !== location.origin) return;
    if (event.data?.type !== "zerx:config") return;
    state = { ...state, config: event.data.config, props: event.data.props ?? state.props };
    player.hostEvent("zerx.config", state);
  });
  return {
    call(name, args) {
      if (name === "zerx.state") return state;
      if (name === "zerx.ready") return tell({ type: "zerx:ready" });
      if (name === "zerx.error") return tell({ type: "zerx:error", message: String(args) });
      throw new Error(`no host function ${name}`);
    },
  };
}
