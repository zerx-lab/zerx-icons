import { View } from "nsh";
import {
  Button,
  Icon,
  ThinkingStep,
  ThinkingStepSource,
  ThinkingStepSources,
  ThinkingSteps,
  ThinkingStepsContent,
  ThinkingStepsHeader,
} from "zerx-ui-nsh";
import { playback } from "./playback";

const times = [400, 1800, 3200, 4200, 5200];

const steps = [
  ["Searching the web", "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"],
  ["Reading the results", "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18"],
  ["Comparing the approaches", "M8 5v14M4.5 15.5L8 19l3.5-3.5M16 19V5M12.5 8.5L16 5l3.5 3.5"],
  ["Writing the answer", "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
] as const;

export default function Streaming() {
  const { step, playing, run, done, toggle, reset } = playback(times);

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
            <ThinkingStepsHeader>Research</ThinkingStepsHeader>
            <ThinkingStepsContent>
              {steps.map(([label, path], index) => (
                <ThinkingStep
                  label={label}
                  icon={<Icon d={path} />}
                  status={index >= step() ? "pending" : index === step() - 1 && !done() ? "active" : "complete"}
                  isLast={index === Math.min(step(), steps.length) - 1}
                >
                  <If when={index === 0 && step() >= 2}>
                    <ThinkingStepSources>
                      <ThinkingStepSource>react.dev</ThinkingStepSource>
                      <ThinkingStepSource delay={0.05}>developer.mozilla.org</ThinkingStepSource>
                      <ThinkingStepSource delay={0.1}>w3.org</ThinkingStepSource>
                    </ThinkingStepSources>
                  </If>
                </ThinkingStep>
              ))}
            </ThinkingStepsContent>
          </ThinkingSteps>
        )}
      </Each>
    </View>
  );
}
