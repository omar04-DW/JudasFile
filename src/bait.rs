//! Makes the decoys. They are real documents that open normally, full of invented things, and
//! different on every computer: a thief cannot learn to recognise them by reading this code.

use crate::win::{self, roll};
use std::{fs, io, path::{Path, PathBuf}};

const DAY: i64 = 86_400_000;

fn pick<'a>(items: &[&'a str]) -> &'a str {
    items[roll(items.len())]
}

const FIRST: [&str; 16] = ["Camille", "Lucas", "Inès", "Yanis", "Chloé", "Hugo", "Sarah", "Nathan", "Léa", "Karim", "Manon", "Adam", "Jade", "Théo", "Lina", "Paul"];
const LAST: [&str; 16] = ["Moreau", "Lefevre", "Garnier", "Benali", "Rousseau", "Faure", "Marchand", "Dumas", "Perrin", "Haddad", "Colin", "Barbier", "Renaud", "Leroux", "Gauthier", "Schmitt"];
const SERVICES: [&str; 18] = ["Banque en ligne", "Messagerie", "Impôts", "Assurance maladie", "Opérateur mobile", "Box internet", "Cloud photos", "Boutique", "Billets de train", "Mutuelle", "Électricité", "École", "Réseau social", "Musique", "Vidéo", "Forum", "Livre de paie", "Location"];
const WORDS: [&str; 40] = ["abricot", "balcon", "caillou", "dentelle", "écorce", "falaise", "gravier", "hameau", "ivoire", "jonquille", "képi", "lanterne", "marmite", "nuage", "orage", "papier", "quille", "ruisseau", "sardine", "tonneau", "usine", "velours", "wagon", "xylophone", "yaourt", "zinc", "argile", "brume", "cerise", "domino", "encre", "fougère", "galet", "herbier", "index", "jardin", "lavande", "moulin", "noisette", "olive"];

fn password() -> String {
    format!("{}{}{}{}", capital(pick(&WORDS)), pick(&["-", "_", "!", "."]), pick(&WORDS), 10 + roll(9_989))
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

fn plain(text: &str) -> String {
    text.to_lowercase().chars().map(|letter| match letter { 'é' | 'è' | 'ê' => 'e', 'à' => 'a', 'ï' => 'i', other => other }).collect()
}

fn person() -> (String, String) {
    let (first, last) = (pick(&FIRST), pick(&LAST));
    // example.com belongs to nobody, and 06 39 98 is kept for fiction.
    (format!("{first} {last}"), format!("{}.{}{}@example.com", plain(first), plain(last), roll(90)))
}

fn date() -> String {
    format!("{:02}/{:02}/{}", 1 + roll(28), 1 + roll(12), 2023 + roll(4))
}

fn accounts(rows: usize) -> Vec<Vec<String>> {
    let mut table = vec![["Service", "Identifiant", "Mot de passe", "Question secrète", "Modifié le"].map(String::from).to_vec()];
    table.extend((0..rows).map(|_| vec![pick(&SERVICES).into(), person().1, password(), format!("Animal : {}", pick(&WORDS)), date()]));
    table
}

fn transfers(rows: usize) -> Vec<Vec<String>> {
    let mut table = vec![["Date", "Bénéficiaire", "Compte", "Montant", "Référence"].map(String::from).to_vec()];
    // ZZ is not a country: these account numbers cannot exist.
    table.extend((0..rows).map(|_| vec![date(), person().0, format!("ZZ{:02} {:04} {:04} {:04}", roll(100), roll(10_000), roll(10_000), roll(10_000)), format!("{},{:02}", 20 + roll(2_400), roll(100)), format!("REF{:06}", roll(1_000_000))]));
    table
}

fn letter(lines: usize) -> Vec<String> {
    let (name, mail) = person();
    let mut text = vec![format!("Dossier de {name}"), format!("Contact : {mail}, 06 39 98 {:02} {:02}", roll(100), roll(100)), format!("Mis à jour le {}", date()), String::new()];
    text.extend((0..lines).map(|_| match roll(4) {
        0 => format!("{} : code d'accès {}", pick(&SERVICES), password()),
        1 => format!("Rendez-vous avec {} le {}", person().0, date()),
        2 => format!("Contrat numéro {:08}, {}", roll(100_000_000), pick(&SERVICES).to_lowercase()),
        _ => format!("Ne pas oublier : {}, {} et {}", pick(&WORDS), pick(&WORDS), pick(&WORDS)),
    }));
    text
}

// ---------------------------------------------------------------- formats

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &byte| (0..8).fold(crc ^ byte as u32, |crc, _| if crc & 1 != 0 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 }))
}

