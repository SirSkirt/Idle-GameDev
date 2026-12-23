// The only file that knows how to reach the Rust side: Tauri in the app, HTTP on the dev server.
const tauri = window.__TAURI__?.core.invoke;
const send = tauri ?? (async (command, args = {}) => {
  const res = await fetch(`/api/${command}`, { method: 'POST', body: JSON.stringify(args) });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
});

// One call at a time, so an older answer can never overwrite a newer one.
let queue = Promise.resolve();
export function call(command, args) {
  const result = queue.then(() => send(command, args));
  queue = result.catch(() => {});
  return result;
}
