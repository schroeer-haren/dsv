// Die Hülle aus `crates/dsv-node`. Der Lader `index.js` entsteht mit `napi build`.
import type { Bridge } from '../../shared/src/bridge.js';

declare const native: Bridge;
export default native;
