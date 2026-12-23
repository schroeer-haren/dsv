//! Gepackte Dateien: ein ZIP-Archiv mit genau einer DSV-Datei.
//!
//! Den Rahmen liest und schreibt dieses Modul selbst; nur Deflate kommt von `miniz_oxide`.
//! Gleicher Inhalt ergibt gleiche Bytes, deshalb steht im Archiv keine Uhrzeit.

use alloc::{borrow::ToOwned, string::String, vec::Vec};

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;

use super::PackedFile;
use crate::diagnostic::{ArchiveProblem, PackError, ReadError};
use crate::document::lexer::BOM;
use crate::format::header;
use crate::schema::Version;

const LOCAL_HEADER: u32 = 0x0403_4b50;
const CENTRAL_HEADER: u32 = 0x0201_4b50;
const END_OF_DIRECTORY: u32 = 0x0605_4b50;

const LOCAL_HEADER_SIZE: usize = 30;
const CENTRAL_HEADER_SIZE: usize = 46;
const END_OF_DIRECTORY_SIZE: usize = 22;

const STORED: u16 = 0;
const DEFLATE: u16 = 8;
const FLAG_ENCRYPTED: u16 = 0x0001;
const FLAG_UTF8: u16 = 0x0800;
/// Benötigte ZIP-Version 2.0.
const ZIP_VERSION: u16 = 20;
/// 01.01.1980, der früheste Tag, den das Format kennt.
const DOS_DATE: u16 = 0x0021;
/// Stufe 6 ist der übliche Kompromiss; bei diesen Größen ist jede schnell.
const LEVEL: u8 = 6;

/// Ob die Daten ein ZIP-Archiv sind. Eine DSV-Datei beginnt nie so.
pub(crate) fn is_archive(data: &[u8]) -> bool {
    data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06")
}

/// Der einzige Inhalt eines Archivs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unpacked {
    pub(crate) name: String,
    pub(crate) content: Vec<u8>,
}

/// Entpackt höchstens `limit` Bytes.
///
/// Gedacht für Dateien von außen: Es zählt die tatsächliche Menge, nicht die Angabe im Archiv.
/// Ein Name mit Pfad wird abgewiesen, die Prüfsumme muss stimmen. Der Ordner `__MACOSX/`, den
/// macOS beim Komprimieren hinzufügt, bleibt außer Acht, zählt aber zur Grenze. Ein bloßer Ordner
/// ist keine Datei; steckt sie darin, sagt das ihr Name.
pub(crate) fn unpack(data: &[u8], limit: usize) -> Result<Unpacked, ReadError> {
    let problem = |reason| ReadError::InvalidArchive { reason };
    let damaged = || problem(ArchiveProblem::Damaged);

    let end = find_end(data).ok_or_else(damaged)?;
    let (entries, directory) = read_directory(data, end).map_err(problem)?;
    // Diese Werte sagen: Der richtige steht in den Zusatzfeldern von ZIP64.
    let is_zip64 =
        |entry: &Entry<'_>| [entry.size, entry.packed_size, entry.local].contains(&u32::MAX);
    if entries.iter().any(is_zip64) {
        return Err(problem(ArchiveProblem::Unsupported));
    }
    let total = entries.iter().fold(0_u64, |sum, entry| sum.saturating_add(entry.size.into()));
    if usize::try_from(total).map_or(true, |total| total > limit) {
        return Err(ReadError::TooLarge { limit });
    }

    let mut files = entries.iter().filter(|entry| {
        let is_folder = entry.name.ends_with(b"/") && entry.size == 0;
        !is_folder && !entry.name.starts_with(b"__MACOSX/")
    });
    let (Some(entry), None) = (files.next(), files.next()) else {
        return Err(problem(ArchiveProblem::WrongFileCount));
    };
    // Zuerst das Kennwort: Manche Programme nennen dann auch ein eigenes Verfahren.
    if entry.flags & FLAG_ENCRYPTED != 0 {
        return Err(problem(ArchiveProblem::Encrypted));
    }
    let is_deflated = match entry.method {
        DEFLATE => true,
        STORED => false,
        _ => return Err(problem(ArchiveProblem::Unsupported)),
    };
    let name = decode_name(entry)
        .filter(|name| is_plain_name(name))
        .ok_or_else(|| problem(ArchiveProblem::InvalidName))?;

    let packed = file_data(data, entry, directory).ok_or_else(damaged)?;
    let size = usize::try_from(entry.size).map_err(|_| damaged())?;
    let content = if is_deflated {
        // Die Angabe ist schon gegen `limit` geprüft; enthält das Archiv mehr, bricht das
        // Entpacken ab, bevor der Speicher belegt ist.
        decompress_to_vec_with_limit(packed, size).map_err(|_| damaged())?
    } else {
        packed.to_owned()
    };
    if content.len() != size || crc32(&content) != entry.checksum {
        return Err(damaged());
    }
    if is_archive(&content) {
        return Err(problem(ArchiveProblem::Nested));
    }
    Ok(Unpacked { name, content })
}

