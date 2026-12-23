use dsv::vereinsmeldeliste::{
    Abschnitt, Kampfrichter, Person, Staffel, Staffelstart, Start, Verein, Wettkampf,
};
use dsv::{
    Bahnlaenge, Erzeuger, Geschlecht, Kampfrichtergruppe, Kontakt, Strecke, Technik, Veranstaltung,
    Vereinsmeldeliste, Version, Wertungsklasse, Wettkampfart, WriteOptions, Zeitmessung,
};

use crate::Test;

/// 8.2 ohne Ausschreibung: Abschnitte und Wettkämpfe von Hand.
fn meldung() -> Result<Vereinsmeldeliste, Box<dyn std::error::Error>> {
    let mut meldung = Vereinsmeldeliste::new(
        Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
        Veranstaltung::new(
            "Neujahrsschwimmen",
            "Haren",
            Bahnlaenge::Meter25,
            Zeitmessung::Automatisch,
        ),
        Verein::new("SV Musterstadt", "GER").kennzahl("1234".parse()?).landesverband(9),
        Kontakt::new("Meier, Anna", "anna@example.org"),
    );
    meldung.abschnitte = vec![
        Abschnitt::new(1, "2027-01-10".parse()?, "09:00".parse()?),
        Abschnitt::new(2, "2027-01-10".parse()?, "14:00".parse()?),
    ];
    let entscheidung = Wettkampfart::Entscheidung;
    meldung.wettkaempfe = vec![
        Wettkampf::new(
            1,
            entscheidung.clone(),
            1,
            Strecke::einzel(50),
            Technik::Freistil,
            Geschlecht::Weiblich,
        ),
        Wettkampf::new(
            12,
            entscheidung,
            2,
            Strecke::staffel(4, 50),
            Technik::Freistil,
            Geschlecht::Weiblich,
        ),
    ];

    meldung.personen = vec![
        Person::new(1, "Schmidt, Lea", Geschlecht::Weiblich, 2012)
            .dsv_id(123456)
            .start(Start::new(1).meldezeit("32,10".parse()?)),
        Person::new(2, "Berg, Mia", Geschlecht::Weiblich, 2012),
        Person::new(3, "Lang, Ida", Geschlecht::Weiblich, 2013),
        Person::new(4, "Kurz, Eva", Geschlecht::Weiblich, 2013),
    ];
    meldung.staffeln.push(
        Staffel::new(1, 1, Wertungsklasse::jahrgang(2012, 2013))
            .start(Staffelstart::new(12).meldezeit("2:18,40".parse()?).besetzung([1, 2, 3, 4])),
    );
    meldung.kampfrichter.push(
        Kampfrichter::new("Meier, Jan", Kampfrichtergruppe::Wettkampfrichter)
            .geschlecht(Geschlecht::Maennlich)
            .einsatz(1)
            .einsatz(2),
    );
    Ok(meldung)
}

#[test]
fn meldung_schreiben() -> Test {
    let datei = dsv::write(&meldung()?, Version::Dsv8)?;
    assert_eq!(datei.name(), "2027-01-10-Haren-SVMusterstadt-Me.DSV8");
    let gepackt = datei.pack()?;
    assert_eq!(gepackt.name, "2027-01-10-Haren-SVMusterstadt-Me.DSV8z");
    assert_eq!(dsv::read_as::<Vereinsmeldeliste>(&gepackt.bytes)?.liste.personen.len(), 4);
    Ok(())
}

/// 8.3: Jemanden nachmelden.
#[test]
fn nachmelden() -> Test {
    let bytes = dsv::write(&meldung()?, Version::Dsv8)?.into_text();
    let gelesen = dsv::read_as::<Vereinsmeldeliste>(&bytes)?;
    let version = gelesen.version;
    let mut meldung = gelesen.liste;
    meldung
        .personen
        .push(Person::new(5, "Neu, Pia", Geschlecht::Weiblich, 2012).start(Start::new(1)));
    let datei = WriteOptions::new(version).sequence_number(2).write(&meldung)?;
    assert_eq!(datei.name(), "2027-01-10-Haren2-SVMusterstadt-Me.DSV8");
    Ok(())
}
