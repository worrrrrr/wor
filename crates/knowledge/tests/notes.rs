use std::path::PathBuf;

use wor_knowledge::notes::{NoteCommand, NoteStore, parse_command};

fn path(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn notes_persist_supersede_forget_and_isolate_users() {
    let p = path("notes-store.jsonl");
    let _ = std::fs::remove_file(&p);
    {
        let mut store = NoteStore::open(&p).unwrap();
        store
            .remember("wor", "drink.preference", "กาแฟดำ", "chat")
            .unwrap();
        store
            .remember("wor", "drink.preference", "ชาเขียว", "chat")
            .unwrap();
        store
            .remember("friend", "drink.preference", "นม", "chat")
            .unwrap();
        assert_eq!(
            store.recall("wor", "drink.preference").unwrap().value,
            "ชาเขียว"
        );
        assert_eq!(
            store.recall("friend", "drink.preference").unwrap().value,
            "นม"
        );
    }
    {
        let mut store = NoteStore::open(&p).unwrap();
        assert_eq!(
            store.recall("wor", "drink.preference").unwrap().value,
            "ชาเขียว"
        );
        assert!(store.forget("wor", "drink.preference"));
        assert!(store.recall("wor", "drink.preference").is_none());
        assert_eq!(
            store.recall("friend", "drink.preference").unwrap().value,
            "นม"
        );
    }
    let _ = std::fs::remove_file(&p);
}

#[test]
fn search_returns_latest_value_per_key() {
    let p = path("notes-search.jsonl");
    let _ = std::fs::remove_file(&p);
    let mut store = NoteStore::open(&p).unwrap();
    store.remember("wor", "drink", "กาแฟดำ", "chat").unwrap();
    store.remember("wor", "drink", "ชาเขียว", "chat").unwrap();
    store.remember("wor", "food", "ข้าวผัด", "chat").unwrap();
    let found = store.search("wor", "drink");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value, "ชาเขียว");
    let _ = std::fs::remove_file(&p);
}

#[test]
fn command_parser_handles_remember_forget_and_recall() {
    assert_eq!(
        parse_command("จำไว้ว่า drink = กาแฟดำ"),
        Some(NoteCommand::Remember {
            key: "drink".into(),
            value: "กาแฟดำ".into()
        })
    );
    assert_eq!(
        parse_command("ลืม drink"),
        Some(NoteCommand::Forget {
            key: "drink".into()
        })
    );
    assert_eq!(
        parse_command("จำอะไรเกี่ยวกับ drink"),
        Some(NoteCommand::Recall {
            query: "drink".into()
        })
    );
    assert_eq!(parse_command("ประเทศไทยมีกี่จังหวัด"), None);
}

#[test]
fn context_prefers_notes_matching_the_question() {
    let p = path("notes-context.jsonl");
    let _ = std::fs::remove_file(&p);
    let mut store = NoteStore::open(&p).unwrap();
    store.remember("wor", "drink", "กาแฟดำ", "chat").unwrap();
    store.remember("wor", "food", "ข้าวผัด", "chat").unwrap();
    let context = store.context("wor", "drink คืออะไร", 5);
    assert!(!context.is_empty());
    assert_eq!(context[0].key, "drink");
    let _ = std::fs::remove_file(&p);
}
