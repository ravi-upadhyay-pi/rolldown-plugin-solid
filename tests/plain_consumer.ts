import type { CounterProps } from "@solid-test-fixture/counter";

export function describeCounter(props: CounterProps): string {
  return `${props.label}: ${props.initial ?? 0}`;
}
