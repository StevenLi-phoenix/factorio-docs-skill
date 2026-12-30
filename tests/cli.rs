//! Runs the real binary on the docs in `data/`. These also gate the automatic updates.
use std::process::Command;

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_factorio-docs"))
        .args(args)
        .env("FACTORIO_DOCS_DATA", concat!(env!("CARGO_TARGET_TMPDIR"), "/empty"))
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

/// Signature line of the first result.
fn first(args: &[&str]) -> String {
    let (ok, out) = run(&[&["search"], args].concat());
    assert!(ok);
    out.lines().find(|l| l.starts_with('[')).unwrap_or_default().to_string()
}

#[test]
fn exact_name_comes_first() {
    assert_eq!(first(&["WaitCondition"]), "[concept] WaitCondition");
    assert_eq!(first(&["LuaSpacePlatform"]), "[class] LuaSpacePlatform");
    assert_eq!(first(&["on_built_entity"]), "[event] defines.events.on_built_entity");
}

#[test]
fn members_are_found_by_owner_and_name() {
    assert!(first(&["LuaEntity.damage"]).starts_with("[method] LuaEntity:damage("));
    assert!(first(&["luaentity:die"]).starts_with("[method] LuaEntity:die("));
    assert!(first(&["RecipePrototype.energy_required"]).starts_with("[property] RecipePrototype.energy_required?"));
}

#[test]
fn inherited_members_are_found() {
    assert!(first(&["LuaSpacePlatformHubControlBehavior.entity"]).starts_with("[attribute] LuaControlBehavior.entity"));
    let (_, out) = run(&["search", "--parent", "AssemblingMachinePrototype", "max_health"]);
    assert!(out.contains("EntityWithHealthPrototype.max_health"), "{out}");
}

#[test]
fn plain_words_match_camel_case_names() {
    let (_, out) = run(&["search", "--top", "3", "space", "platform", "damage"]);
    assert!(out.contains("LuaSpacePlatform"), "{out}");
}

#[test]
fn fields_are_part_of_the_text() {
    let (_, out) = run(&["search", "--exact", "--verbose", "WaitCondition"]);
    assert!(out.contains("damage?: uint32"), "{out}");
}

#[test]
fn odd_input_does_not_crash() {
    assert!(run(&["search", "zzzqqq"]).1.starts_with("# 0 of 0"));
    assert!(run(&["search", "\"(*:.钷素"]).0);
    assert!(!run(&["search"]).0);
}

#[test]
fn every_kind_is_indexed() {
    let (_, out) = run(&["status"]);
    for kind in
        ["class", "method", "attribute", "event", "concept", "define", "global", "prototype", "type", "property"]
    {
        let n = out
            .split([' ', '(', ','])
            .zip(out.split([' ', '(', ',']).skip(1))
            .find(|p| p.1.trim_end_matches([')', '\n']) == kind);
        assert!(n.is_some_and(|p| p.0.parse::<u32>().is_ok_and(|n| n > 0)), "no {kind} in {out}");
    }
}
