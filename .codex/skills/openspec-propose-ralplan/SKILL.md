---
name: openspec-propose-ralplan
description: Propose a new OpenSpec change, generate all apply-ready artifacts, then hand them to ralplan for consensus planning.
license: MIT
compatibility: Requires openspec CLI and oh-my-codex planning workflows.
metadata:
  author: project
  version: "1.0"
---

Propose a new change, generate all artifacts needed for implementation, then hand the result to `ralplan`.

I'll create a change with artifacts:
- proposal.md (what & why)
- design.md (how)
- tasks.md (implementation steps)
- specs/<capability>/spec.md (requirements and scenarios)

When the change is apply-ready, I will invoke `ralplan` automatically.

---

**Input**: The user's request should include a change name (kebab-case) OR a description of what they want to build.

**Steps**

1. **If no clear input is provided, ask what they want to build**

   Use the **AskUserQuestion tool** (open-ended, no preset options) to ask:
   > "What change do you want to work on? Describe what you want to build or fix."

   From their description, derive a kebab-case name (e.g., "add user authentication" -> `add-user-auth`).

   **IMPORTANT**: Do NOT proceed without understanding what the user wants to build.

2. **Create or continue the change**

   If a change with that name already exists:
   - Ask whether to continue the existing change or create a new one
   - Do NOT overwrite or fork silently

   Otherwise create the change directory:
   ```bash
   openspec new change "<name>"
   ```

   This creates a scaffolded change at `openspec/changes/<name>/` with `.openspec.yaml`.

3. **Get the artifact build order**

   ```bash
   openspec status --change "<name>" --json
   ```

   Parse the JSON to get:
   - `applyRequires`: array of artifact IDs needed before implementation
   - `artifacts`: list of all artifacts with their status and dependencies
   - `schemaName`: the schema being used

4. **Create artifacts in sequence until apply-ready**

   Use the **TodoWrite tool** to track progress through the artifacts.

   Loop through artifacts in dependency order (artifacts with no pending dependencies first):

   a. **For each artifact that is `ready` (dependencies satisfied)**:
      - Get instructions:
        ```bash
        openspec instructions <artifact-id> --change "<name>" --json
        ```
      - The instructions JSON includes:
        - `context`: Project background (constraints for you - do NOT include in output)
        - `rules`: Artifact-specific rules (constraints for you - do NOT include in output)
        - `template`: The structure to use for your output file
        - `instruction`: Schema-specific guidance for this artifact type
        - `outputPath`: Where to write the artifact
        - `dependencies`: Completed artifacts to read for context
      - Read any completed dependency files for context
      - Create the artifact file using `template` as the structure
      - Apply `context` and `rules` as constraints - but do NOT copy them into the file
      - Show brief progress: "Created <artifact-id>"

   b. **Continue until all `applyRequires` artifacts are complete**
      - After creating each artifact, re-run:
        ```bash
        openspec status --change "<name>" --json
        ```
      - Check if every artifact ID in `applyRequires` has `status: "done"` in the artifacts array
      - Stop when all `applyRequires` artifacts are done

   c. **If an artifact requires user input** (unclear context):
      - Use the **AskUserQuestion tool** to clarify
      - Then continue with creation

5. **Hand off apply-ready artifacts to `ralplan`**

   When every artifact listed in `applyRequires` has `status: "done"`, prepare a grounded `ralplan` handoff.

   Read these artifacts from the change directory:
   - `proposal.md`
   - `design.md`
   - `tasks.md`
   - any `specs/**/spec.md` files

   Build a concise handoff bundle containing:
   - change name
   - change directory
   - artifact paths
   - a brief summary of the requested change, constraints, design decisions, capability requirements, and implementation slices

   Invoke `$ralplan` in non-interactive consensus mode with the generated OpenSpec artifacts as the authoritative requirements context.

   Tell `ralplan` to treat the OpenSpec change artifacts as the current source of truth in this priority order:
   1. `specs/**/spec.md`
   2. `proposal.md`
   3. `design.md`
   4. `tasks.md`
   5. the original user prompt

   Tell `ralplan` that implementation success is a combined completion contract:
   - the required code changes are implemented
   - normal project verification passes (`test`, `build`, `lint`, or equivalent)
   - the OpenSpec change stays in sync with reality
   - `openspec/changes/<name>/tasks.md` is updated as work is completed

   Tell `ralplan` that the verification path must include an OpenSpec consistency pass using `openspec-verify-change`.

   Treat `openspec-verify-change` as a required alignment check against specs, design, and `tasks.md`, not as a replacement for executable tests.

   The resulting plan should explicitly include:
   - code implementation work
   - verification work
   - OpenSpec task-list maintenance
   - a completion definition that requires code, verification evidence, and the OpenSpec task checklist to agree

   After planning, `ralplan` should emit its normal planning outputs to:
   - `.omx/plans/prd-*.md`
   - `.omx/plans/test-spec-*.md`

6. **Show final status**

   ```bash
   openspec status --change "<name>"
   ```

**Output**

After completing the handoff, summarize:
- Change name and location
- List of artifacts created with brief descriptions
- What's ready: "All apply-ready artifacts created."
- Handoff status: "`ralplan` launched with OpenSpec artifact context."
- Planning outputs expected at:
  - `.omx/plans/prd-*.md`
  - `.omx/plans/test-spec-*.md`

**Artifact Creation Guidelines**

- Follow the `instruction` field from `openspec instructions` for each artifact type
- The schema defines what each artifact should contain - follow it
- Read dependency artifacts for context before creating new ones
- Use `template` as the structure for your output file - fill in its sections
- **IMPORTANT**: `context` and `rules` are constraints for YOU, not content for the file
  - Do NOT copy `<context>`, `<rules>`, `<project_context>` blocks into the artifact
  - These guide what you write, but should never appear in the output

**Guardrails**
- Create ALL artifacts needed for implementation as defined by `applyRequires`
- Always use `openspec status --change "<name>" --json` as the source of truth for readiness
- Do NOT launch `ralplan` before every `applyRequires` artifact is `done`
- Always read dependency artifacts before creating a new one
- Always include any generated `specs/**/spec.md` files in the `ralplan` handoff when they exist
- If context is critically unclear, ask the user - but prefer making reasonable decisions to keep momentum
- If artifacts are contradictory or too thin for safe synthesis, ask a focused clarification question before handoff
- Verify each artifact file exists after writing before proceeding to the next
- Do NOT implement code directly in this skill
- Do NOT treat planning as complete until the handoff to `ralplan` is performed
