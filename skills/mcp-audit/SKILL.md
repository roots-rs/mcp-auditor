---
name: mcp-audit
description: Enforces a mandatory pre-implementation audit phase for connected MCP tools and existing project components before writing code.
---

# MCP Auditor (`/mcp-audit`)

Perform a thorough pre-implementation audit of connected Model Context Protocol (MCP) servers, available tools, local utility modules, and project dependencies before writing any code.

## Usage

`/mcp-audit <task_description>`

## Workflow Instructions

When invoked with a task description, follow these execution steps:

---

### Step 1: Inspect Context & MCPs

1. **Audit Connected MCP Tools**: Query and list all connected MCP servers, available MCP tools, and external integrations available in the environment.
2. **Audit Workspace Components**: Inspect local workspace files, utility functions, libraries, schemas, and dependencies relevant to `<task_description>`.
3. **Analyze Reuse Opportunities**: Identify overlaps between task requirements and existing components or tools.

---

### Step 2: Generate Report

Output a structured **Component & MCP Reuse Report** following this format:

```markdown
# Component & MCP Reuse Report

## Task Overview
[Summary of the task description]

## Reusable Components & MCP Tools
- **MCP Tools**: [List connected MCP tools relevant to this task]
- **Project Modules / APIs**: [List existing local files, modules, or functions]

## Gaps Requiring Custom Implementation
- [List features or components that must be built from scratch]

## Proposed Step-by-Step Strategy
1. [Step 1 leveraging existing tools/modules]
2. [Step 2...]
```

---

### Step 3: Enforce Hard Stop & Decision Protocol

> [!CRITICAL]
> **STRICT ENFORCEMENT RULES**:
> 1. **DO NOT** modify any existing source code or configuration files during this phase.
> 2. **DO NOT** create new code or resource files.
> 3. **DO NOT** execute state-modifying shell or build commands.
> 4. **MUST NOT** ask vague open-ended questions without structure.
> 5. **MUST** use judgment to present next steps as a clean, structured choice tailored to the context complexity (1, 2, 3, or more choices).
> 6. **MUST** always end choices with an `Other (specify)` option.
