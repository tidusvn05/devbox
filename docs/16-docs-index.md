# DevBox Documentation Index

A complete index of all documentation files in the `docs/` directory.

---

## Specifications (01-10)

These documents define the product requirements, architecture, and design.

| File | Title | Description |
|------|-------|-------------|
| `01-product-overview.md` | Product Overview | High-level description of DevBox, its purpose, target audience, and value proposition. |
| `02-functional-requirements.md` | Functional Requirements | Complete catalog of features organized by domain: projects, environments, connections, auto-detection, interaction, networking, security, import/export, UI, and settings. |
| `03-non-functional-requirements.md` | Non-Functional Requirements | Performance targets, scalability limits, reliability expectations, and other quality attributes. |
| `04-technical-architecture.md` | Technical Architecture | Technology stack (Tauri v2 + Nuxt 3 + Rust), system layers, data flow, and component architecture. |
| `05-ui-ux-specification.md` | UI/UX Specification | Design principles, application layout, screen flows (welcome, scan results, connection form, query editor, Redis/S3 browsers, command palette, export dialog), interaction patterns, color system, and responsive behavior. |
| `06-security-specification.md` | Security Specification | Threat model, credential storage (OS keychain), encryption algorithms (AES-256-GCM, Argon2id), master password design, audit logging, and production safety features. |
| `07-env-detection-specification.md` | Environment Auto-Detection Specification | File scanning logic, environment variable parsing rules, Docker Compose parsing, framework-specific config detection, confidence scoring, and the detection pipeline. |
| `08-import-export-specification.md` | Import/Export Specification | Export formats (.devbox encrypted, JSON, YAML, .env), encryption details, import parsing, conflict resolution, and compatibility with third-party tools (TablePlus, DBeaver). |
| `09-build-and-distribution.md` | Build & Distribution Specification | Build targets (macOS ARM64/Intel/Universal, Windows MSI/portable, Linux deb/AppImage), CI/CD pipeline, code signing (Apple + Authenticode), auto-update system, installer details, and file associations. |
| `10-glossary.md` | Glossary | Definitions of key terms used throughout the documentation (active connection, environment, project, connection URI, etc.). |

---

## Developer Documentation (11-13)

Guides for developers contributing to the DevBox codebase.

| File | Title | Description |
|------|-------|-------------|
| `implementation-plan.md` | Implementation Plan | Phased development plan with milestones, task breakdown, dependencies, and timeline estimates. |

---

## User Documentation (14)

Guides for end users of DevBox.

| File | Title | Description |
|------|-------|-------------|
| `14-user-guide.md` | User Guide | Complete user-facing documentation covering installation, core concepts, project/connection management, auto-detection, query editor, SSH tunneling, import/export, security, keyboard shortcuts, and settings. |

---

## Deployment (15)

Guides for building, signing, and releasing DevBox.

| File | Title | Description |
|------|-------|-------------|
| `15-deployment-guide.md` | Build & Deployment Guide | Build prerequisites, development and production builds, code signing (macOS and Windows), CI/CD pipeline walkthrough, auto-update system, and release process. |

---

## Reviews and Evaluations

Code reviews, architecture assessments, and persona-based evaluations.

| File | Title | Description |
|------|-------|-------------|
| `review-architecture.md` | Architecture, Configuration & Cross-Cutting Review | Review of the overall system architecture, configuration management, and cross-cutting concerns (error handling, logging, security). |
| `review-frontend.md` | Frontend Code Review Report | Review of the Nuxt 3 / Vue frontend code: components, composables, state management, and UI patterns. |
| `review-rust-backend.md` | Rust Backend Code Review | Review of the Rust/Tauri backend code: connection drivers, security implementation, data layer, and error handling. |
| `eval-developer-persona.md` | Developer Persona Evaluation | Assessment of DevBox from the perspective of a full-stack developer using it daily, covering workflow fit and usability. |
| `eval-devops-persona.md` | DevOps/SRE Persona Evaluation | Assessment of DevBox from the perspective of a DevOps/SRE engineer, covering infrastructure management and operational workflows. |
| `eval-newcomer-persona.md` | Newcomer Persona Evaluation | Assessment of DevBox from the perspective of a first-time user, covering onboarding experience and learnability. |

---

## Planning and QA

Project planning, team structure, and quality assurance reports.

| File | Title | Description |
|------|-------|-------------|
| `qa-report.md` | QA Report | Quality assurance findings, test coverage analysis, and identified issues. |
| `team-req.md` | Team Requirements | Team composition requirements for developing and maintaining DevBox in parallel (5-person team structure). |

---

## This Index

| File | Title | Description |
|------|-------|-------------|
| `16-docs-index.md` | Documentation Index | This file. Master index of all documentation in the `docs/` directory. |
