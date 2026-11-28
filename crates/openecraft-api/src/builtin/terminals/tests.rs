use super::*;
use crate::builtin::testing::*;

#[test]
fn strips_levels_jumpers_and_order() {
    let mut s = demo_session();
    let list = run(&mut s, "list_strips", json!({})).unwrap();
    assert_eq!(list[0]["strip"], "-X1");
    assert_eq!(list[0]["terminals"], 4);
    assert!(run(&mut s, "get_strip", json!({ "strip": "-X9" })).is_err());

    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "level": 2 })).unwrap();
    let blocks: Vec<Value> = strip["rail"].as_array().unwrap().iter().filter(|e| e["kind"] == "terminal").map(|e| e["terminals"].clone()).collect();
    assert_eq!(blocks[0], json!(["1", "2"]));
    assert_eq!(strip["terminals"][1]["level"], 2);
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "77", "level": 2 })).is_err());

    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "jumper": 5 })).unwrap();
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "jumper": 5 })).unwrap();
    assert!(strip["jumpers"][0]["problem"].as_str().unwrap().contains("different levels"));
    let strip = run(&mut s, "set_jumper_kind", json!({ "strip": "-X1", "jumper": 5, "kind": "wire" })).unwrap();
    assert_eq!(strip["jumpers"][0]["kind"], "wire");
    assert!(strip["jumpers"][0]["problem"].is_null());
    assert!(run(&mut s, "set_jumper_kind", json!({ "strip": "-X1", "jumper": 5, "kind": "glue" })).is_err());

    let strip = run(&mut s, "set_strip", json!({ "strip": "-X1", "spares": 2, "order": "3,1,2,PE" })).unwrap();
    let order: Vec<&str> = strip["terminals"].as_array().unwrap().iter().map(|t| t["terminal"].as_str().unwrap()).collect();
    assert_eq!(&order[..4], ["3", "1", "2", "PE"]);
    assert_eq!(strip["terminals"].as_array().unwrap().len(), 6);
    assert!(run(&mut s, "set_strip", json!({ "strip": "-X1", "order": "9" })).is_err());
    let strip = run(&mut s, "renumber_strip", json!({ "strip": "-X1" })).unwrap();
    assert_eq!(strip["renumbered"], 3);
}

#[test]
fn terminals_with_one_designation_get_their_level_by_symbol() {
    let mut prj = openecraft_core::sample::demo_project();
    let first = strips::terminals(&prj, "-X1")[0].clone();
    for dx in [200.0, 240.0] {
        let id = prj.new_id();
        let mut sym = prj.pages[first.page].symbols[first.sym].clone();
        sym.id = id;
        sym.pos.x += dx;
        prj.pages[first.page].symbols.push(sym);
    }
    let mut s = with_project(prj);
    let strip = run(&mut s, "get_strip", json!({ "strip": "-X1" })).unwrap();
    let ones: Vec<&Value> = strip["terminals"].as_array().unwrap().iter().filter(|t| t["terminal"] == "1").collect();
    assert_eq!(ones.len(), 3);
    let (second, third) = (ones[1]["id"].as_u64().unwrap(), ones[2]["id"].as_u64().unwrap());

    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": second, "level": 2 })).unwrap();
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": third, "level": 3 })).unwrap();
    let seen: Vec<(u64, String)> = strip["terminals"].as_array().unwrap().iter().filter(|t| t["terminal"] == "1").map(|t| (t["level"].as_u64().unwrap(), t["key"].as_str().unwrap().to_string())).collect();
    assert_eq!(seen, [(1, "1".to_string()), (2, "1@2".to_string()), (3, "1@3".to_string())]);
    let blocks: Vec<Value> = strip["rail"].as_array().unwrap().iter().filter(|e| e["kind"] == "terminal").map(|e| e["terminals"].clone()).collect();
    assert_eq!(blocks[0], json!(["1", "1@2", "1@3"]));

    // The jumper belongs to the symbol, not to the designation.
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": second, "jumper": 4 })).unwrap();
    let jumpers: Vec<u64> = strip["terminals"].as_array().unwrap().iter().filter(|t| t["terminal"] == "1").map(|t| t["jumper"].as_u64().unwrap()).collect();
    assert_eq!(jumpers, [0, 4, 0]);

    // The symbol must carry the designation given; back to level 1 drops the level.
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "id": second, "level": 2 })).is_err());
    let prj = s.project().unwrap().clone();
    assert_eq!(prj.pages[first.page].symbols.iter().find(|x| x.id == second).unwrap().level, Some(2));
}