/// Packt eine DSV8-Datei.
pub(super) fn pack(name: &str, text: &str) -> Result<PackedFile, PackError> {
    // Der Inhalt zuerst: Eine DSV7-Datei heißt auch `.DSV7`, und das ist nicht ihr Fehler.
    let is_dsv8 = header(text).is_ok_and(|header| header.version == Version::Dsv8);
    if !is_dsv8 || text.starts_with(BOM) {
        return Err(PackError::NotDsv8);
    }
    let stem = name.len().checked_sub(".DSV8".len()).filter(|&length| length > 0);
    let suffix = stem.and_then(|length| name.get(length..));
    if !is_plain_name(name) || !suffix.is_some_and(|s| s.eq_ignore_ascii_case(".DSV8")) {
        return Err(PackError::InvalidName);
    }

    let content = text.as_bytes();
    let packed = compress_to_vec(content, LEVEL);
    let too_long = |_| PackError::NotDsv8;
    let name_length = u16::try_from(name.len()).map_err(|_| PackError::InvalidName)?;
    let size = u32::try_from(content.len()).map_err(too_long)?;
    let packed_size = u32::try_from(packed.len()).map_err(too_long)?;

    // Diese Felder folgen in beiden Köpfen gleich aufeinander.
    let mut common = Vec::with_capacity(26);
    put16(&mut common, &[ZIP_VERSION, FLAG_UTF8, DEFLATE, 0, DOS_DATE]);
    put32(&mut common, &[crc32(content), packed_size, size]);
    put16(&mut common, &[name_length, 0]);

    let overhead = LOCAL_HEADER_SIZE + CENTRAL_HEADER_SIZE + END_OF_DIRECTORY_SIZE;
    let mut archive = Vec::with_capacity(overhead + 2 * name.len() + packed.len());
    put32(&mut archive, &[LOCAL_HEADER]);
    archive.extend_from_slice(&common);
    archive.extend_from_slice(name.as_bytes());
    archive.extend_from_slice(&packed);

    let directory = u32::try_from(archive.len()).map_err(too_long)?;
    put32(&mut archive, &[CENTRAL_HEADER]);
    put16(&mut archive, &[ZIP_VERSION]);
    archive.extend_from_slice(&common);
    // Kommentar, Datenträger und Attribute sind leer, die Datei beginnt am Anfang.
    put16(&mut archive, &[0, 0, 0]);
    put32(&mut archive, &[0, 0]);
    archive.extend_from_slice(name.as_bytes());

    let end = u32::try_from(archive.len()).map_err(too_long)?;
    put32(&mut archive, &[END_OF_DIRECTORY]);
    put16(&mut archive, &[0, 0, 1, 1]);
    put32(&mut archive, &[end - directory, directory]);
    put16(&mut archive, &[0]);

    Ok(PackedFile { name: alloc::format!("{name}z"), bytes: archive })
}

