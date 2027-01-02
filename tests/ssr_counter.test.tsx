// Verifies custom `solid_plugin(generate = "ssr", hydratable = True)` emits SSR markup in Node
// and receives `@solidjs/web` runtime_deps and scoped `typings` from the plugin.
import { renderToString } from "@solidjs/web";
import { Greeting } from "./ssr_greeting";

// Arrange: pass a value typed with the plugin-scoped declaration.
const name: SolidSsrMarker = "Solid";

// Act: render the component to an HTML string under Node.
const html = renderToString(() => <Greeting name={name} />);

// Assert: output contains server-rendered markup.
if (!html.includes("Hello") || !html.includes("Solid") || !html.includes('data-testid="greeting"')) {
  throw new Error(`unexpected SSR output: ${html}`);
}