fn zip(files: &[(&str, String)]) -> Vec<u8> {
    let (mut out, mut index) = (vec![], vec![]);
    for (name, text) in files {
        let mut head = vec![];
        for value in [20u16, 0x0800, 0, 0, 0x5A21] { head.extend(value.to_le_bytes()); }
        for value in [crc32(text.as_bytes()), text.len() as u32, text.len() as u32] { head.extend(value.to_le_bytes()); }
        for value in [name.len() as u16, 0] { head.extend(value.to_le_bytes()); }
        let offset = out.len() as u32;
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(text.as_bytes());
        index.extend(b"PK\x01\x02\x14\x00");
        index.extend(&head);
        index.extend([0; 10]);
        index.extend(offset.to_le_bytes());
        index.extend(name.as_bytes());
    }
    let (start, count) = (out.len() as u32, files.len() as u16);
    out.extend(&index);
    out.extend(b"PK\x05\x06\0\0\0\0");
    for value in [count, count] { out.extend(value.to_le_bytes()); }
    for value in [index.len() as u32, start] { out.extend(value.to_le_bytes()); }
    out.extend([0, 0]);
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn office(main: &str, kind: &str, body: String, more: Vec<(&'static str, String)>, extra: &str) -> Vec<u8> {
    let mut files = vec![
        ("[Content_Types].xml", format!("{XML}<Types xmlns=\"{PACKAGE}/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/{main}\" ContentType=\"application/vnd.openxmlformats-officedocument.{kind}.main+xml\"/>{extra}</Types>")),
        ("_rels/.rels", format!("{XML}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{OFFICE}/officeDocument\" Target=\"{main}\"/></Relationships>")),
        (main, body),
    ];
    files.extend(more);
    zip(&files)
}

fn xlsx(table: &[Vec<String>]) -> Vec<u8> {
    const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let rows: String = table.iter().enumerate().map(|(row, cells)| {
        let cells: String = cells.iter().enumerate().map(|(column, text)| format!("<c r=\"{}{}\" t=\"inlineStr\"><is><t>{}</t></is></c>", (b'A' + column as u8) as char, row + 1, escape(text))).collect();
        format!("<row r=\"{}\">{cells}</row>", row + 1)
    }).collect();
    office("xl/workbook.xml", "spreadsheetml.sheet", format!("{XML}<workbook xmlns=\"{SHEET}\" xmlns:r=\"{OFFICE}\"><sheets><sheet name=\"Feuil1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"), vec![
        ("xl/_rels/workbook.xml.rels", format!("{XML}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{OFFICE}/worksheet\" Target=\"worksheets/sheet1.xml\"/></Relationships>")),
        ("xl/worksheets/sheet1.xml", format!("{XML}<worksheet xmlns=\"{SHEET}\"><cols><col min=\"1\" max=\"5\" width=\"26\" customWidth=\"1\"/></cols><sheetData>{rows}</sheetData></worksheet>")),
    ], "<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>")
}

fn docx(lines: &[String]) -> Vec<u8> {
    let body: String = lines.iter().map(|line| format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", escape(line))).collect();
    office("word/document.xml", "wordprocessingml.document", format!("{XML}<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}</w:body></w:document>"), vec![], "")
}

fn pdf(lines: &[String]) -> Vec<u8> {
    // The French letters we use have the same number in Unicode and in this font encoding.
    let latin = |text: &str| -> Vec<u8> { text.chars().flat_map(|letter| match letter { '(' | ')' | '\\' => vec![b'\\', letter as u8], letter if (letter as u32) < 256 => vec![letter as u32 as u8], _ => vec![b'\''] }).collect() };
    let pages: Vec<&[String]> = lines.chunks(44).collect();
    let kids: String = (0..pages.len()).map(|page| format!("{} 0 R ", 4 + page * 2)).collect();
    let mut objects = vec![b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(), format!("<< /Type /Pages /Kids [ {kids}] /Count {} >>", pages.len()).into_bytes(), b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec()];
    for (page, lines) in pages.iter().enumerate() {
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>", 5 + page * 2).into_bytes());
        let mut text = b"BT /F1 11 Tf 56 780 Td 16 TL\n".to_vec();
        for line in *lines {
            text.push(b'(');
            text.extend(latin(line));
            text.extend(b") Tj T*\n");
        }
        text.extend(b"ET");
        objects.push([format!("<< /Length {} >>\nstream\n", text.len()).into_bytes(), text, b"\nendstream".to_vec()].concat());
    }
    let (mut out, mut offsets) = (b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec(), vec![]);
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", index + 1).bytes());
        out.extend(object);
        out.extend(b"\nendobj\n");
    }
    let start = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets { out.extend(format!("{offset:010} 00000 n \n").bytes()); }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n", objects.len() + 1).bytes());
    out
}

fn content(extension: &str) -> Vec<u8> {
    match extension {
        "xlsx" if roll(2) == 0 => xlsx(&accounts(60 + roll(160))),
        "xlsx" => xlsx(&transfers(80 + roll(220))),
        "docx" => docx(&letter(80 + roll(160))),
        "pdf" => pdf(&letter(90 + roll(200))),
        "csv" => accounts(80 + roll(200)).iter().map(|row| row.join(";") + "\r\n").collect::<String>().into_bytes(),
        _ => letter(60 + roll(200)).join("\r\n").into_bytes(),
    }
}

// ---------------------------------------------------------------- decoys

#[derive(Clone, Debug)]
pub struct Decoy {
    pub id: String,
    pub path: PathBuf,
    pub hidden: bool,
    pub sha256: String,
    pub born: i64,
}

impl Decoy {
    pub fn name(&self) -> String {
        self.path.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }
    pub fn folder(&self) -> String {
        self.path.parent().unwrap_or(&self.path).to_string_lossy().into_owned()
    }
    pub fn extension(&self) -> String {
        self.path.extension().unwrap_or_default().to_string_lossy().to_lowercase()
    }
}

/// A name for each place in the folder. A ransomware usually works in alphabetical order: the first
/// decoy is there to be met before anything real, the last one catches those that start at the end.
fn name(place: usize) -> String {
    let year = 2023 + roll(4);
    match place % 3 {
        0 => format!("{} - {}", pick(&["00", "01", "0001", "000"]), pick(&["Codes d'accès.xlsx", "Mots de passe.xlsx", "Comptes et codes.csv", "Identifiants.docx", "Accès banque.xlsx", "Papiers importants.pdf"])),
        1 => match roll(6) {
            0 => format!("Impôts {year} brouillon.pdf"),
            1 => format!("Mots de passe {year}.xlsx"),
            2 => format!("Contrat de travail {year}.docx"),
            3 => format!("Relevés {year}.csv"),
            4 => format!("Fiches de paie {year}.pdf"),
            _ => format!("Liste des comptes {year}.xlsx"),
        },
        _ => {
            let (name, extension) = pick(&["Virements réguliers.xlsx", "Wallet phrase de secours.txt", "WiFi et codes maison.txt", "Zone privée.docx", "Visa et passeport.pdf"]).split_once('.').expect("every name has an extension");
            format!("{name}{}.{extension}", pick(&["", " (1)", " (2)", " copie", " ancien"]))
        }
    }
}

/// Writes the document, makes it look old, and hides it if asked. Never replaces an existing file.
fn write(path: &Path, hidden: bool) -> io::Result<String> {
    let data = content(&path.extension().unwrap_or_default().to_string_lossy());
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    io::Write::write_all(&mut file, &data)?;
    drop(file);
    let written = win::now() - DAY * (3 + roll(400) as i64) - roll(DAY as usize) as i64;
    win::set_age(path, written - DAY * roll(200) as i64, written)?;
    win::set_hidden(path, hidden)?;
    Ok(win::sha256(&data))
}

pub fn plant(folder: &Path, count: usize, hidden: bool) -> io::Result<Vec<Decoy>> {
    if !folder.is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "ce dossier n'existe pas"));
    }
    let mut planted = vec![];
    for place in 0..count {
        // Another file may already have this name: choose again instead of touching it.
        for attempt in 0.. {
            let path = folder.join(name(place));
            match write(&path, hidden) {
                Ok(sha256) => {
                    planted.push(Decoy { id: win::random::<6>().iter().map(|byte| format!("{byte:02x}")).collect(), path, hidden, sha256, born: win::now() });
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && attempt < 30 => {}
                Err(error) => {
                    for decoy in &planted { let _ = remove(&decoy.path); }
                    return Err(error);
                }
            }
        }
    }
    Ok(planted)
}