fn put16(out: &mut Vec<u8>, values: &[u16]) {
    out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn put32(out: &mut Vec<u8>, values: &[u32]) {
    out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn read16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..)?.first_chunk()?;
    Some(u16::from_le_bytes(*bytes))
}

fn read32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..)?.first_chunk()?;
    Some(u32::from_le_bytes(*bytes))
}

/// Die obere Hälfte des Zeichensatzes CP437, in dem ZIP-Namen ohne Kennzeichen stehen.
const CP437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀\
                     αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// Der Name einer Datei im Archiv. Viele Programme schreiben Umlaute in UTF-8, ohne es zu
/// kennzeichnen, ältere in CP437.
fn decode_name(entry: &Entry<'_>) -> Option<String> {
    if let Ok(name) = core::str::from_utf8(entry.name) {
        return Some(name.to_owned());
    }
    if entry.flags & FLAG_UTF8 != 0 {
        return None;
    }
    let decode = |&byte: &u8| match byte.checked_sub(128) {
        None => Some(char::from(byte)),
        Some(high) => CP437.chars().nth(high.into()),
    };
    entry.name.iter().map(decode).collect()
}

/// So viele Bytes fasst ein Dateiname auf jedem üblichen System.
const MAX_NAME: usize = 255;

/// Zeichen, die die Schreibrichtung ändern: `a\u{202e}exe.DSV8` sähe aus wie `a8VSD.exe`.
const fn is_direction(c: char) -> bool {
    matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Ein bloßer Dateiname: kein Pfad, keine Steuer- oder Richtungszeichen, nicht `.` oder `..`.
fn is_plain_name(name: &str) -> bool {
    name.len() <= MAX_NAME
        && !matches!(name, "" | "." | "..")
        && !name
            .contains(|c: char| matches!(c, '/' | '\\' | ':') || c.is_control() || is_direction(c))
}

/// Sucht das Verzeichnisende; dahinter steht höchstens ein Kommentar des Archivs.
fn find_end(data: &[u8]) -> Option<usize> {
    let last = data.len().checked_sub(END_OF_DIRECTORY_SIZE)?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last).rev().find(|&offset| {
        let ends_here = || {
            let comment = read16(data, offset + 20).map(usize::from);
            comment == Some(last - offset)
        };
        read32(data, offset) == Some(END_OF_DIRECTORY) && ends_here()
    })
}

/// Ein Eintrag im Verzeichnis des Archivs.
struct Entry<'a> {
    name: &'a [u8],
    flags: u16,
    method: u16,
    checksum: u32,
    packed_size: u32,
    size: u32,
    /// Stelle des lokalen Kopfs.
    local: u32,
}

/// Liest das Verzeichnis und seine Stelle. Maßgeblich sind seine Angaben, nicht die lokalen.
fn read_directory(data: &[u8], end: usize) -> Result<(Vec<Entry<'_>>, usize), ArchiveProblem> {
    let damaged = ArchiveProblem::Damaged;
    let disk = read16(data, end + 4).ok_or(damaged)?;
    let count = read16(data, end + 10).ok_or(damaged)?;
    let start = read32(data, end + 16).ok_or(damaged)?;
    if disk != 0 || count == u16::MAX || start == u32::MAX {
        // Mehrteilig oder ZIP64.
        return Err(ArchiveProblem::Unsupported);
    }
    let start = usize::try_from(start).map_err(|_| damaged)?;
    let directory = data.get(..end).ok_or(damaged)?;

    let mut entries = Vec::new();
    let mut offset = start;
    for _ in 0..count {
        let (entry, next) = read_entry(directory, offset).ok_or(damaged)?;
        entries.push(entry);
        offset = next;
    }
    Ok((entries, start))
}

