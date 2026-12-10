use std::path::PathBuf;

use wor_core::Tool;
use wor_plugin::ToolRegistry;
use wor_plugin::tools::{AstroTool, CalcTool, FactsTool, NotesTool};

fn temp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn registry_calls_tools_and_reports_missing() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(CalcTool));
    assert_eq!(registry.call("calc", "1/3 + 1/6").unwrap(), "1/2");
    assert!(registry.call("nope", "").is_err());
    assert!(registry.names().contains(&"calc"));
}

#[test]
fn astro_tool_answers_sun_and_animal() {
    let tool = AstroTool;
    assert!(tool.call("sun 3 21").unwrap().contains("ราศีเมษ"));
    assert!(tool.call("animal 2024").unwrap().contains("มังกร"));
    assert!(tool.call("sun 13 1").is_err());
    let bazi = tool.call("bazi 2024-06-15 12:00 7").unwrap();
    assert!(bazi.contains("甲辰"), "{bazi}");
    let chart = tool.call("chart 2024-06-15 12:00 7 13.75 100.5").unwrap();
    assert!(chart.contains("Western natal chart"));
    assert!(chart.contains("Vedic chart"));
}

#[test]
fn facts_tool_reads_and_reverses() {
    let path = temp("tool-facts.tsv");
    std::fs::write(&path, "เชียงใหม่\tregion\tเหนือ\nญี่ปุ่น\tcapital\tโตเกียว\n").unwrap();
    let tool = FactsTool::load(&path).unwrap();
    assert_eq!(tool.call("lookup region เชียงใหม่").unwrap(), "เหนือ");
    assert_eq!(tool.call("lookup capital โตเกียว rev").unwrap(), "ญี่ปุ่น");
    assert!(tool.call("lookup region ไม่มี").is_err());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn notes_tool_is_per_user_and_persistent() {
    let path = temp("tool-notes.jsonl");
    let _ = std::fs::remove_file(&path);
    let tool = NotesTool::new(path.clone(), "wor".into());
    tool.call("remember drink กาแฟดำ").unwrap();
    assert_eq!(tool.call("recall drink").unwrap(), "กาแฟดำ");
    assert!(tool.call("recall missing").is_err());
    tool.call("forget drink").unwrap();
    assert!(tool.call("recall drink").is_err());
    let _ = std::fs::remove_file(&path);
}
