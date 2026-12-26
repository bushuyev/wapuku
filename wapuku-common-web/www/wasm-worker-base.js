export async function startPool(threaded, threads) {
    const { memory } = await threaded.default();
    const module = threaded.worker_module();
    const workers = [];
    let timeout;
    try {
        await new Promise((resolve, reject) => {
            timeout = setTimeout(() => reject(new Error('Rayon startup timed out')), 30000);
            // build_global waits for its threads. Only the coordinator may block.
            for (let i = 0; i <= threads; i++) {
                const coordinator = i === threads;
                const name = coordinator ? 'wapuku-model' : 'wapuku-rayon-' + i;
                const worker = new Worker('./wasm-worker.js', { name });
                workers.push(worker);
                worker.onerror = event => reject(new Error(name + ': ' + event.message));
                if (coordinator) {
                    worker.onmessage = ({ data }) => {
                        if (data === threads) resolve();
                        else reject(new Error('Unexpected Rayon pool size'));
                    };
                }
                worker.postMessage({ module, memory, threads, coordinator });
            }
        });
        return workers;
    } catch (error) {
        for (const worker of workers) worker.terminate();
        throw error;
    } finally {
        clearTimeout(timeout);
    }
}

export function runWorker(wasm, { module, memory, threads, coordinator }) {
    wasm.initSync({ module, memory });
    if (coordinator) {
        self.postMessage(wasm.init_pool(threads));
        wasm.run_in_pool();
    } else {
        wasm.init_worker();
    }
}
