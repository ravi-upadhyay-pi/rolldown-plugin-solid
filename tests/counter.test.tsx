// Verifies Solid v2 JSX compilation, reactivity, and CSS module class toggling under `happy-dom`.
import { flush } from "solid-js";
import { cleanup, fireEvent, render, screen } from "@solidjs/testing-library";
import { Counter } from "@solid-test-fixture/counter";

/** Fails the test run with `message` when `condition` is falsy. */
function assert(condition: unknown, message: string): asserts condition {
  if (!condition) {
    throw new Error(message);
  }
}

render(() => <Counter initial={1} label="Stars" />);

const card = screen.getByTestId("card");
const initialClasses = Array.from(card.classList);
assert(screen.getByTestId("title").textContent === "Stars", "unexpected title");
assert(screen.getByTestId("count").textContent === "1", "unexpected initial count");
assert(screen.getByTestId("doubled").textContent === "2", "unexpected initial doubled");
assert(screen.queryByTestId("badge") === null, "milestone badge rendered too early");
assert(screen.getByTestId("stars").querySelectorAll("li").length === 1, "expected 1 star");
assert(initialClasses.length === 1, `expected 1 CSS module class, got ${initialClasses.join(",")}`);

const button = screen.getByRole("button", { name: "Add" });
fireEvent.click(button);
fireEvent.click(button);
// Solid v2 batches signal updates asynchronously; flush commits DOM updates synchronously.
flush();

assert(screen.getByTestId("count").textContent === "3", "unexpected updated count");
assert(screen.getByTestId("doubled").textContent === "6", "unexpected updated doubled");
assert(screen.getByTestId("badge").textContent === "Milestone!", "missing milestone badge");
assert(screen.getByTestId("stars").querySelectorAll("li").length === 3, "expected 3 stars");
assert(card.classList.length === 2, `expected milestone class to be added, got ${card.className}`);

cleanup();
