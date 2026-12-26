import * as wasm from '../pkg/threaded/wapuku_egui';
import { runWorker } from '../../wapuku-common-web/www/wasm-worker-base.js';

self.onmessage = ({ data }) => runWorker(wasm, data);