/// Liest einen Eintrag und die Stelle des nächsten.
fn read_entry(directory: &[u8], offset: usize) -> Option<(Entry<'_>, usize)> {
    let header = directory.get(offset..)?;
    if read32(header, 0)? != CENTRAL_HEADER {
        return None;
    }
    let length = |at| read16(header, at).map(usize::from);
    let name_end = CENTRAL_HEADER_SIZE + length(28)?;
    let entry = Entry {
        name: header.get(CENTRAL_HEADER_SIZE..name_end)?,
        flags: read16(header, 8)?,
        method: read16(header, 10)?,
        checksum: read32(header, 16)?,
        packed_size: read32(header, 20)?,
        size: read32(header, 24)?,
        local: read32(header, 42)?,
    };
    // Hinter dem Namen stehen Zusatzfeld und Kommentar.
    let next = offset + name_end + length(30)? + length(32)?;
    (next <= directory.len()).then_some((entry, next))
}

/// Die gepackten Bytes eines Eintrags. Sie stehen vor dem Verzeichnis.
fn file_data<'a>(data: &'a [u8], entry: &Entry<'_>, directory: usize) -> Option<&'a [u8]> {
    let files = data.get(..directory)?;
    let header = files.get(usize::try_from(entry.local).ok()?..)?;
    if read32(header, 0)? != LOCAL_HEADER {
        return None;
    }
    // Name und Zusatzfeld können hier andere Längen haben als im Verzeichnis. Die Größen des
    // lokalen Kopfs sind bei einem Data Descriptor 0 und bleiben unbeachtet.
    let start =
        LOCAL_HEADER_SIZE + usize::from(read16(header, 26)?) + usize::from(read16(header, 28)?);
    header.get(start..)?.get(..usize::try_from(entry.packed_size).ok()?)
}

/// Prüfsumme nach CRC-32.
fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(u32::MAX, |crc, &byte| {
        let [low, ..] = crc.to_le_bytes();
        // Der Index ist ein Byte und die Tabelle hat 256 Einträge.
        crc >> 8 ^ CRC_TABLE.get(usize::from(low ^ byte)).copied().unwrap_or_default()
    })
}

const CRC_TABLE: [u32; 256] = crc_table();

