import { runDevPage } from "@zerx-ui/core/live";
import { mount } from "./live.tsx";

runDevPage(mount, Object.keys(import.meta.glob("./demos/*/*.tsx")));
