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

#[test]
fn a_placed_strip_follows_the_blocks_of_its_levels() {
    // Terminal 1 drawn three times, the placed strip as long as its six blocks.
    let mut prj = openecraft_core::sample::demo_project();
    let first = strips::terminals(&prj, "-X1")[0].clone();
    for dx in [200.0, 240.0] {
        let id = prj.new_id();
        let mut sym = prj.pages[first.page].symbols[first.sym].clone();
        sym.id = id;
        sym.pos.x += dx;
        prj.pages[first.page].symbols.push(sym);
    }
    let six = strips::strip_length(&prj, "-X1");
    let (ei, item) = prj.layout.find_device("-X1").map(|(e, it)| (e, it.id)).unwrap();
    prj.layout.enclosures[ei].items.iter_mut().find(|i| i.id == item).unwrap().w = six;
    let ones: Vec<u64> = strips::terminals(&prj, "-X1").into_iter().filter(|t| t.label == "1").map(|t| t.id).collect();
    let mut s = with_project(prj);

    // Levels 2 and 3 for the copies: four blocks, and the strip two terminals shorter.
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[1], "level": 2 })).unwrap();
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[2], "level": 3 })).unwrap();
    let four = strips::strip_length(s.project().unwrap(), "-X1");
    assert!((six - four - 2.0 * 5.2).abs() < 0.01, "{six} {four}");
    let placed = run(&mut s, "get_panel_points", json!({ "id": item })).unwrap();
    let points = placed[0]["points"].as_array().unwrap();
    let x = |t: &str| points.iter().find(|p| p["terminal"] == t && p["pin"] == "1").and_then(|p| p["pos"][0].as_f64()).unwrap();
    // Each block keeps the width of its part.
    assert!((x("2") - x("1") - 5.2).abs() < 0.01, "{} {}", x("1"), x("2"));
    let prj = s.project().unwrap();
    assert!((prj.layout.enclosures[ei].item(item).unwrap().w - four).abs() < 0.01);
}

/// The demo with terminal 1 of -X1 drawn three times; returns the session and the ids
/// of the three symbols.
fn three_ones(prepare: impl FnOnce(&mut Project)) -> (Session, Vec<u64>) {
    let mut prj = openecraft_core::sample::demo_project();
    let first = strips::terminals(&prj, "-X1")[0].clone();
    for dx in [200.0, 240.0] {
        let id = prj.new_id();
        let mut sym = prj.pages[first.page].symbols[first.sym].clone();
        sym.id = id;
        sym.pos.x += dx;
        prj.pages[first.page].symbols.push(sym);
    }
    prepare(&mut prj);
    let ids = strips::terminals(&prj, "-X1").into_iter().filter(|t| t.label == "1").map(|t| t.id).collect();
    (with_project(prj), ids)
}

#[test]
fn a_jumper_follows_its_terminal_to_another_level() {
    let (mut s, ones) = three_ones(|_| {});
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[1], "level": 2, "jumper": 4 })).unwrap();
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[1], "level": 3 })).unwrap();
    let jumpers = s.project().unwrap().strips["-X1"].jumpers.clone();
    assert_eq!(jumpers.into_iter().collect::<Vec<_>>(), [("1@3".to_string(), 4)]);
    let an = openecraft_core::analysis::Analysis::checked(s.project().unwrap());
    assert!(!an.issues.iter().any(|i| i.message().contains("which is not placed")));

    // A level another symbol has already is refused.
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[2], "level": 3 })).is_err());

    // Terminal 1@2 drawn twice: the jumper belongs to the key and stays with the symbol
    // that keeps it; the one moved to level 3 gets none, so no jumper bridges two levels.
    let (mut s, ones) = three_ones(|prj| {
        for t in strips::terminals(prj, "-X1").into_iter().filter(|t| t.label == "1").skip(1) {
            prj.pages[t.page].symbols[t.sym].level = Some(2);
        }
        prj.strips.entry("-X1".into()).or_default().jumpers.insert("1@2".into(), 4);
    });
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[2], "level": 3 })).unwrap();
    let jumpers = s.project().unwrap().strips["-X1"].jumpers.clone();
    assert_eq!(jumpers.into_iter().collect::<Vec<_>>(), [("1@2".to_string(), 4)]);
}

