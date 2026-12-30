/** 每个示例底部的“重放”:换 `key` 重建内容;示例自己持有的状态在 `replay` 事件里清。 */
import { Button } from "@zerx-ui/vue";
import { defineComponent, Fragment, h, shallowRef } from "vue";

export const Replay = defineComponent(
  (props: { height: number }, { slots, emit }) => {
    const run = shallowRef(0);
    function replay(): void {
      run.value++;
      emit("replay");
    }
    return () =>
      h(
        "div",
        { style: { display: "flex", flexDirection: "column", gap: "12px", width: "100%", maxWidth: "520px", minHeight: `${props.height}px` } },
        [
          h(Fragment, { key: run.value }, slots.default?.()),
          h("div", { style: { marginTop: "auto" } }, [h(Button, { variant: "ghost", size: "compact", onClick: replay }, () => "Replay")]),
        ],
      );
  },
  { props: ["height"], emits: ["replay"] },
);
