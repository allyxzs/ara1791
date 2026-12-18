use ara1791::*;
#[test] fn demo_scores_ranked() { let s = summarize(&demo_items()).unwrap(); assert_eq!(s.count, 4); assert!(s.rows[0].score >= s.rows[s.count-1].score); assert_eq!(s.best, s.rows[0].name); }
#[test] fn score_bounds() { assert!(score(&[0.0; 4]) >= 0.0); assert!(score(&[9999.0; 4]) <= 100.0); }
#[test] fn empty_rejected() { assert!(summarize(&[]).is_err()); }
#[test] fn negative_rejected() { let bad = vec![Item { name: "x".into(), vals: vec![-1.0; 4] }]; assert!(summarize(&bad).is_err()); }
#[test] fn parse_example() { let it = parse_items(&std::fs::read_to_string("exemplo/exemplo.json").unwrap()).unwrap(); assert_eq!(it.len(), 4); }
#[test] fn parse_garbage_rejected() { assert!(parse_items("hello").is_err()); }
#[test] fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains(ACCENT)); }
#[test] fn verdicts_trilingual() { for sc in [90.0, 55.0, 10.0] { assert_ne!(verdict(sc,"en"), verdict(sc,"pt")); assert_ne!(verdict(sc,"en"), verdict(sc,"es")); } }
#[test] fn page_trilingual() {
    for lg in ["\"en\": {", "\"pt\": {", "\"es\": {"] { assert!(PAGE.contains(lg), "{}", lg); }
    assert!(PAGE.contains("localStorage")); assert!(PAGE.contains("data-lang"));
    assert!(PAGE.matches("\"sub\":").count() >= 3, "key sub");
    assert!(PAGE.matches("\"demo\":").count() >= 3, "key demo");
    assert!(PAGE.matches("\"run\":").count() >= 3, "key run");
    assert!(PAGE.matches("\"input\":").count() >= 3, "key input");
    assert!(PAGE.matches("\"results\":").count() >= 3, "key results");
    assert!(PAGE.matches("\"score\":").count() >= 3, "key score");
    assert!(PAGE.matches("\"average\":").count() >= 3, "key average");
    assert!(PAGE.matches("\"best\":").count() >= 3, "key best");
    assert!(PAGE.matches("\"items\":").count() >= 3, "key items");
    assert!(PAGE.matches("\"empty\":").count() >= 3, "key empty");
    assert!(PAGE.matches("\"footer\":").count() >= 3, "key footer");
    assert!(PAGE.matches("\"hero\":").count() >= 3, "key hero");
    assert!(PAGE.matches("\"title\":").count() >= 3, "key title");
    assert!(PAGE.matches("\"slogan\":").count() >= 3, "key slogan");
}
#[test] fn readmes_exist_and_link() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("README.md"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("README.md"));
}
#[test] fn summary_json_shape() { let j = summary_json(&summarize(&demo_items()).unwrap()); assert!(j.contains("\"average\"")); assert!(j.contains("\"totals\"")); }
