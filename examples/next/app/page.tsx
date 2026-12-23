import { Ergebnisse } from './Ergebnisse';

// Eine Seite vom Server; nur die Auswahl selbst läuft im Browser.
export default function Page() {
  return (
    <main>
      <h1>Ergebnisse anzeigen</h1>
      <Ergebnisse />
    </main>
  );
}
