import { console } from "./console.js";

for (const [name, value] of Object.entries({ console })) {
  Object.defineProperty(globalThis, name, {
    value, writable: true, configurable: true, enumerable: true,
  });
}
delete globalThis.__native;
