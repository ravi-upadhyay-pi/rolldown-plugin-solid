import { render } from "solid-js/web";
import { Counter } from "@solid-test-fixture/counter";

const root = document.getElementById("root")!;
const dispose = render(() => <Counter initial={1} label="Browser Stars" />, root);

const count = root.querySelector('[data-testid="count"]')!;
const doubled = root.querySelector('[data-testid="doubled"]')!;
const button = root.querySelector('[data-testid="inc"]') as HTMLButtonElement;

if (count.textContent !== "1" || doubled.textContent !== "2") {
  throw new Error(`unexpected initial state: ${count.textContent} / ${doubled.textContent}`);
}
if (button.getBoundingClientRect().width <= 0) {
  throw new Error("button has no browser layout");
}

button.click();
button.click();

if (count.textContent !== "3" || doubled.textContent !== "6") {
  throw new Error(`unexpected updated state: ${count.textContent} / ${doubled.textContent}`);
}
if (root.querySelector('[data-testid="badge"]')?.textContent !== "Milestone!") {
  throw new Error("Show milestone badge did not render");
}
if (root.querySelectorAll('[data-testid="stars"] li').length !== 3) {
  throw new Error("For list did not render 3 stars");
}

dispose();
