//! The stored vocabulary of the store's `[policy]` table, which `check` holds
//! each field against.

use super::schema::{POLICY_ORIGIN_DEFAULT, POLICY_ORIGIN_PLAN};

pub(crate) const CHECKPOINTS_VALUES: [&str; 3] = ["single", "milestones", "per-batch"];
pub(crate) const GRANULARITY_VALUES: [&str; 3] = ["per-task", "per-checkpoint", "single-commit"];
pub(crate) const ORIGIN_VALUES: [&str; 2] = [POLICY_ORIGIN_PLAN, POLICY_ORIGIN_DEFAULT];
