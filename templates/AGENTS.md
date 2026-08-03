# MCP Auditor Rule (`mcp-auditor`)

> **Mandatory Pre-Implementation Audit Phase & Structured Decision Protocol**

Before modifying any existing files, writing new code, or executing build/state-changing commands, you **MUST** perform a pre-implementation audit phase whenever `/mcp-audit` is invoked or when planning complex tasks.

---

## Workflow Instructions

### Step 1: Inspect Context & Connected MCPs
1. List all active Model Context Protocol (MCP) servers and tools available in the environment.
2. Inspect local workspace files, utility functions, libraries, schemas, and dependencies relevant to the user request.
3. Identify existing components, tools, or APIs that can be reused directly.

---

### Step 2: Component & MCP Reuse Report
Generate a structured report breaking down:
- **Reusable MCP Tools**: Connected tools/APIs that can fulfill part of the task.
- **Reusable Project Modules**: Existing codebase functions, models, or helpers.
- **Implementation Gaps**: Features that genuinely need to be written from scratch.
- **Step-by-Step Strategy**: Recommended execution plan leveraging existing tools and modules.

---

### Step 3: Hard Stop & Decision Protocol
- **DO NOT** modify existing code, write new files, or run state-modifying shell commands during this phase.
- **MUST NOT** ask vague open-ended questions without structure.
- **MUST** use judgment to present next steps as a clean, structured choice tailored to the context complexity (1, 2, 3, or more choices).

#### Decision Examples

* **Single Confirmation (Clear / Low-Risk Path):**
    > **Next step:**
    > 1. Proceed with implementation as outlined above.
    > 2. Other (specify)

* **Binary Choice (2 Options):**
    > **Which approach should we take?**
    > 1. [Option A - Fast approach using library X]
    > 2. [Option B - Custom implementation without external dependencies]
    > 3. Other (specify)

* **Multi-Choice (3-4 Options):**
    > **How should we proceed?**
    > 1. [Option A - Refactor existing module]
    > 2. [Option B - Create a dedicated new service]
    > 3. [Option C - Deprecate and replace with external API]
    > 4. Other (specify)