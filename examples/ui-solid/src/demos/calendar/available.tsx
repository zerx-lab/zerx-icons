import { Calendar } from "@zerx-ui/solid";

const weekdays = { dayOfWeek: [1, 2, 3, 4, 5] };

export default function Available() {
  return <Calendar available={weekdays} />;
}
