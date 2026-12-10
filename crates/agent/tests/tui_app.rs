use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use wor_agent::tui::{App, draw};

fn render(app: &mut App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let width = buffer.area.width as usize;
    buffer
        .content()
        .chunks(width)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn tui_renders_chat_tool_stream_diff_and_approval() {
    let mut app = App::new(
        "lfm3:1.7b".into(),
        "ask".into(),
        PathBuf::from("runs/session.jsonl"),
        PathBuf::from("live-demo"),
    );
    app.push("you", "fix calcmod.py");
    app.on_tool_call("apply_patch", "calcmod.py\nreturn a - b\n---\nreturn a + b");
    app.on_tool_result("patched calcmod.py");
    app.on_delta("working");
    app.on_approval("run_command", "python test_calc.py");

    let screen = render(&mut app, 110, 34);
    assert!(screen.contains("wor-harness"), "{screen}");
    assert!(screen.contains("fix calcmod.py"), "{screen}");
    assert!(screen.contains("apply_patch"), "{screen}");
    assert!(screen.contains("return a + b"), "{screen}");
    assert!(app.diff.contains("- return a - b"), "{:?}", app.diff);
    assert!(app.diff.contains("+ return a + b"), "{:?}", app.diff);
    assert!(screen.contains("working"), "{screen}");
    assert!(screen.contains("permission required"), "{screen}");
    assert!(screen.contains("run_command"), "{screen}");
}

#[test]
fn answer_clears_the_streaming_bubble() {
    let mut app = App::new(
        "m".into(),
        "ask".into(),
        PathBuf::from("s"),
        PathBuf::from("r"),
    );
    app.on_delta("partial");
    assert_eq!(app.streaming, "partial");
    app.on_answer("final answer");
    assert!(app.streaming.is_empty());
    assert!(app.messages.iter().any(|(role, text)| role == "agent" && text == "final answer"));
}