#[test]
fn a_symbol_is_found_by_its_id_and_its_key() {
    let (mut s, ones) = three_ones(|_| {});
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[1], "level": 2 })).unwrap();
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1@2", "id": ones[1], "level": 3 })).unwrap();
    let row = strip["terminals"].as_array().unwrap().iter().find(|t| t["id"] == ones[1]).unwrap().clone();
    assert_eq!(row["key"], "1@3");
}

#[test]
fn a_symbol_level_under_a_level_of_the_strip_says_so() {
    // An older project: designation 3 on level 2 by the strip. A level by id is refused
    // and says where the level comes from; without id it goes to the designation.
    let (mut s, _) = three_ones(|prj| {
        prj.strips.entry("-X1".into()).or_default().levels.insert("3".into(), 2);
    });
    let three = strips::terminals(s.project().unwrap(), "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let before = s.project().unwrap().clone();
    let err = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "3", "id": three.id, "level": 1 })).unwrap_err();
    assert!(err.contains("has its level from the strip"), "{err}");
    assert_eq!(s.project().unwrap(), &before);
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "3", "level": 1 })).unwrap();
    let row = strip["terminals"].as_array().unwrap().iter().find(|t| t["id"] == three.id).unwrap().clone();
    assert_eq!((row["level"].clone(), row["key"].clone()), (json!(1), json!("3")));
    // Without a level of the strip, level 1 leaves nothing on the symbol.
    let (mut s, _) = three_ones(|_| {});
    let two = strips::terminals(s.project().unwrap(), "-X1").into_iter().find(|t| t.label == "2").unwrap();
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "id": two.id, "level": 2 })).unwrap();
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "id": two.id, "level": 1 })).unwrap();
    let prj = s.project().unwrap();
    assert!(prj.pages.iter().flat_map(|p| &p.symbols).all(|x| x.level.is_none()));
}

#[test]
fn spare_terminals_leave_a_placed_strip_as_long_as_it_is() {
    // As before levels on symbols: a new number of spare terminals does not refit.
    let mut s = demo_session();
    let (ei, id, w) = { let prj = s.project().unwrap(); let (ei, it) = prj.layout.find_device("-X1").unwrap(); (ei, it.id, it.w) };
    run(&mut s, "set_strip", json!({ "strip": "-X1", "spares": 3 })).unwrap();
    assert_eq!(s.project().unwrap().layout.enclosures[ei].item(id).unwrap().w, w);
}

#[test]
fn a_level_given_by_key_goes_to_its_symbols() {
    let (mut s, ones) = three_ones(|_| {});
    run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1", "id": ones[1], "level": 2, "jumper": 6 })).unwrap();
    let strip = run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "1@2", "level": 3 })).unwrap();
    let keys: Vec<&str> = strip["terminals"].as_array().unwrap().iter().filter(|t| t["terminal"] == "1").map(|t| t["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["1", "1", "1@3"]);
    let data = &s.project().unwrap().strips["-X1"];
    assert!(data.levels.is_empty(), "no level stored under a key: {:?}", data.levels);
    assert_eq!(data.jumpers.get("1@3"), Some(&6));
}

#[test]
fn a_designation_drawn_only_on_upper_levels_is_no_key() {
    // Terminal 2 only on levels 2 and 3: "2" without id names no terminal.
    let mut prj = openecraft_core::sample::demo_project();
    let two = strips::terminals(&prj, "-X1").into_iter().find(|t| t.label == "2").unwrap();
    prj.pages[two.page].symbols[two.sym].level = Some(2);
    let mut s = with_project(prj);
    let before = s.project().unwrap().clone();
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "level": 3 })).is_err());
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "2", "jumper": 4 })).is_err());
    assert_eq!(s.project().unwrap(), &before);
    // A level taken by a symbol is refused by designation too.
    let mut prj = openecraft_core::sample::demo_project();
    let three = strips::terminals(&prj, "-X1").into_iter().find(|t| t.label == "3").unwrap();
    let mut b = prj.pages[three.page].symbols[three.sym].clone();
    b.id = prj.new_id();
    b.level = Some(2);
    prj.pages[three.page].symbols.push(b);
    let mut s = with_project(prj);
    assert!(run(&mut s, "set_terminal", json!({ "strip": "-X1", "terminal": "3", "level": 2 })).is_err());
}
