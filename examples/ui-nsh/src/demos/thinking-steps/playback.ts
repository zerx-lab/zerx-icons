/** 按时间点推进的回放:`step` 是已经过去的时间点个数。 */
import { effect, signal } from "nsh";

export function playback(times: readonly number[]) {
  const step = signal(0);
  const playing = signal(true);
  const run = signal(0);
  let clock = { elapsed: 0 };

  effect(() => {
    run();
    const at = step();
    const next = times[at];
    if (!playing() || next === undefined) return;
    const current = clock;
    const from = Date.now() - current.elapsed;
    const timer = setTimeout(() => step.set(at + 1), next - current.elapsed);
    return () => {
      clearTimeout(timer);
      current.elapsed = Date.now() - from;
    };
  });

  return {
    step,
    playing,
    /** 重置一次加一,用来重建整段内容。 */
    run,
    done: () => step() >= times.length,
    toggle: () => playing.set(!playing()),
    reset: () => {
      clock = { elapsed: 0 };
      step.set(0);
      playing.set(true);
      run.set(run() + 1);
    },
  };
}
