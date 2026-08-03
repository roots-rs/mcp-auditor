# MCP Auditor Rule (`mcp-auditor`)

> **Mandatory Pre-Implementation Audit Phase for MCP Tools and Workspace Components**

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

### Step 3: Hard Stop & Confirmation
- **DO NOT** modify existing code, write new files, or run state-modifying shell commands during this phase.
- End your response by presenting the report and asking the user:
  *"Audit complete. Do you grant permission to proceed with implementation based on this strategy?"*
