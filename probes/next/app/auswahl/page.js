'use client';

import { init, read } from '@schroeer-haren/dsv';
import { useState } from 'react';

// Läuft im Browser und wird vorher auf dem Server dargestellt.
export default function Auswahl() {
  const [zahl, setZahl] = useState();
  const oeffne = async ({ target }) => {
    await init();
    setZahl(read(await target.files[0].arrayBuffer()).diagnostics.length);
  };
  return (
    <>
      <input type="file" onChange={oeffne} />
      {zahl !== undefined && <p>{zahl} Befunde</p>}
    </>
  );
}
