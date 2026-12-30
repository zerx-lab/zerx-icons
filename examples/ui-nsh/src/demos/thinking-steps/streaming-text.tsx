import { computed, effect, signal, Text, View } from "nsh";
import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "zerx-ui-nsh";
import { playback } from "./playback";

const times = [400, 6000, 12000, 18000, 24000, 30000, 32000];
/** 每个字符的间隔(ms)。 */
const TYPE_MS = 20;

const steps = [
  [
    "Understanding the request",
    "The question is how the three spring tiers differ and when each one applies. A short comparison with one concrete example per tier will answer it better than a long definition.",
  ],
  [
    "Collecting the constraints",
    "Every tier has its own entrance duration and a matching exit. Only the slowest one is allowed to bounce, and even that bounce is small enough to read as weight rather than play.",
  ],
  [
    "Looking for examples",
    "Hover fills and tooltips use the fast tier, selection indicators and switches use the moderate tier, and dialogs use the slow tier because the moving surface is large.",
  ],
  [
    "Checking the exceptions",
    "A few motions fall outside the three tiers, such as looping indicators and the recoil of a queued card. Each of them is listed by name and may not be reused elsewhere.",
  ],
  [
    "Drafting the answer",
    "Lead with the rule that size picks the tier, then give the three examples, then mention that exits never bounce and follow the tier of the entrance.",
  ],
  [
    "Reviewing the draft",
    "The draft is accurate and short. One sentence repeats the rule about size, so it can go. Reduced motion deserves a closing note because it changes all three tiers.",
  ],
] as const;

function Typed(props: { text: string; status: ThinkingStepStatus; playing: boolean }) {
  const length = signal(0);
  const typing = computed(() => props.status === "active" && props.playing && length() < props.text.length);

  effect(() => {
    if (!typing()) return;
    const timer = setInterval(() => length.set(length() + 1), TYPE_MS);
    return () => clearInterval(timer);
  });

  return <Text>{props.status === "complete" ? props.text : props.text.slice(0, length())}</Text>;
}

export default function StreamingText() {
  const { step, playing, run, done, toggle, reset } = playback(times);
  const status = (index: number) => (index >= step() ? "pending" : index === step() - 1 && !done() ? "active" : "complete");

  return (
    <View class="w-[320px] max-w-full gap-2">
      <View class="flex-row gap-1">
        <Button variant="ghost" size="compact" onClick={toggle} disabled={done()}>
          {playing() ? "Pause" : "Play"}
        </Button>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </View>
      <Each of={[run()]}>
        {() => (
          <ThinkingSteps>
            <ThinkingStepsHeader>Reasoning</ThinkingStepsHeader>
            <ThinkingStepsContent>
              {steps.map(([label, description], index) => (
                <ThinkingStep label={label} status={status(index)} showIcon={false} isLast={index === Math.min(step(), steps.length) - 1}>
                  <View>
                    <Typed text={description} status={status(index)} playing={playing()} />
                  </View>
                </ThinkingStep>
              ))}
            </ThinkingStepsContent>
          </ThinkingSteps>
        )}
      </Each>
    </View>
  );
}
