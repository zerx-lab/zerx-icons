/** 按时间点推进的回放:`step` 是已经过去的时间点个数。 */
import { batch, createEffect, createSignal, onCleanup } from "solid-js";

export function createPlayback(times: readonly number[]) {
  const [step, setStep] = createSignal(0);
  const [playing, setPlaying] = createSignal(true);
  const [run, setRun] = createSignal(1);
  let clock = { elapsed: 0 };

  createEffect(() => {
    run();
    const current = clock;
    const at = step();
    const next = times[at];
    if (!playing() || next === undefined) return;
    const from = performance.now() - current.elapsed;
    const timer = setTimeout(() => setStep(at + 1), next - current.elapsed);
    onCleanup(() => {
      clearTimeout(timer);
      current.elapsed = performance.now() - from;
    });
  });

  return {
    step,
    playing,
    /** 重置一次加一,用作整段内容的键。 */
    run,
    done: () => step() >= times.length,
    toggle: () => setPlaying(!playing()),
    reset: () => {
      clock = { elapsed: 0 };
      batch(() => {
        setStep(0);
        setPlaying(true);
        setRun(run() + 1);
      });
    },
  };
}
