# Planning

## Criteria and milestones

A brief written from now on numbers its success criteria: each is a bullet opening `S<n>:`, as in `- S3: a run resumes after a restart`. Numbers are never reused, and a reworded criterion keeps its number.

A milestone carries `serves`, the criterion ids it works towards, or `support`, one line saying what kind of work it is when it serves none directly: `apply`, `settle` and `cleanup` milestones always use it, and the user may keep any other milestone as support. `plan milestone add` and `update` write them with `--serves S1,S3` and `--support '<what it is>'`.

`plan check` reports:

| Class | Severity | When |
|---|---|---|
| `plan/milestone-unserved` | warn | A milestone has neither `serves` nor `support` |
| `plan/serves-unknown` | error | `serves` names an id the brief does not hold |
| `plan/criteria-unnumbered` | warn | An unapproved plan's brief numbers none of its criteria |

A plan already approved with an unnumbered brief gets none of the three, so no running flow starts failing.

## Deciding what belongs

The test is against the Intent first, then the criteria. Work that is worthwhile but serves neither is offered to the user with three answers: add a criterion it serves, keep it as support work, or put it in the backlog as a direction. It is never refused and never quietly kept. A criterion added after approval is said to the user as a wider goal, not shown as a passed check. A milestone can be added and elaborated after every row of the plan is done, as at the last milestone's checkpoint: stage `done` refuses it only once the flow is closed.

Deferred milestones are a choice at approval: each is shown with what it serves and why it waits, and the user can keep it, or send it to the backlog instead.
