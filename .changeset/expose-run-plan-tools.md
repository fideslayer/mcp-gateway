---
"fideslayer-mcp-gateway": minor
---

Expose the run-plan tools (`set_run_plan`, `draft_plan_area_flow`, `accept_plan_area_flow`, `record_plan_area_not_applicable`) and the new evidence-requirements, miss-review, missing-run and workspace artifact routes by updating the Registry submodule to `main`. The tool descriptions for `create_run_for_flow`, `set_run_plan`, `execute_run`, `submit_run_result` and `review_run` now state the run order: `create_run_for_flow` -> `set_run_plan` -> `execute_run` -> `submit_run_result` -> `review_run`.
