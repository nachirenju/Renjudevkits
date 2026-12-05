// Prebuilt transport shim only: all rules and search remain in the WASM module.
self.onmessage = async ({ data }) => {
  try {
    const module = await import(data.moduleUrl);
    await module.default();
    self.postMessage({ result: module.analyze_tactics(data.request) });
  } catch (error) {
    self.postMessage({ error: String(error) });
  }
};
