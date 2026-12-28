//! Build-time schema for the editable game catalog. The UI uses display order,
//! not the physical order of the CSV columns.
use std::collections::HashSet;

pub const APIS: [(&str, &str); 9] = [
    ("Chroma", "Razer Chroma"),
    ("LightFX", "Alienware LightFX"),
    ("LIGHTSYNC", "Logitech LIGHTSYNC"),
    ("iCUE", "Corsair iCUE"),
    ("GameSense", "SteelSeries GameSense"),
    ("Aura", "ASUS Aura"),
    ("MSI", "MSI Mystic Light"),
    ("TalkFX", "ROCCAT Talk FX"),
    ("LampArray", "LampArray"),
];

type Row = (String, [String; APIS.len()]);

pub fn read(input: impl std::io::Read) -> Result<Vec<Row>, Box<dyn std::error::Error>> {
    let mut csv = csv::Reader::from_reader(input);
    let headers = csv.headers()?;
    if headers.len() != APIS.len() + 1 {
        return Err(format!("expected Game and {} API columns", APIS.len()).into());
    }
    let column = |name: &str| {
        headers
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("missing column {name}"))
    };
    let title = column("Game")?;
    let columns = APIS
        .iter()
        .map(|(name, _)| column(name))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for record in csv.records() {
        let record = record?;
        let name = record[title].trim();
        if name.is_empty() || !seen.insert(name.to_lowercase()) {
            return Err(format!(
                "record {}: empty or duplicate title {name:?}",
                rows.len() + 2
            )
            .into());
        }
        let marks = std::array::from_fn(|i| record[columns[i]].to_owned());
        for ((api, _), mark) in APIS.iter().zip(&marks) {
            if !matches!(
                mark.as_str(),
                "YES" | "HIST" | "MOD" | "PLAN" | "LISTED" | "?"
            ) {
                return Err(format!("{name}: invalid {api} status {mark:?}").into());
            }
        }
        rows.push((name.to_owned(), marks));
    }
    if rows.is_empty() {
        return Err("catalog contains no games".into());
    }
    Ok(rows)
}
