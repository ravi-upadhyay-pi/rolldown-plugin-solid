import { Greeting } from "./ssr_greeting";

// @ts-expect-error Plugin typings must only be visible to targets that attach the plugin.
export type LeakedMarker = SolidSsrMarker;

export const greetingRef = Greeting;
