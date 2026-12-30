import { Calendar } from "@zerx-ui/react";

const weekdays = { dayOfWeek: [1, 2, 3, 4, 5] };

export default function Available() {
  return <Calendar available={weekdays} />;
}
