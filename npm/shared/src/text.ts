type Coders = Pick<typeof globalThis, 'TextDecoder' | 'TextEncoder'>;

/**
 * `TextEncoder` und `TextDecoder` gibt es in Node.js, Browsern und Edge-Umgebungen. Nur Jest mit
 * jsdom verbirgt sie; dort liefert sie das Modul von Node.js.
 */
function coders(): Coders {
  if (typeof TextEncoder === 'function' && typeof TextDecoder === 'function') return globalThis;
  const { process } = globalThis as {
    process?: { getBuiltinModule?: (name: string) => Coders };
  };
  return process?.getBuiltinModule?.('node:util') ?? globalThis;
}

const { TextDecoder: Decoder, TextEncoder: Encoder } = coders();

/** Text zu UTF-8. */
export const encoder = new Encoder();
/** UTF-8 zu Text, eine Bytereihenfolge-Marke bleibt stehen. */
export const decoder = new Decoder('utf-8', { ignoreBOM: true });
