import init, { legacy_run } from '../pkg/wapuku_ui';

self.onmessage = async ({ data: [, memory] }) => {
    await init({ memory });
    self.onmessage = ({ data: [command, ptr] }) => {
        if (command === 'run_in_pool') legacy_run(ptr);
    };
    self.postMessage('done');
};
