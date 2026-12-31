# User-friendly UI and dependable AI connection: design

**Why.** The engineering functions work, but a first-time engineer cannot see what to do next, can create duplicate projects by accident, and gets AI errors that look like a bad key when the key is fine.

**For.** Engineers using the tool for the first time. Approved by Milinda on 2026-12-31 ("proceed with your suggestions"), with the added request to check the model API connection and every stage of the flow.

## Goals

1. Simple home page: one "Next step" card and a stage list (done / current / locked). Detailed numbers are one click lower.
2. Guided menu: the same 8 stages with ticks and locks. A locked page says what is missing and links to it.
3. Safe saving: "Save changes" updates the same project. "Make a copy" is separate.
4. First-time setup: create a project, connect AI or continue without it, or open the demo.
5. Plain words instead of raw codes, one short safety note per page, a "?" for technical terms.
6. Approve several requirements together, after a confirmation.
7. Larger text (12 px minimum) and clear buttons.
8. AI connection: correct request parameters for current models, enough time for analysis, provider addresses filled in, key kept when only the model changes, errors that say what to do.

## Not changed

Engineering checks, approval rules, stale detection, audit history, stored data. AI output stays an unapproved draft. No approval is automatic.

## Anti-goals

- A lock must never hide existing records. If a stage already has records, show them with a warning.
- A failed data load must never look like "locked" or "done".
- Approving several requirements must use the same per-requirement endpoint and revision check as approving one.

## Approaches

| Approach | Trade-off |
|---|---|
| **Improve the existing screens (chosen)** | Keeps all tested engineering behaviour; the detailed workbenches stay dense |
| New step-by-step wizard | Simplest look, but duplicates 12 stages of tested logic |
| Text and style changes only | Quick, but does not solve "what do I do next?" |

Stage status is worked out in the browser from the existing workspace endpoints, because each already returns `prerequisite_met`. A new backend endpoint would repeat those rules.

## Left to the builder

Layout details, exact wording, file split.
