# Live check: a background agent's message sent while a picker is open

**Queued.** The message was held while the picker was open and reached the orchestrator straight after the picker's result. It did not interrupt or cancel the picker, and it was not lost.

- Date: 2026-12-16
- Claude Code: 2.1.348, attended terminal session, Linux
- Handover: H1 (task 28, backlog B-d05d1f05)

## Probe

One background agent, launched with no name, slept 30 seconds and then sent one `SendMessage` to `main` reading `live-check ping`. The orchestrator opened a two-option `AskUserQuestion` right after the launch, and the user left it open for about 95 seconds before answering.

## Timeline

Local time (+02:00), from the session transcript, except the two agent rows, which come from the agent's own log.

| Time | Event |
| --- | --- |
| 13:12:58.5 | `AskUserQuestion` call; the picker opens |
| 13:13:28 | agent: sleep over, about to send |
| 13:13:31.2 | ping enqueued for the main conversation |
| 13:13:33 | agent: `SendMessage` has returned |
| 13:13:35.8 | the agent's final report and its completion notice enqueued |
| 13:14:33.6 | the user answers; the picker's result is recorded, and all three queued entries leave the queue within 5 ms |

## Observations

- **Orchestrator:** it saw nothing until the picker was answered. The ping was held 62 seconds, then arrived in the same turn as the picker's result, after it, followed by the agent's final report.
- **Agent:** it did not wait for the picker. `SendMessage` returned within the 5 seconds between its two log lines, with `{"success":true,"message":"Message queued for the main conversation's next turn."}`, and the agent finished about a minute before the picker closed.
- **User:** the screen showed `Message from @general-purpose (ctrl+o to expand)` twice while the picker was open. The sender and the notice were visible, the message text was not without expanding. The two lines match the ping and the final report.

## Not tested

- A worker that polls for an answer after sending. This agent sent and finished, so the note says nothing about a worker's own timeout.
- More than one sender, an agent launched by a Workflow, or a question asked in plain chat.
