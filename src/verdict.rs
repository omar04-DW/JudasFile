//! Turns what happened into a score that explains itself. Nothing here is hidden in a formula:
//! every point comes with the sentence shown to the person.

use crate::{culprit::{Kind, Program}, json::Json, map};

/// What one program did to the decoys, all folders together.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Deeds {
    pub touched: usize,
    pub changed: usize,
    pub scrambled: usize,
    pub renamed: usize,
    pub deleted: usize,
    /// Two decoys or more in less than two seconds.
    pub fast: bool,
}

pub struct Evidence {
    pub points: u32,
    pub title: String,
    pub detail: &'static str,
}

fn count(number: usize, one: &str, many: &str) -> String {
    if number == 1 { one.into() } else { many.replace('#', &number.to_string()) }
}

pub fn evidence(program: &Program, deeds: &Deeds) -> Vec<Evidence> {
    let mut found = vec![];
    let mut add = |points: u32, title: String, detail: &'static str| found.push(Evidence { points, title, detail });
    if deeds.touched > 0 && program.kind != Kind::Household {
        add(30, "A voulu ouvrir un faux fichier".into(), "Personne n’a de raison d’ouvrir ce fichier : il ne sert à rien et toi seul sais qu’il est là.");
        if deeds.touched > 1 {
            add(if deeds.touched > 2 { 25 } else { 15 }, format!("A essayé {} faux fichiers", deeds.touched), "Un hasard peut arriver une fois. Plusieurs fois, c’est une fouille.");
        }
        if deeds.fast {
            add(10, "Va trop vite pour un humain".into(), "Deux faux fichiers ouverts en moins de deux secondes : c’est un programme qui parcourt le dossier.");
        }
    }
    if deeds.scrambled > 0 {
        add(45, count(deeds.scrambled, "A rendu un faux fichier illisible", "A rendu # faux fichiers illisibles"), "Le contenu ressemble maintenant à du bruit pur. C’est ce que laisse un chiffrement, donc un ransomware.");
    } else if deeds.changed > 0 {
        add(25, count(deeds.changed, "A modifié un faux fichier", "A modifié # faux fichiers"), "Le document s’ouvre encore, mais son contenu n’est plus celui que nous avions écrit.");
    }
    if deeds.renamed > 0 {
        add(15, count(deeds.renamed, "A renommé un faux fichier", "A renommé # faux fichiers"), "Les ransomwares ajoutent souvent leur propre extension au nom des fichiers.");
    }
    if deeds.deleted > 0 {
        add(20, count(deeds.deleted, "A supprimé un faux fichier", "A supprimé # faux fichiers"), "Effacer l’original après en avoir fait une copie chiffrée est une méthode courante.");
    }
    match program.kind {
        Kind::Tampered => add(25, "Signature cassée".into(), "Ce programme a été modifié après avoir été signé par son auteur."),
        Kind::Unsigned => add(20, "Auteur inconnu".into(), "Aucune signature numérique : impossible de savoir qui a fait ce programme. C’est fréquent aussi pour de petits outils honnêtes."),
        Kind::Interpreter => add(15, "Exécute les ordres d’un autre".into(), "Ce programme est honnête, mais il lance n’importe quel script. Regarde la commande pour savoir lequel."),
        Kind::Unknown => add(10, "Refuse de dire qui il est".into(), "Windows ne nous laisse pas regarder ce programme de près."),
        Kind::Signed | Kind::Household => {}
    }
    if program.strange_place() {
        add(10, "Lancé depuis un drôle d’endroit".into(), "Il se trouve dans un dossier temporaire ou de téléchargement, là où arrivent les pièces jointes.");
    }
    found
}

pub fn score(evidence: &[Evidence]) -> u32 {
    evidence.iter().map(|item| item.points).sum::<u32>().min(100)
}

pub fn level(score: u32) -> &'static str {
    match score { 0..=39 => "curious", 40..=69 => "suspect", _ => "attack" }
}

/// Freeze now, or only watch? Freezing can always be undone, so doubt is enough.
pub fn must_freeze(program: &Program, deeds: &Deeds) -> bool {
    let harm = deeds.changed + deeds.scrambled + deeds.renamed + deeds.deleted > 0;
    match program.kind {
        Kind::Household => false,
        Kind::Signed => harm || deeds.touched > 2,
        Kind::Interpreter | Kind::Unsigned | Kind::Tampered | Kind::Unknown => true,
    }
}

/// The names used by security teams all over the world: https://attack.mitre.org
pub fn techniques(program: &Program, deeds: &Deeds) -> Vec<Json> {
    let mut found = vec![];
    let mut add = |id: &str, name: &str| found.push(map! { "id": id, "name": name });
    if program.kind == Kind::Interpreter { add("T1059", "Command and Scripting Interpreter"); }
    if deeds.touched > 1 { add("T1083", "File and Directory Discovery"); }
    if deeds.touched > 0 { add("T1005", "Data from Local System"); }
    if deeds.scrambled > 0 { add("T1486", "Data Encrypted for Impact"); }
    if deeds.changed > deeds.scrambled { add("T1565.001", "Stored Data Manipulation"); }
    if deeds.deleted > 0 { add("T1485", "Data Destruction"); }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win::Pid;

    fn judged(kind: Kind, deeds: &Deeds) -> (u32, bool) {
        let program = Program { pid: Pid { id: 1, born: 0 }, name: "x.exe".into(), path: r"C:\Program Files\x.exe".into(), command: String::new(), kind, signer: String::new(), elevated: false, parents: vec![], sha256: String::new() };
        (score(&evidence(&program, deeds)), must_freeze(&program, deeds))
    }

    #[test]
    fn windows_at_work_is_left_alone() {
        assert_eq!(judged(Kind::Household, &Deeds { touched: 9, fast: true, ..Deeds::default() }), (0, false));
    }

    #[test]
    fn a_known_program_gets_the_benefit_of_the_doubt() {
        assert_eq!(judged(Kind::Signed, &Deeds { touched: 1, ..Deeds::default() }), (30, false));
        assert!(judged(Kind::Signed, &Deeds { touched: 3, ..Deeds::default() }).1);
        assert!(judged(Kind::Signed, &Deeds { touched: 1, changed: 1, ..Deeds::default() }).1);
    }

    #[test]
    fn an_unknown_program_is_stopped_before_it_reads() {
        let (score, freeze) = judged(Kind::Unsigned, &Deeds { touched: 1, ..Deeds::default() });
        assert!(freeze && level(score) == "suspect");
    }

    #[test]
    fn a_ransomware_reaches_the_top_whoever_signed_it() {
        let deeds = Deeds { touched: 3, changed: 3, scrambled: 3, renamed: 3, deleted: 0, fast: true };
        for kind in [Kind::Signed, Kind::Interpreter, Kind::Unsigned, Kind::Tampered] { assert_eq!(judged(kind, &deeds).0, 100); }
    }

    #[test]
    fn harm_only_adds_points() {
        let mut deeds = Deeds { touched: 1, ..Deeds::default() };
        let mut last = judged(Kind::Signed, &deeds).0;
        for step in 0..4 {
            match step { 0 => deeds.changed = 1, 1 => deeds.scrambled = 1, 2 => deeds.renamed = 1, _ => deeds.deleted = 1 }
            let next = judged(Kind::Signed, &deeds).0;
            assert!(next >= last);
            last = next;
        }
    }
}
