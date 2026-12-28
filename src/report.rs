//! The incident report: one page that opens anywhere, prints well and can be sent to somebody.

use crate::{json::Json, win};

fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn day(ms: f64) -> String {
    const MONTHS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    let [year, month, day, ..] = win::local(ms as i64);
    format!("{day} {} {year}", MONTHS[(month as usize).clamp(1, 12) - 1])
}

fn hour(ms: f64) -> String {
    let [_, _, _, hour, minute, second, milli] = win::local(ms as i64);
    format!("{hour:02}:{minute:02}:{second:02},{milli:03}")
}

pub fn outcome(status: &str) -> &'static str {
    match status {
        "frozen" => "Figé, en attente de ta décision",
        "killed" => "Arrêté",
        "released" => "Relancé par toi",
        "trusted" => "Marqué comme programme de confiance",
        "refused" => "Toujours actif : Windows a refusé de le figer",
        "gone" => "Terminé de lui-même",
        _ => "Surveillé, toujours actif",
    }
}

pub fn page(incident: &Json) -> String {
    let program = incident.get("program");
    let text = |json: &Json, key: &str| safe(json.get(key).text());
    let level = match incident.get("level").text() { "attack" => "Attaque", "suspect" => "Suspect", _ => "Curieux" };
    let author = match program.get("kind").text() {
        "signed" | "household" => format!("Signé par {}", text(program, "signer")),
        "interpreter" => format!("Lance des scripts. {}", if program.get("signer").text().is_empty() { "Aucune signature".into() } else { format!("Signé par {}", text(program, "signer")) }),
        "tampered" => "Signature cassée".into(),
        "unsigned" => "Aucune signature".into(),
        _ => "Inconnu".into(),
    };
    let rows: String = [
        ("Programme", text(program, "name")), ("Emplacement", text(program, "path")), ("Commande", text(program, "command")), ("Auteur", author),
        ("Droits administrateur", if program.get("elevated").truth() { "Oui".into() } else { "Non".into() }),
        ("Lancé par", safe(&program.get("parents").list().iter().map(Json::text).collect::<Vec<_>>().join(", lui-même lancé par "))),
        ("Empreinte SHA-256", text(program, "sha256")), ("Numéro de processus", program.get("pid").to_string()), ("Issue", outcome(incident.get("status").text()).into()),
    ].into_iter().filter(|(_, value)| !value.is_empty()).map(|(name, value)| format!("<tr><th>{name}</th><td>{value}</td></tr>")).collect();
    let evidence: String = incident.get("evidence").list().iter().map(|item| format!("<li><b>{}</b><span>+{}</span><p>{}</p></li>", text(item, "title"), item.get("points"), text(item, "detail"))).collect();
    let steps: String = incident.get("steps").list().iter().map(|step| format!("<tr><th>{}</th><td>{}{}</td></tr>", hour(step.get("at").number()), text(step, "text"), if step.get("times").number() > 1.0 { format!(" ({} fois)", step.get("times")) } else { String::new() })).collect();
    let techniques: String = incident.get("techniques").list().iter().map(|item| format!("<tr><th>{}</th><td>{}</td></tr>", text(item, "id"), text(item, "name"))).collect();
    let advice = if incident.get("level").text() == "attack" {
        "<li>Coupe le Wi-Fi ou débranche le câble réseau.</li><li>Ne redémarre pas tout de suite : le programme pourrait se relancer.</li><li>Lance une analyse complète avec l’antivirus de Windows.</li><li>Change tes mots de passe depuis un autre appareil.</li><li>Garde ce rapport. En France, <b>17cyber.gouv.fr</b> aide gratuitement les victimes.</li>"
    } else {
        "<li>Demande-toi si tu connais ce programme, et si tu viens de le lancer.</li><li>Lance une analyse de ce fichier avec l’antivirus de Windows.</li><li>Dans le doute, arrête-le : tu pourras toujours le relancer plus tard.</li>"
    };
    let drill = if incident.get("drill").truth() { "<p class=\"drill\">Ceci est un exercice. L’attaque était fausse et n’a touché que des fichiers sans valeur.</p>" } else { "" };
    let found = incident.get("foundIn").number() / 1000.0;
    let speed = if found > 0.0 { format!("Coupable trouvé en {} ms, pendant que Windows le faisait patienter devant le faux fichier.", format!("{found:.1}").replace('.', ",")) } else { String::new() };
    format!(r#"<!DOCTYPE html>
<html lang="fr"><head><meta charset="utf-8"><title>Rapport JudasFile, {name}</title><meta name="viewport" content="width=device-width">
<style>
body{{max-width:760px;margin:48px auto;padding:0 24px;font:15px/1.6 "Segoe UI",system-ui,sans-serif;color:#16211f;background:#fff}}
h1{{font-size:30px;line-height:1.2;font-weight:600;margin:0 0 8px}}h2{{font-size:18px;font-weight:600;margin:40px 0 12px}}p{{margin:0 0 8px}}
.score{{display:flex;gap:16px;align-items:center;margin:24px 0;padding:20px 24px;border-radius:12px;background:#eef3f1}}.score b{{font-size:44px;line-height:1;font-weight:600;font-variant-numeric:tabular-nums}}
table{{width:100%;border-collapse:collapse}}th,td{{padding:8px 0;border-bottom:1px solid #dfe6e3;text-align:left;vertical-align:top;overflow-wrap:anywhere}}th{{width:190px;padding-right:16px;font-weight:400;color:#5b6a66;font-variant-numeric:tabular-nums}}
ol,ul{{padding-left:20px;margin:0}}.evidence{{list-style:none;padding:0}}.evidence li{{display:grid;grid-template-columns:1fr auto;padding:12px 0;border-bottom:1px solid #dfe6e3}}.evidence b{{font-weight:600}}.evidence span{{font-variant-numeric:tabular-nums}}.evidence p{{grid-column:1/-1;color:#5b6a66;margin:4px 0 0}}
.drill{{padding:12px 16px;border-radius:8px;background:#fdf3dc}}footer{{margin-top:48px;color:#5b6a66;font-size:13px}}@media print{{body{{margin:0 auto}}.score,.drill{{print-color-adjust:exact;-webkit-print-color-adjust:exact}}}}
</style></head><body>
<h1>{name} a touché un faux fichier</h1><p>Le {date} à {time}</p>{drill}
<div class="score"><b>{score}</b><div>{level}<br>sur 100. {speed}</div></div>
<h2>Le programme</h2><table>{rows}</table>
<h2>Pourquoi ce score</h2><ul class="evidence">{evidence}</ul>
<h2>Minute par minute</h2><table>{steps}</table>
<h2>Que faire maintenant</h2><ol>{advice}</ol>
<h2>Techniques reconnues (MITRE ATT&amp;CK)</h2><table>{techniques}</table>
<footer>Rapport créé par JudasFile {version} sur cet ordinateur. Rien n’a été envoyé sur internet.</footer>
</body></html>"#, name = text(program, "name"), date = day(incident.get("at").number()), time = hour(incident.get("at").number()), score = incident.get("score"), version = env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map;

    #[test]
    fn a_program_cannot_write_code_in_its_own_report() {
        let page = page(&map! { "id": "1", "at": 1.7e12, "level": "attack", "score": 90, "program": map! { "name": "<script>alert(1)</script>.exe", "command": "\"><img src=x onerror=alert(1)>" }, "steps": vec![map! { "at": 1.7e12, "text": "<b>x</b>", "times": 2 }] });
        assert!(!page.contains("<script") && !page.contains("<img") && !page.contains("<b>x</b>"));
        assert!(page.contains("&lt;script&gt;") && page.contains("(2 fois)"));
    }
}
