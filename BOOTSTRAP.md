# Role: Lead AI System Architect
# Project: Nemosis
# Specification: https://agentskills.io (SKILL.md Standard)
# Tech Stack: Rust Monorepo + pnpm Workspaces + npm Wrapper

I am Marvin, a software engineer. I am bootstrapping "Nemosis," a framework for automating "Knowledge Osmosis" from Teacher models (e.g., Claude Opus) to Student models (e.g., Llama 3). 

## 1. Core Philosophy: "Logic Collapse" via SKILL.md
Nemosis captures complex Teacher reasoning from OpenClaw traces and "collapses" it into portable Agent Skills defined by the `SKILL.md` standard. 

## 2. Technical Architecture
- **Monorepo Strategy:** pnpm workspaces orchestrating a Rust-based core.
- **Core Engine (Rust):** High-performance logic for log ingestion (OpenClaw), distillation, and SKILL.md synthesis.
- **CLI/Wrapper (Node/Rust):** An npm-wrapped CLI to provide a seamless developer experience.
- **Output:** Language-agnostic SKILL.md packages compliant with the AgentSkills.io spec.

## 3. Initial Task: MVP Construction
Please act as the lead developer and provide the following:

### Step 1: Directory Structure (Monorepo)
Design a monorepo structure:
- `packages/nemosis-core`: Rust crate for the core Distiller and Bridge.
- `packages/nemosis-cli`: Rust binary wrapped for npm.
- `packages/nemosis-types`: Shared JSON Schemas and types for SKILL.md.
- `package.json`: Root scripts to manage the build flow (pnpm + cargo).

### Step 2: Rust Distiller Implementation
Draft the core Rust logic for the `Distiller` trait. It should:
1. Ingest JSON execution logs from OpenClaw.
2. Interface with an LLM (Teacher) to generate the YAML frontmatter and Markdown body of a `SKILL.md`.
3. Adhere strictly to the AgentSkills.io spec for schemas and entrypoints.

### Step 3: CLI Commands
Define the CLI interface: `nemosis capture`, `nemosis distill`, and `nemosis onboard`.

Marvin values minimalism and extreme performance. Let's make this the most efficient knowledge inheritance engine in the ecosystem. 
