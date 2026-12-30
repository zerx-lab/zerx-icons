/** 示例里步骤前的描边图标。 */
import { h, type FunctionalComponent } from "vue";

export const StepIcon: FunctionalComponent<{ d: string }> = (props) =>
  h(
    "svg",
    { viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-linecap": "round", "stroke-linejoin": "round" },
    [h("path", { d: props.d })],
  );
StepIcon.props = ["d"];
