//! Runtime message translations (English default + German).

use std::cell::Cell;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    De,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::De];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code.trim())
    }

    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Lang::En => &[],
            Lang::De => DE,
        }
    }

    pub fn decimal(self) -> char {
        match self {
            Lang::En => '.',
            Lang::De => ',',
        }
    }
}

thread_local! {
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

pub fn set(lang: Lang) {
    CURRENT.with(|c| c.set(lang));
}

pub fn current() -> Lang {
    CURRENT.with(Cell::get)
}

pub fn from_stored(stored: Option<&str>) -> Lang {
    stored
        .map(|s| s.trim().trim_matches('"'))
        .and_then(Lang::from_code)
        .unwrap_or(Lang::En)
}

fn lookup(lang: Lang, en: &str) -> Option<&'static str> {
    lang.table().iter().find(|(k, _)| *k == en).map(|(_, v)| *v)
}

pub fn t(en: &str) -> String {
    lookup(current(), en).map_or_else(|| en.to_string(), str::to_string)
}

pub fn tf(en: &str, args: &[&dyn Display]) -> String {
    let mut out = t(en);
    for (i, a) in args.iter().enumerate() {
        out = out.replace(&format!("{{{i}}}"), &a.to_string());
    }
    out
}

pub fn decimal(n: f64, places: usize) -> String {
    let text = format!("{n:.places$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    };
    text.replace('.', &current().decimal().to_string())
}

const DE: &[(&str, &str)] = &[
    ("must be a number", "muss eine Zahl sein"),
    (
        "must be between {0} and {1}",
        "muss zwischen {0} und {1} liegen",
    ),
    ("must be text", "muss Text sein"),
    ("must be an object", "muss ein Objekt sein"),
    ("must be true or false", "muss wahr oder falsch sein"),
    ("must be a whole number", "muss eine ganze Zahl sein"),
    ("pick faces only", "nur Flächen wählen"),
    ("pick flat faces only", "nur ebene Flächen wählen"),
    (
        "pick at least one point on a face",
        "mindestens einen Punkt auf einer Fläche wählen",
    ),
    (
        "the selection has no valid body",
        "die Auswahl hat keinen gültigen Körper",
    ),
    (
        "the selection has no valid face",
        "die Auswahl hat keine gültige Fläche",
    ),
    (
        "the selection has no valid point",
        "die Auswahl hat keinen gültigen Punkt",
    ),
    ("unknown entry `{0}`", "unbekannter Eintrag `{0}`"),
    ("must be `en` or `de`", "muss `en` oder `de` sein"),
    (
        "Saved default clearance: {0} mm",
        "Gespeichertes Standardspiel: {0} mm",
    ),
    ("Saved default: {0} mm", "Gespeicherter Standard: {0} mm"),
    (
        "From FDM Toolkit's tolerance test: enter half of its saved clearance, which is the difference in diameter.",
        "Aus dem Toleranztest des FDM Toolkit: die Hälfte des dort gespeicherten Spiels eintragen, denn das ist der Unterschied im Durchmesser.",
    ),
    ("unknown preset `{0}`", "unbekannte Vorgabe `{0}`"),
    (
        "must be `open` or `embedded`",
        "muss `open` oder `embedded` sein",
    ),
    (
        "a custom magnet needs a thickness above 0",
        "ein eigener Magnet braucht eine Dicke über 0",
    ),
    (
        "a custom rectangular magnet needs a width above 0",
        "ein eigener Rechteckmagnet braucht eine Breite über 0",
    ),
    (
        "a custom rectangular magnet needs a length above 0",
        "ein eigener Rechteckmagnet braucht eine Länge über 0",
    ),
    (
        "a custom round magnet needs a diameter above 0",
        "ein eigener Rundmagnet braucht einen Durchmesser über 0",
    ),
    (
        "a custom size needs a head diameter above 0",
        "eine eigene Größe braucht einen Kopfdurchmesser über 0",
    ),
    (
        "a custom size needs a shank diameter above 0",
        "eine eigene Größe braucht einen Schaftdurchmesser über 0",
    ),
    (
        "a custom size needs a head height above 0",
        "eine eigene Größe braucht eine Kopfhöhe über 0",
    ),
    (
        "must be wider than the shank diameter",
        "muss breiter als der Schaftdurchmesser sein",
    ),
    (
        "at most 64 keyholes at once",
        "höchstens 64 Schlüssellöcher auf einmal",
    ),
    (
        "must be `raised` or `recessed`",
        "muss `raised` oder `recessed` sein",
    ),
    (
        "a custom size needs a tie width above 0",
        "eine eigene Größe braucht eine Binderbreite über 0",
    ),
    (
        "a custom size needs a tie height above 0",
        "eine eigene Größe braucht eine Binderhöhe über 0",
    ),
    (
        "at most 64 anchors at once",
        "höchstens 64 Anker auf einmal",
    ),
    (
        "at most 64 holes in a grid",
        "höchstens 64 Bohrungen im Raster",
    ),
    (
        "must be `insert-boss`, `heat-set-hole` or `clearance-hole`",
        "muss `insert-boss`, `heat-set-hole` oder `clearance-hole` sein",
    ),
    (
        "must be smaller than boss height",
        "muss kleiner als die Domhöhe sein",
    ),
    ("must be `socket` or `pin`", "muss `socket` oder `pin` sein"),
    (
        "too narrow for the requested clearance",
        "zu schmal für das gewählte Spiel",
    ),
    (
        "too shallow for the requested clearance",
        "zu flach für das gewählte Spiel",
    ),
    (
        "at most 64 dovetails at once",
        "höchstens 64 Schwalbenschwänze auf einmal",
    ),
    (
        "a custom D-shaft needs a diameter above 0",
        "eine eigene D-Welle braucht einen Durchmesser über 0",
    ),
    (
        "a custom D-shaft needs a flat height above 0",
        "eine eigene D-Welle braucht eine Abflachungshöhe über 0",
    ),
    (
        "must be between half and full shaft diameter",
        "muss zwischen halbem und vollem Wellendurchmesser liegen",
    ),
    (
        "a custom bearing needs an outer diameter above 0",
        "ein eigenes Lager braucht einen Außendurchmesser über 0",
    ),
    (
        "a custom bearing needs an inner diameter above 0",
        "ein eigenes Lager braucht einen Innendurchmesser über 0",
    ),
    (
        "must be at least 1 mm smaller than outer diameter",
        "muss mindestens 1 mm kleiner als der Außendurchmesser sein",
    ),
    (
        "a custom bearing needs a width above 0",
        "ein eigenes Lager braucht eine Breite über 0",
    ),
    (
        "at most 64 seats at once",
        "höchstens 64 Lagersitze auf einmal",
    ),
    (
        "a custom round cutout needs a diameter above 0",
        "ein eigener runder Ausschnitt braucht einen Durchmesser über 0",
    ),
    (
        "a custom rectangular cutout needs a width above 0",
        "ein eigener rechteckiger Ausschnitt braucht eine Breite über 0",
    ),
    (
        "a custom rectangular cutout needs a height above 0",
        "ein eigener rechteckiger Ausschnitt braucht eine Höhe über 0",
    ),
    (
        "at most 64 cutouts at once",
        "höchstens 64 Ausschnitte auf einmal",
    ),
    (
        "at most 64 slots at once",
        "höchstens 64 Langlöcher auf einmal",
    ),
    (
        "a custom slot needs a width above 0",
        "ein eigenes Langloch braucht eine Breite über 0",
    ),
    ("unknown screw size", "unbekannte Schraubengröße"),
    (
        "must be less than total depth minus 0.5 mm",
        "muss kleiner sein als die Gesamttiefe minus 0,5 mm",
    ),
    (
        "Slotted hole {0} × {1} mm ({2}×).",
        "Langloch {0} × {1} mm ({2}×).",
    ),
    (
        "at most 64 PCB clips at once",
        "höchstens 64 Platinen-Clips auf einmal",
    ),
    (
        "PCB snap clip for {0} mm board ({1}×).",
        "Platinen-Schnappclip für {0}-mm-Platine ({1}×).",
    ),
    // Panel cut-out: part names, sizes and the dialog hint.
    ("KCD1 rocker switch", "KCD1-Wippschalter"),
    ("IEC C14 power inlet", "IEC-C14-Kaltgerätebuchse"),
    ("USB-C port", "USB-C-Buchse"),
    ("USB-A port", "USB-A-Buchse"),
    ("Micro-USB port", "Micro-USB-Buchse"),
    ("HDMI port", "HDMI-Buchse"),
    ("RJ45 Ethernet jack", "RJ45-Netzwerkbuchse"),
    ("Keystone jack", "Keystone-Modul"),
    ("XT60 connector", "XT60-Steckverbinder"),
    ("XT30 connector", "XT30-Steckverbinder"),
    ("DC barrel jack 5.5 × 2.1", "DC-Hohlbuchse 5,5 × 2,1"),
    ("6 mm toggle switch", "6-mm-Kippschalter"),
    ("4 mm banana jack", "4-mm-Bananenbuchse"),
    ("PG7 cable gland", "PG7-Kabelverschraubung"),
    ("PG9 cable gland", "PG9-Kabelverschraubung"),
    (
        "M12 panel part or gland",
        "M12-Einbauteil oder -Verschraubung",
    ),
    ("GX16 aviation connector", "GX16-Rundsteckverbinder"),
    ("0.96\" OLED window", "0,96\"-OLED-Fenster"),
    ("16×2 LCD window", "16×2-LCD-Fenster"),
    (
        "D-sub DE-9, mounted from behind",
        "D-Sub DE-9, Einbau von hinten",
    ),
    (
        "D-sub DA-15, mounted from behind",
        "D-Sub DA-15, Einbau von hinten",
    ),
    (
        "D-sub DB-25, mounted from behind",
        "D-Sub DB-25, Einbau von hinten",
    ),
    (
        "XLR panel connector, D-series housing",
        "XLR-Einbaubuchse im D-Gehäuse",
    ),
    (
        "3.5 mm panel jack (M6 thread)",
        "3,5-mm-Klinkenbuchse (M6-Gewinde)",
    ),
    (
        "6.35 mm panel jack (3/8\" thread)",
        "6,35-mm-Klinkenbuchse (3/8\"-Gewinde)",
    ),
    ("BNC bulkhead connector", "BNC-Einbaubuchse"),
    ("SMA bulkhead connector", "SMA-Einbaubuchse"),
    ("3 mm LED clip holder", "3-mm-LED-Halter (Clip)"),
    ("5 mm LED clip holder", "5-mm-LED-Halter (Clip)"),
    ("12 mm push button", "12-mm-Taster"),
    (
        "Potentiometer with M7 bushing",
        "Potentiometer mit M7-Gewindebuchse",
    ),
    (
        "Potentiometer with 3/8\" bushing",
        "Potentiometer mit 3/8\"-Gewindebuchse",
    ),
    ("Custom rectangle", "Eigenes Rechteck"),
    ("Custom circle", "Eigener Kreis"),
    (
        "D-shape {0} × {1} mm, sides at {2}°",
        "D-Form {0} × {1} mm, Seiten unter {2}°",
    ),
    (
        "Ø {0} mm with a flat {1} mm from the far side",
        "Ø {0} mm mit Abflachung {1} mm von der Gegenseite",
    ),
    (
        "{0}: enter width and height.",
        "{0}: Breite und Höhe eintragen.",
    ),
    ("{0}: enter the diameter.", "{0}: Durchmesser eintragen."),
    (
        "; {0} × Ø {1} mm extra holes as an option",
        "; {0} × Ø {1} mm Zusatzbohrungen als Option",
    ),
    (", before fit clearance.", ", vor dem Passungsspiel."),
    ("Cut-outs for {0}: {1}.", "Ausschnitte für {0}: {1}."),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_german_and_decimals() {
        set(Lang::De);
        assert_eq!(decimal(0.25, 3), "0,25");
        assert_eq!(t("unknown preset `{0}`"), "unbekannte Vorgabe `{0}`");
        assert_eq!(from_stored(Some("\"de\"")), Lang::De);
        set(Lang::En);
        assert_eq!(decimal(0.25, 3), "0.25");
    }
}
