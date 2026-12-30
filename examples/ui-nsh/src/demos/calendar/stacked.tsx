import { Scroll } from "nsh";
import { Calendar } from "zerx-ui-nsh";

export default function Stacked() {
  return (
    <Scroll style={{ height: 520 }}>
      <Calendar mode="range" numberOfMonths={2} orientation="vertical" />
    </Scroll>
  );
}
