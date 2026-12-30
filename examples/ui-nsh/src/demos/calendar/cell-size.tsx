import { Calendar } from "zerx-ui-nsh";

/** A stable fake nightly rate for any date. */
function price(date: string) {
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number);
  const hash = ((year * 400 + (month - 1) * 32 + day) * 2654435761) % 2 ** 32;
  const value = 99 + ((hash >>> 8) % 10) * 10;
  return { text: `$${value}`, tone: value <= 119 ? ("success" as const) : ("muted" as const) };
}

export default function CellSize() {
  return <Calendar cellSize={56} dayDetail={price} />;
}
