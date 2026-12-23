// `use(init())` unter <Suspense> mit einer Error Boundary, auf Wunsch im Strict Mode.
import { init, read } from '@schroeer-haren/dsv-web';
import { Component, createElement as h, StrictMode, Suspense, use } from 'react';
import { createRoot } from 'react-dom/client';

globalThis.aufrufe = 0;

function Inhalt() {
  globalThis.aufrufe++;
  use(init());
  let code;
  try {
    read('');
  } catch (error) {
    code = error.code;
  }
  return h('p', { id: 'bereit' }, code);
}

class Grenze extends Component {
  state = { error: undefined };
  static getDerivedStateFromError = (error) => ({ error });
  nochmal = () => {
    void init(undefined, { retry: true });
    this.setState({ error: undefined });
  };
  render() {
    const { error } = this.state;
    if (error === undefined) return this.props.children;
    return h('button', { role: 'alert', onClick: this.nochmal }, error.code);
  }
}

const seite = h(
  Grenze,
  null,
  h(Suspense, { fallback: h('p', { id: 'laden' }, 'lädt') }, h(Inhalt)),
);
const streng = location.search === '?streng';
createRoot(document.getElementById('root')).render(streng ? h(StrictMode, null, seite) : seite);
