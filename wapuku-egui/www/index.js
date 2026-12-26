import * as inline from '../pkg/wapuku_egui';
import * as threaded from '../pkg/threaded/wapuku_egui';
import { startPool } from '../../wapuku-common-web/www/wasm-worker-base.js';

async function start() {
    if (self.crossOriginIsolated && typeof Worker !== 'undefined' &&
        typeof SharedArrayBuffer !== 'undefined') {
        try {
            const threads = Math.min(4, navigator.hardwareConcurrency || 2);
            const workers = await startPool(threaded, threads);
            console.info('Wapuku Rayon pool ready', threads);
            for (const worker of workers) {
                worker.onerror = event => console.error('Wapuku worker failed', event.message);
            }
            return threaded.run();
        } catch (error) {
            console.warn('Wapuku worker initialization failed, using inline Wasm', error);
        }
    }
    await inline.default();
    console.info('Wapuku inline mode');
    return inline.run();
}

start().catch(console.error);
