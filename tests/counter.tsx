import { For, Show, createMemo, createSignal, type Component } from "solid-js";
import styles from "./counter.module.css";

/** Props for the test fixture counter component. */
export interface CounterProps {
  initial?: number;
  label: string;
}

/** Solid v2 fixture component exercising signals, memos, `<Show>`, `<For>`, and CSS modules. */
export const Counter: Component<CounterProps> = (props) => {
  const [count, setCount] = createSignal<number>(props.initial ?? 0);
  const doubled = createMemo(() => count() * 2);
  const stars = createMemo(() => Array.from({ length: count() }, (_, idx) => idx + 1));
  return (
    <section class={[styles.card, count() >= 3 && styles.milestone]} data-testid="card">
      <h2 data-testid="title">{props.label}</h2>
      <p data-testid="count">{count()}</p>
      <p data-testid="doubled">{doubled()}</p>
      <Show when={count() >= 3}>
        <p data-testid="badge">Milestone!</p>
      </Show>
      <ul data-testid="stars">
        <For each={stars()}>{(n) => <li>Star {n}</li>}</For>
      </ul>
      <button data-testid="inc" type="button" onClick={() => setCount((c) => c + 1)}>
        Add
      </button>
    </section>
  );
};
