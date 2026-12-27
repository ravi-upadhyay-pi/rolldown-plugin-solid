import assert from "node:assert/strict";
import test from "node:test";
import { createComponent } from "solid-js";
import { render } from "solid-js/web";
import { Counter } from "@solid-test-fixture/counter";

test("Counter renders fine-grained reactive JSX, Show, and For updates", () => {
  const root = document.createElement("div");
  document.body.appendChild(root);
  const dispose = render(() => createComponent(Counter, { initial: 1, label: "Stars" }), root);

  const count = root.querySelector('[data-testid="count"]')!;
  const doubled = root.querySelector('[data-testid="doubled"]')!;
  const button = root.querySelector('[data-testid="inc"]') as HTMLButtonElement;

  assert.equal(count.textContent, "1");
  assert.equal(doubled.textContent, "2");
  assert.equal(root.querySelector('[data-testid="badge"]'), null);
  assert.equal(root.querySelectorAll('[data-testid="stars"] li').length, 1);

  button.click();
  button.click();

  assert.equal(count.textContent, "3");
  assert.equal(doubled.textContent, "6");
  assert.equal(root.querySelector('[data-testid="badge"]')?.textContent, "Milestone!");
  assert.equal(root.querySelectorAll('[data-testid="stars"] li').length, 3);

  dispose();
  root.remove();
});
