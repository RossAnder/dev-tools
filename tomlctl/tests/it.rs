//! The integration tests, linked as one executable. Each sibling file is a
//! module here, so an edit to the library relinks one test binary instead of
//! one per file.

mod common;

mod agent_contract;
mod agents_audit;
mod agents_record;
mod array_predicates;
mod backlog_check_batch;
mod backlog_convert;
mod backlog_edit;
mod backlog_queue;
mod backlog_read;
mod backlog_reconcile;
mod backlog_write;
mod blocks;
mod broken_pipe;
mod capabilities;
mod capture_check;
mod design;
mod doc_writes;
mod field_flags;
mod flow_active;
mod flow_doctor;
mod flow_list;
mod flow_resolve;
mod flow_tracking;
mod flow_tracking_e2e;
mod gate_base;
mod gate_reap;
mod gate_replay;
mod gate_run_list;
mod gate_runner;
mod id_aliases;
mod in_process;
mod inputs;
mod integration;
mod integrity_guards;
mod items_dry_run;
mod items_get_ids;
mod json;
mod last_updated_stamp;
mod layout_stamp;
mod library_facade;
mod list_grep;
mod list_limited;
mod output_nesting;
mod output_options;
mod output_trim;
mod owners;
mod payload_toml;
mod plan_approve;
mod plan_check;
mod plan_checkpoint;
mod plan_close;
mod plan_commit_paths;
mod plan_critique;
mod plan_drift;
mod plan_duplicates;
mod plan_emit;
mod plan_lifecycle;
mod plan_milestone;
mod plan_next;
mod plan_open;
mod plan_page;
mod plan_probes;
mod plan_progress;
mod plan_records;
mod plan_refusals;
mod plan_request;
mod plan_run_records;
mod plan_stage;
mod plan_surface;
mod plan_task_check;
mod plan_view;
mod review_add;
mod review_anchor;
mod review_apply;
mod review_catalogue;
mod review_ceiling;
mod review_cells;
mod review_cover;
mod review_digest;
mod review_escalations;
mod review_finish;
mod review_harness;
mod review_plan_records;
mod review_propose_admission;
mod review_propose_slices;
mod review_query;
mod review_reconcile;
mod review_replay;
mod review_reproduce;
mod review_resolve;
mod review_run_show;
mod review_runs;
mod review_schedule;
mod review_settle;
mod review_stats;
mod review_store;
mod review_survey;
mod review_triage;
mod review_verdict;
mod review_vocabulary;
mod store_guard;
mod sweep;
mod tasks_audit;
mod tasks_finding_links;
mod tasks_graph;
mod tasks_read;
mod tasks_snapshot;
mod tasks_spec_add;
mod tasks_write;
mod updated_stamp;

/// A sibling file missing from the list above compiles into no target, since
/// the manifest turns test auto-discovery off, and its tests would never run.
#[test]
fn every_test_file_is_a_module_of_this_binary() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let declared = include_str!("it.rs");
    let missing: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            let stem = path.file_stem()?.to_str()?.to_string();
            (path.extension()? == "rs").then_some(stem)
        })
        .filter(|stem| stem != "it")
        .filter(|stem| !declared.contains(&format!("\nmod {stem};")))
        .collect();
    assert!(
        missing.is_empty(),
        "test files that are not modules of tests/it.rs: {missing:?}"
    );
}
