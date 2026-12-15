//! Black-box coverage for the backlog focus queue, `backlog next`, tiers and
//! datetime captures.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{age_terminal_date, backlog, cli, sandbox, store_path};

fn mint(root: &Path, summary: &str) -> String {
    let added = backlog(root, &["add", "--summary", summary, "--kind", "debt"]);
    added["id"].as_str().unwrap().to_string()
}

fn row(root: &Path, id: &str) -> toml::Value {
    let text = fs::read_to_string(store_path(root)).unwrap();
    let doc: toml::Value = toml::from_str(&text).unwrap();
    doc["backlog"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap()
        .clone()
}

fn queue(out: &Value) -> Vec<String> {
    out["queue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn next_ids(root: &Path, extra: &[&str]) -> Vec<String> {
    let mut args = vec!["next"];
    args.extend_from_slice(extra);
    backlog(root, &args)
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn add_then_at_one_puts_the_new_row_first() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    let c = mint(&root, "gamma");

    let first = backlog(&root, &["focus", &a, &b]);
    assert_eq!(queue(&first), [a.clone(), b.clone()]);
    let second = backlog(&root, &["focus", &c, "--at", "1"]);
    assert_eq!(queue(&second), [c.clone(), a.clone(), b.clone()]);
    assert_eq!(
        second["changed"][0],
        json!({"id": c, "before": null, "after": 1})
    );
    assert_eq!(next_ids(&root, &[]), [c, a, b]);
}

#[test]
fn up_and_down_swap_with_the_neighbour() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    let c = mint(&root, "gamma");
    backlog(&root, &["focus", &a, &b, &c]);

    let up = backlog(&root, &["focus", &c, "--up"]);
    assert_eq!(queue(&up), [a.clone(), c.clone(), b.clone()]);
    let down = backlog(&root, &["focus", &a, "--down"]);
    assert_eq!(queue(&down), [c.clone(), a.clone(), b.clone()]);

    let top = backlog(&root, &["focus", &c, "--up"]);
    assert_eq!(top["changed"], json!([]));
    assert_eq!(queue(&top), [c, a, b]);
}

#[test]
fn remove_drops_the_rank_and_leaves_positions_dense() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    let c = mint(&root, "gamma");
    backlog(&root, &["focus", &a, &b, &c]);

    let out = backlog(&root, &["focus", &b, "--remove"]);
    assert_eq!(queue(&out), [a.clone(), c.clone()]);
    assert!(row(&root, &b).get("focus").is_none());

    let next = backlog(&root, &["next"]);
    assert_eq!(next[0]["id"], json!(a));
    assert_eq!(next[0]["position"], json!(1));
    assert_eq!(next[1]["id"], json!(c));
    assert_eq!(next[1]["position"], json!(2));
    assert_eq!(next.as_array().unwrap().len(), 2);
}

#[test]
fn next_fill_appends_unranked_rows_and_tier_filters() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    let c = mint(&root, "gamma");
    let d = mint(&root, "delta");
    backlog(&root, &["edit", &a, "--tier", "deep"]);
    backlog(&root, &["edit", &b, "--tier", "lite"]);
    backlog(&root, &["edit", &c, "--tier", "human"]);
    backlog(&root, &["focus", &c, &a, &b]);

    assert_eq!(
        next_ids(&root, &["--tier", "lite"]),
        std::slice::from_ref(&b)
    );
    let all = backlog(&root, &["next", "--tier", "lite", "--fill"]);
    let ids: Vec<&str> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [b.as_str(), d.as_str()]);
    assert_eq!(all[0]["position"], json!(3));
    assert!(all[1].get("position").is_none());
}

#[test]
fn fill_orders_unranked_rows_oldest_first() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    let c = mint(&root, "gamma");
    backlog(&root, &["focus", &c]);

    let ids = next_ids(&root, &["--fill"]);
    assert_eq!(ids[0], c);
    let mut rest = ids[1..].to_vec();
    rest.sort();
    let mut want = vec![a, b];
    want.sort();
    assert_eq!(rest, want);
}

#[test]
fn edit_tier_sets_and_clears() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");

    let set = backlog(&root, &["edit", &a, "--tier", "deep"]);
    assert_eq!(set["rows"][0]["changed"], json!(true));
    assert_eq!(row(&root, &a)["tier"].as_str(), Some("deep"));

    let clear = backlog(&root, &["edit", &a, "--clear-tier"]);
    assert_eq!(clear["rows"][0]["changed"], json!(true));
    assert!(row(&root, &a).get("tier").is_none());

    cli(&root)
        .args(["backlog", "edit", &a, "--tier", "bogus"])
        .write_stdin("")
        .assert()
        .failure();
}

