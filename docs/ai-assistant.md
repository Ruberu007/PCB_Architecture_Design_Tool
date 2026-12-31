# AI assistant

The assistant prepares each stage. A person only checks and approves.

## How it works

1. It finds the first stage that is not finished.
2. It asks the AI for a draft, and the app runs its own rules and calculations.
3. It shows one approval form and waits. Nothing is approved before that.
4. After the approval it saves the decision with the person's name, and continues with the next stage.

The code is in `frontend/src/assistant`. Each stage is one runner with a `prepare` function that returns `done`, a `draft` to approve, or `stop` with a reason. Runners use the normal project routes, so every backend rule, revision check and audit record still applies. All progress is in the project data. After a reload or a restart, the assistant continues at the same place.

## What the AI does and what it does not do

| The AI | The app (rules in Rust) | The person |
| --- | --- | --- |
| Writes requirements, architectures and blocks | Checks IDs, references and formats | Approves or rejects each item |
| Estimates power values, marked `AI_SUGGESTED` | Calculates power, margins and battery run time | Approves the values and each critical risk |
| Proposes part numbers | Downloads the official document and looks for the exact number | Approves and chooses parts |
| Writes reason, risk and next action for open points | Decides pass, fail or not verified | Accepts each risk, or corrects the design |

Rules that protect the person:

- An AI estimate is never evidence. A requirement does not pass because of it.
- A part that was not found in an official document cannot be approved.
- Failed checks, critical points and notes that start with "Not recommended:" are not ticked.
- A stage with open points cannot finish until each one is accepted or corrected.
- A priority that the text does not give is saved as Medium, and the form says so.

## Backend routes

Both routes return drafts only. They save nothing.

| Method | Path | Purpose |
| --- | --- | --- |
| POST | `/api/projects/{id}/assistant/parts` | Up to three part proposals for `functional_block_id`. Only addresses on manufacturer domains from the trusted source list are kept. |
| POST | `/api/projects/{id}/assistant/review-notes` | Notes for 1 to 25 open points. The answer must have exactly one complete note for each point. |

## Tests

- `crates/server/tests/support/assistant_flow.rs`: the two routes, and a manual server with practice datasheets (`serve_assistant_fixture`, port 3143).
- `crates/server/tests/power.rs`: AI values keep their label, and a refused answer is requested once more.
- `frontend/src/test/assistant.test.tsx`: the approval form and the order of work.
