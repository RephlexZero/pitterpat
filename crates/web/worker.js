const from = new URL(location).searchParams;
const { default: start } = await import(from.get("js"));
await start({ module_or_path: from.get("wasm") });
