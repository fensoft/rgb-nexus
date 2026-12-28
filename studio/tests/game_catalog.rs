#[path = "../game_catalog.rs"]
mod game_catalog;

const HEADER: &str = "Game,Chroma,LightFX,LIGHTSYNC,iCUE,GameSense,Aura,MSI,TalkFX,LampArray";

#[test]
fn quoted_titles_and_named_columns_survive_excel_export() {
    let columns = HEADER.replace("Chroma,LightFX", "LightFX,Chroma");
    let csv =
        format!("\u{feff}{columns}\r\n\"A, \"\"Game\"\"\",?,YES,HIST,MOD,PLAN,LISTED,?,?,?\r\n");
    let rows = game_catalog::read(csv.as_bytes()).unwrap();
    assert_eq!(rows[0].0, "A, \"Game\"");
    assert_eq!(
        rows[0].1,
        ["YES", "?", "HIST", "MOD", "PLAN", "LISTED", "?", "?", "?"]
    );
}

#[test]
fn reject_bad_headers_records_and_statuses() {
    let valid = "Test,YES,?,?,?,?,?,?,?,?";
    for data in [
        HEADER.to_string(),
        format!("{}\n{valid}", HEADER.replace("Chroma", "Aura")),
        format!("{HEADER},Other\n{valid},?"),
        format!("{HEADER}\n{valid}\n{valid}"),
        format!("{HEADER}\n{}", valid.replace("Test", " ")),
        format!("{HEADER}\n{}", valid.replace("YES", "MAYBE")),
        format!("{HEADER}\nTest,YES,?"),
    ] {
        assert!(game_catalog::read(data.as_bytes()).is_err(), "{data}");
    }
}