/// Makes a new decoy where one was damaged. If something else took its name meanwhile, that file is
/// not ours: the new decoy gets another name.
pub fn rebuild(decoy: &Decoy) -> io::Result<Decoy> {
    match write(&decoy.path, decoy.hidden) {
        Ok(sha256) => Ok(Decoy { sha256, ..decoy.clone() }),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(Decoy { id: decoy.id.clone(), ..plant(decoy.path.parent().unwrap_or(&decoy.path), 1, decoy.hidden)?.remove(0) }),
        Err(error) => Err(error),
    }
}

pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// From 0, always the same byte, to 8, pure noise. Encrypted data is always close to 8.
fn entropy(data: &[u8]) -> f64 {
    let mut counts = [0usize; 256];
    for &byte in data { counts[byte as usize] += 1; }
    counts.iter().filter(|&&count| count > 0).map(|&count| { let part = count as f64 / data.len() as f64; -part * part.log2() }).sum()
}

/// The entropy of the noisiest part. Some ransomwares only spoil a piece of each file to go faster:
/// the average would hide it.
pub fn noise(data: &[u8]) -> f64 {
    data.chunks(2_048).map(entropy).fold(0.0, f64::max)
}

/// Can this still be the document its name announces? Our decoys are never compressed, so a noisy
/// part is always the work of somebody else.
pub fn readable(extension: &str, data: &[u8]) -> bool {
    let start = match extension {
        "xlsx" | "docx" => data.starts_with(b"PK\x03\x04"),
        "pdf" => data.starts_with(b"%PDF-"),
        _ => std::str::from_utf8(data).is_ok(),
    };
    start && noise(data) < 7.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoys_look_like_what_they_claim_to_be() {
        for extension in ["xlsx", "docx", "pdf", "csv", "txt"] {
            for _ in 0..20 {
                let data = content(extension);
                assert!(data.len() > 2_000, "{extension} is too small");
                assert!(readable(extension, &data), "{extension}");
                assert!(noise(&data) < 6.2, "{extension} {}", noise(&data));
            }
        }
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn noise_is_not_a_document() {
        assert!(noise(&win::random::<8192>()) > 7.8);
        for extension in ["xlsx", "docx", "pdf", "csv", "txt"] {
            assert!(!readable(extension, &win::random::<8192>()));
            // Only a part in the middle is spoiled.
            let mut data = content(extension);
            let middle = data.len() / 2;
            data.splice(middle..middle, win::random::<4096>());
            assert!(!readable(extension, &data), "{extension}");
        }
    }

    #[test]
    fn planting_never_replaces_a_file() {
        let folder = std::env::temp_dir().join(format!("judasfile-{:x}", u64::from_le_bytes(win::random())));
        fs::create_dir(&folder).unwrap();
        for _ in 0..8 { plant(&folder, 3, false).unwrap(); }
        let first = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path()).min().unwrap();
        let before = fs::read(&first).unwrap();
        assert!(write(&first, false).is_err());
        assert_eq!(fs::read(&first).unwrap(), before);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 24);
        fs::remove_dir_all(&folder).unwrap();
    }
}
