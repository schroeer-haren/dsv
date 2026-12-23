import { connect } from '../../shared/src/bridge.js';
import { loadNative } from './native.js';

connect(loadNative());

export * from '../../shared/src/index.js';
