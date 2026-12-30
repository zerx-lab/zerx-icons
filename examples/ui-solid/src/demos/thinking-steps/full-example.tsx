import {
  Button,
  ThinkingStep,
  ThinkingStepDetails,
  ThinkingStepImage,
  ThinkingStepSource,
  ThinkingStepSources,
  ThinkingSteps,
  ThinkingStepsContent,
  ThinkingStepsHeader,
} from "@zerx-ui/solid";
import { Show } from "solid-js";
import { createPlayback } from "./playback.ts";
import { screenshot } from "./screenshot.ts";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

const search = "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20";
const page = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";
const picture = "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20";
const pencil = "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3";
const check = "M5 12.5l4.5 4.5L19 7.5";

const times = [400, 1600, 2800, 3800, 5000, 6200, 7200];

export default function FullExample() {
  const { step, playing, run, done, toggle, reset } = createPlayback(times);
  const status = (index: number) =>
    index >= step() ? "pending" : index === step() - 1 && !done() ? "active" : "complete";
  const last = () => Math.min(step(), 6) - 1;

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "320px", "max-width": "100%" }}>
      <div style={{ display: "flex", gap: "4px" }}>
        <Button variant="ghost" size="compact" onClick={toggle} disabled={done()}>
          {playing() ? "Pause" : "Play"}
        </Button>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </div>
      <Show when={run()} keyed>
        {(_run) => (
          <ThinkingSteps>
            <ThinkingStepsHeader meta={done() ? "6 steps" : undefined}>Research agent</ThinkingStepsHeader>
            <ThinkingStepsContent>
              <ThinkingStep label="Searched for prior work" icon={<Icon d={search} />} status={status(0)} isLast={last() === 0}>
                <ThinkingStepSources>
                  <ThinkingStepSource>arxiv.org</ThinkingStepSource>
                  <ThinkingStepSource color="blue" delay={0.05}>
                    nngroup.com
                  </ThinkingStepSource>
                  <ThinkingStepSource color="violet" delay={0.1}>
                    web.dev
                  </ThinkingStepSource>
                </ThinkingStepSources>
              </ThinkingStep>
              <ThinkingStep label="Read the two closest papers" icon={<Icon d={page} />} status={status(1)} isLast={last() === 1}>
                <ThinkingStepDetails summary="Opened 2 files" details={["Read motion-perception.pdf", "Read response-times.pdf"]} />
              </ThinkingStep>
              <ThinkingStep
                label="Compared the findings"
                description="Both agree that feedback under 100ms feels immediate."
                status={status(2)}
                icon={<Icon d={check} />}
                isLast={last() === 2}
              />
              <ThinkingStep label="Checked the product" icon={<Icon d={picture} />} status={status(3)} isLast={last() === 3}>
                <ThinkingStepImage src={screenshot} alt="Dashboard with a bar chart" caption="Current dashboard" delay={0.2} />
              </ThinkingStep>
              <ThinkingStep label="Drafted the summary" icon={<Icon d={pencil} />} status={status(4)} isLast={last() === 4} />
              <ThinkingStep label="Done" icon={<Icon d={check} />} status={status(5)} isLast />
            </ThinkingStepsContent>
          </ThinkingSteps>
        )}
      </Show>
    </div>
  );
}