#[test]
fn fresh_captures_carry_a_z_datetime_the_date_filter_finds() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");

    let r = row(&root, &a);
    let created = r["created"].as_datetime().expect("created is a datetime");
    let rendered = created.to_string();
    assert!(rendered.ends_with('Z'), "created: {rendered}");
    let last_seen = r["last_seen"]
        .as_datetime()
        .expect("last_seen is a datetime");
    assert!(last_seen.to_string().ends_with('Z'));

    let day = &rendered[..10];
    let hits = backlog(&root, &["list", "--where", &format!("created={day}")]);
    assert_eq!(hits[0]["id"], json!(a));
    let none = backlog(&root, &["list", "--where-lt", &format!("created={day}")]);
    assert_eq!(none, json!([]));
}

#[test]
fn resolve_drops_the_rank_and_promote_keeps_it() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    backlog(&root, &["focus", &a, &b]);

    backlog(&root, &["triage", &a, "--resolve", "--resolution", "done"]);
    assert!(row(&root, &a).get("focus").is_none());

    backlog(
        &root,
        &["triage", &b, "--promote", "--external", "--to", "elsewhere"],
    );
    assert_eq!(row(&root, &b)["status"].as_str(), Some("promoted"));
    assert_eq!(row(&root, &b)["focus"].as_integer(), Some(2));
}

#[test]
fn a_parked_item_leaves_the_queue_and_stays() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha");
    let b = mint(&root, "beta");
    backlog(&root, &["focus", &a, &b]);

    let out = backlog(
        &root,
        &["triage", &a, "--park", "--reason", "not this quarter"],
    );
    assert_eq!(out["transition"], json!("park"));
    let parked = row(&root, &a);
    assert_eq!(parked["status"].as_str(), Some("parked"));
    assert_eq!(parked["park_reason"].as_str(), Some("not this quarter"));
    assert!(parked["parked"].is_datetime(), "{parked}");
    assert!(parked.get("focus").is_none());

    assert_eq!(next_ids(&root, &["--fill"]), std::slice::from_ref(&b));
    let live = backlog(&root, &["list", "--live", "--count"]);
    assert_eq!(live["count"], json!(1), "{live}");

    age_terminal_date(&store_path(&root), "parked");
    let swept = backlog(&root, &["compact", "--older-than", "1d"]);
    assert_eq!(swept["compacted"], json!(0));
    assert_eq!(
        row(&root, &a)["park_reason"].as_str(),
        Some("not this quarter")
    );
}

#[test]
fn waiting_items_are_not_offered() {
    let (_tmp, root) = sandbox();
    let sorted = |summary: &str, set: &[&str]| {
        let id = mint(&root, summary);
        let mut args = vec!["edit", &id];
        for pair in set {
            args.extend(["--set", pair]);
        }
        if !set.is_empty() {
            backlog(&root, &args);
        }
        id
    };
    let waiting = ["need=waiting", "waits_on=a release"];
    let queued_waiting = sorted("alpha", &waiting);
    let queued_decision = sorted("beta", &["need=decision"]);
    sorted("gamma", &waiting);
    sorted("delta", &["need=decision"]);
    sorted("epsilon", &["need=investigation"]);
    let ready = sorted("zeta", &["need=ready"]);
    let unsorted = sorted("eta", &[]);
    backlog(&root, &["focus", &queued_waiting, &queued_decision]);

    let ranked = backlog(&root, &["next"]);
    assert_eq!(ranked.as_array().unwrap().len(), 1, "{ranked}");
    assert_eq!(ranked[0]["id"], json!(queued_decision));
    assert_eq!(
        ranked[0]["position"],
        json!(2),
        "a waiting row keeps its place in the queue"
    );

    let mut filled = next_ids(&root, &["--fill"]);
    assert_eq!(filled.remove(0), queued_decision);
    filled.sort();
    let mut want = vec![ready, unsorted];
    want.sort();
    assert_eq!(filled, want);
}

#[test]
fn capabilities_lists_the_tier_values_for_next() {
    let (_tmp, root) = sandbox();
    let out = cli(&root)
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let caps: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let values = &caps["commands"]["backlog"]["subcommands"]["next"]["flags"]["--tier"]["values"];
    assert_eq!(values, &json!(["lite", "deep", "human"]));
}
