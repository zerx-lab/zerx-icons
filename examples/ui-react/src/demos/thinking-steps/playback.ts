/** 按时间点推进的回放:`step` 是已经过去的时间点个数。 */
import { useEffect, useRef, useState } from "react";

export function usePlayback(times: readonly number[]) {
  const [step, setStep] = useState(0);
  const [playing, setPlaying] = useState(true);
  const [run, setRun] = useState(0);
  const clock = useRef({ elapsed: 0 });

  useEffect(() => {
    const current = clock.current;
    const next = times[step];
    if (!playing || next === undefined) return;
    const from = performance.now() - current.elapsed;
    const timer = setTimeout(() => setStep(step + 1), next - current.elapsed);
    return () => {
      clearTimeout(timer);
      current.elapsed = performance.now() - from;
    };
  }, [times, step, playing, run]);

  return {
    step,
    playing,
    /** 重置一次加一,用作整段内容的 `key`。 */
    run,
    done: step >= times.length,
    toggle: () => setPlaying(!playing),
    reset: () => {
      clock.current = { elapsed: 0 };
      setStep(0);
      setPlaying(true);
      setRun(run + 1);
    },
  };
}
