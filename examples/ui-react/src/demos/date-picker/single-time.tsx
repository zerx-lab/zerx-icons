import { DatePicker } from "@zerx-ui/react";

export default function SingleTime() {
  return <DatePicker ariaLabel="Reminder" step={30} defaultTime={null} />;
}
