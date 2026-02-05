// Rinf {{VERSION}} - {{MODULE_NAME}}

(async () => {
  'use strict';

  const wasmPath = new URL(import.meta.url)
    .pathname
    .replace('_loader.js', '.js');

  try {
    const module = await import(wasmPath);
    const init = module.default;

    globalThis.wasmBindings = module;
    await init();

    window.rinfBindings?.completeRinfLoad?.();
    delete window.rinfBindings?.completeRinfLoad;
  } catch (error) {
    console.error('[Rinf] WASM load failed:', error);

    if (error.message?.includes('CSP')) {
      console.error('[Rinf] Add to manifest.json:');
      console.error('  "content_security_policy": {');
      console.error('    "extension_pages": "script-src \'self\' \'wasm-unsafe-eval\'; object-src \'self\';"');
      console.error('  }');
    }

    throw error;
  }
})();