#[allow(
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    reason = "zur Übersetzungszeit"
)]
const fn crc_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 { value >> 1 ^ 0xedb8_8320 } else { value >> 1 };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;
    use crate::diagnostic::Language;

    const TEXT: &str = "FORMAT:Vereinsmeldeliste;8;\r\nDATEIENDE\r\n";
    const NAME: &str = "2027-01-10-Haren-SVHaren-Me.DSV8";
    const LIMIT: usize = 1 << 20;

    fn packed() -> Vec<u8> {
        pack(NAME, TEXT).unwrap().bytes
    }

    fn reason(data: &[u8]) -> ArchiveProblem {
        match unpack(data, LIMIT) {
            Err(ReadError::InvalidArchive { reason }) => reason,
            other => panic!("{other:?}"),
        }
    }

    /// Ein Archiv ohne Kompression mit beliebigen Einträgen: Name, Inhalt, Größenangabe.
    fn stored(entries: &[(&[u8], &[u8], u32)]) -> Vec<u8> {
        let (mut archive, mut directory) = (Vec::new(), Vec::new());
        for &(name, content, size) in entries {
            let local = u32::try_from(archive.len()).unwrap();
            let mut common = Vec::new();
            put16(&mut common, &[ZIP_VERSION, 0, STORED, 0, DOS_DATE]);
            put32(&mut common, &[crc32(content), u32::try_from(content.len()).unwrap(), size]);
            put16(&mut common, &[u16::try_from(name.len()).unwrap(), 0]);
            put32(&mut archive, &[LOCAL_HEADER]);
            archive.extend([&common[..], name, content].concat());
            put32(&mut directory, &[CENTRAL_HEADER]);
            put16(&mut directory, &[ZIP_VERSION]);
            directory.extend(&common);
            put16(&mut directory, &[0, 0, 0]);
            put32(&mut directory, &[0, local]);
            directory.extend(name);
        }
        let count = u16::try_from(entries.len()).unwrap();
        let start = u32::try_from(archive.len()).unwrap();
        archive.extend(&directory);
        put32(&mut archive, &[END_OF_DIRECTORY]);
        put16(&mut archive, &[0, 0, count, count]);
        put32(&mut archive, &[u32::try_from(directory.len()).unwrap(), start]);
        put16(&mut archive, &[0]);
        archive
    }

    fn file<'a>(name: &'a str, content: &'a str) -> (&'a [u8], &'a [u8], u32) {
        (name.as_bytes(), content.as_bytes(), u32::try_from(content.len()).unwrap())
    }

    #[test]
    fn hin_und_zurueck() {
        let archive = pack(NAME, TEXT).unwrap();
        assert_eq!(archive.name, "2027-01-10-Haren-SVHaren-Me.DSV8z");
        assert!(is_archive(&archive.bytes));
        let expected = Unpacked { name: NAME.to_owned(), content: TEXT.into() };
        assert_eq!(unpack(&archive.bytes, LIMIT), Ok(expected));
        assert_eq!(packed(), packed());
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn packt_nur_dsv8() {
        for name in ["", ".DSV8", "a.DSV7", "x/a.DSV8", "C:a.DSV8", "a\n.DSV8", "ü"] {
            assert_eq!(pack(name, TEXT), Err(PackError::InvalidName), "{name:?}");
        }
        let bom = alloc::format!("{BOM}{TEXT}");
        for text in ["", "x", "FORMAT:Vereinsmeldeliste;7;\r\n", &bom] {
            assert_eq!(pack(NAME, text), Err(PackError::NotDsv8), "{text:?}");
        }
    }

    #[test]
    fn begrenzt_die_entpackte_menge() {
        assert!(unpack(&packed(), TEXT.len()).is_ok());
        let limit = TEXT.len() - 1;
        assert_eq!(unpack(&packed(), limit), Err(ReadError::TooLarge { limit }));

        // Ein Archiv, das mehr enthält, als es angibt.
        let zeros = vec![b' '; 1 << 22];
        let bomb = compress_to_vec(&zeros, LEVEL);
        let mut archive = stored(&[(NAME.as_bytes(), &bomb, 10)]);
        let start = archive.len() - END_OF_DIRECTORY_SIZE - CENTRAL_HEADER_SIZE - NAME.len();
        archive[start + 10] = 8;
        assert_eq!(reason(&archive), ArchiveProblem::Damaged);

        // Auch die Beigaben von macOS zählen mit.
        let archive = stored(&[file(NAME, TEXT), ("__MACOSX/x".as_bytes(), b"", u32::MAX - 1)]);
        assert_eq!(unpack(&archive, LIMIT), Err(ReadError::TooLarge { limit: LIMIT }));
    }

    #[test]
    fn verlangt_genau_eine_datei_ohne_pfad() {
        let mac = file("__MACOSX/._a", "x");
        assert_eq!(unpack(&stored(&[mac, file(NAME, TEXT)]), LIMIT).unwrap().name, NAME);
        assert_eq!(reason(&stored(&[])), ArchiveProblem::WrongFileCount);
        assert_eq!(reason(&stored(&[mac])), ArchiveProblem::WrongFileCount);
        let two = stored(&[file("a.DSV8", TEXT), file("b.DSV8", TEXT)]);
        assert_eq!(reason(&two), ArchiveProblem::WrongFileCount);
        let folder = file("x/", "");
        assert_eq!(reason(&stored(&[folder])), ArchiveProblem::WrongFileCount);
        let inside = stored(&[folder, file("x/a.DSV8", TEXT)]);
        assert_eq!(reason(&inside), ArchiveProblem::InvalidName);
        assert!(unpack(&stored(&[folder, file(NAME, TEXT)]), LIMIT).is_ok());
        let long = "a".repeat(251) + ".DSV8";
        assert!(unpack(&stored(&[file(&long[1..], TEXT)]), LIMIT).is_ok());
        let direction = ["a\u{202e}b.DSV8", "\u{2066}a.DSV8", "\u{200f}a.DSV8", &long];
        for name in direction {
            assert_eq!(pack(name, TEXT), Err(PackError::InvalidName), "{name:?}");
        }
        let nested =
            stored(&[(NAME.as_bytes(), &packed(), u32::try_from(packed().len()).unwrap())]);
        assert_eq!(reason(&nested), ArchiveProblem::Nested);
        let names = ["../a.DSV8", "/a.DSV8", "x\\a.DSV8", "C:a.DSV8", "..", "a\0.DSV8"];
        for name in names.into_iter().chain(direction) {
            assert_eq!(
                reason(&stored(&[file(name, TEXT)])),
                ArchiveProblem::InvalidName,
                "{name:?}"
            );
        }
    }

    #[test]
    fn liest_umlaute_ohne_kennzeichen() {
        assert_eq!(CP437.chars().count(), 128);
        for name in [&b"M\x81nchen.DSV8"[..], "München.DSV8".as_bytes()] {
            let content = (name, TEXT.as_bytes(), u32::try_from(TEXT.len()).unwrap());
            assert_eq!(unpack(&stored(&[content]), LIMIT).unwrap().name, "München.DSV8");
        }
        // Als UTF-8 gekennzeichnet, aber keins.
        let mut archive = stored(&[(b"M\x81nchen.DSV8", b"", 0)]);
        let directory = archive.len() - END_OF_DIRECTORY_SIZE - CENTRAL_HEADER_SIZE - 12;
        archive[directory + 9] = 8;
        assert_eq!(reason(&archive), ArchiveProblem::InvalidName);
    }

    #[test]
    fn nennt_zip64_beim_namen() {
        let archive = stored(&[(NAME.as_bytes(), TEXT.as_bytes(), u32::MAX)]);
        assert_eq!(reason(&archive), ArchiveProblem::Unsupported);
        let error = ReadError::InvalidArchive { reason: ArchiveProblem::Unsupported };
        assert!(error.message(Language::De).contains("ZIP64"));
    }

    #[test]
    fn erkennt_beschaedigte_und_fremde_archive() {
        let archive = packed();
        // Abgeschnitten, an jeder Stelle.
        for length in 0..archive.len() {
            assert!(unpack(&archive[..length], LIMIT).is_err(), "{length}");
        }
        // Ein Byte des gepackten Inhalts.
        let mut changed = archive.clone();
        changed[LOCAL_HEADER_SIZE + NAME.len() + 3] ^= 0xff;
        assert_eq!(reason(&changed), ArchiveProblem::Damaged);

        let directory = archive.len() - END_OF_DIRECTORY_SIZE - CENTRAL_HEADER_SIZE - NAME.len();
        let mut encrypted = archive.clone();
        encrypted[directory + 8] |= 1;
        assert_eq!(reason(&encrypted), ArchiveProblem::Encrypted);
        encrypted[directory + 10] = 99;
        assert_eq!(reason(&encrypted), ArchiveProblem::Encrypted);
        let mut lzma = archive.clone();
        lzma[directory + 10] = 14;
        assert_eq!(reason(&lzma), ArchiveProblem::Unsupported);

        // Ein Kommentar des Archivs stört nicht.
        let mut commented = archive;
        let length = commented.len();
        commented[length - 2] = 2;
        commented.extend(b"ok");
        assert!(unpack(&commented, LIMIT).is_ok());
    }
}
