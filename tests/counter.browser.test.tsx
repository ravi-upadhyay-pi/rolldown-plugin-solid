// Verifies Solid v2 JSX compilation, real browser layout, and computed CSS module styles in Chrome.
import { flush } from "solid-js";
import { cleanup, fireEvent, render, screen } from "@solidjs/testing-library";
import { Counter } from "@solid-test-fixture/counter";

/** Fails the test run with `message` when `condition` is falsy. */
function assert(condition: unknown, message: string): asserts condition {
  if (!condition) {
    throw new Error(message);
  }
}

// Arrange: mount the counter and confirm initial layout and non-milestone style.
render(() => <Counter initial={1} label="Browser Stars" />);
const card = screen.getByTestId("card");
const button = screen.getByRole("button", { name: "Add" });
assert(screen.getByTestId("title").textContent === "Browser Stars", "unexpected title");
assert(screen.getByTestId("count").textContent === "1", "unexpected initial count");
assert(screen.getByTestId("doubled").textContent === "2", "unexpected initial doubled");
assert(button.getBoundingClientRect().width > 0, "button has no browser layout");
const classCount = () => card.classList.length;
assert(classCount() === 1, `expected 1 CSS module class, got ${card.className}`);
assert(getComputedStyle(card).fontWeight !== "700", "milestone style active too early");

// Act: increment twice and flush Solid v2's asynchronous batching.
fireEvent.click(button);
fireEvent.click(button);
flush();

// Assert: updated DOM and computed CSS module font weight reflect the milestone state.
assert(screen.getByTestId("count").textContent === "3", "unexpected updated count");
assert(screen.getByTestId("doubled").textContent === "6", "unexpected updated doubled");
assert(screen.getByTestId("badge").textContent === "Milestone!", "missing milestone badge");
assert(screen.getByTestId("stars").querySelectorAll("li").length === 3, "expected 3 stars");
assert(classCount() === 2, `expected milestone class to be added, got ${card.className}`);
assert(getComputedStyle(card).fontWeight === "700", "milestone CSS module style did not apply");

cleanup();
