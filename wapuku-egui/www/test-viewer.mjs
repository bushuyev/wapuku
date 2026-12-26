// Run the browser worker protocol on Node's worker_threads. Only the DOM and
// file picker are bypassed. The assertions inspect the text painted by egui.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';
import { isMainThread, parentPort, Worker } from 'node:worker_threads';
import { runWorker, startPool } from '../../wapuku-common-web/www/wasm-worker-base.js';
import * as threaded from '../target/smoke/threaded/wapuku_egui.js';
import * as inline from '../target/smoke/wapuku_egui.js';

async function checkViewer(wasm, threads) {
    const viewer = new wasm.Viewer();
    assert.equal(viewer.polars_threads(), threads);
    async function nextView() {
        for (;;) {
            const text = viewer.poll();
            if (text !== undefined) return text;
            await delay(10);
        }
    }

    viewer.load('cities.csv', new TextEncoder().encode('city,count\nBerlin,42\nTokyo,23\n'));
    const summary = await nextView();
    assert.ok(summary.includes('cities.csv|Shape:|(2, 2)'));
    assert.ok(summary.includes('min: 23.0, avg: 32.5, max: 42.0'));
    const rows = await nextView();
    assert.ok(rows.includes('city|count|"Berlin"|42|"Tokyo"|23'));
    assert.ok(!rows.includes('n/a'));

    viewer.load('sample.parquet', readFileSync(new URL('./data/userdata1.parquet', import.meta.url)));
    assert.ok((await nextView()).includes('sample.parquet|Shape:|(1000, 13)'));
    assert.ok((await nextView()).includes('1|"Amanda"|"Jordan"'));
    // Exercise CSV chunking and memory growth after another file has loaded.
    const csv = 'id,city,amount\n' + '1,Berlin,42\n2,Tokyo,23\n'.repeat(50000);
    viewer.load('large.csv', new TextEncoder().encode(csv));
    assert.ok((await nextView()).includes('large.csv|Shape:|(100000, 3)'));
    assert.ok((await nextView()).includes('1|"Berlin"|42|2|"Tokyo"|23'));
    viewer.free();
    console.log('CSV and Parquet views passed with', threads, 'Polars thread(s)');
}

globalThis.self = globalThis;
if (isMainThread) {
    globalThis.Worker = class extends Worker {
        constructor() {
            super(new URL(import.meta.url));
            this.on('error', error => this.onerror(error));
            this.on('message', data => this.onmessage({ data }));
        }
    };
    const timer = setTimeout(() => { throw new Error('Viewer timed out'); }, 60000);
    let workers = [];
    try {
        threaded.initSync({ module: readFileSync('target/smoke/threaded/wapuku_egui_bg.wasm') });
        workers = await startPool(threaded, 4);
        await checkViewer(threaded, 4);
        inline.initSync({ module: readFileSync('target/smoke/wapuku_egui_bg.wasm') });
        await checkViewer(inline, 1);
    } finally {
        clearTimeout(timer);
        await Promise.all(workers.map(worker => worker.terminate()));
    }
} else {
    self.postMessage = data => parentPort.postMessage(data);
    parentPort.once('message', data => runWorker(threaded, data));
}
