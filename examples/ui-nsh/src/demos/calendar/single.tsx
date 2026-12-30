import { Calendar } from "zerx-ui-nsh";
import { todayDate } from "../dates";

export default function Single() {
  return <Calendar defaultValue={todayDate()} />;
}
