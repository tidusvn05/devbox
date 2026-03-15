# DevBox Documentation

DevBox is a cross-platform desktop application for managing developer environment connections (databases, caches, object storage, message queues) organized by Project, Environment, and Connection.

---

## Specifications

Core product and technical specifications.

| # | Document | Description |
|---|----------|-------------|
| 01 | [Product Overview](./01-product-overview.md) | Vision, problem statement, target users, differentiators, platform support |
| 02 | [Functional Requirements](./02-functional-requirements.md) | Features: project/environment/connection management, auto-detection, query execution, networking, security, import/export, UI, settings |
| 03 | [Non-Functional Requirements](./03-non-functional-requirements.md) | Performance, security, reliability, usability, compatibility, maintainability, scalability targets |
| 04 | [Technical Architecture](./04-technical-architecture.md) | Tech stack, system architecture, data model, SQLite schema, driver architecture, security architecture, SSH tunnel design, directory structure |
| 05 | [UI/UX Specification](./05-ui-ux-specification.md) | Design principles, layout, screen flows, interaction patterns, color system, responsive behavior |
| 06 | [Security Specification](./06-security-specification.md) | Threat model, credential storage, encryption standards, network security, application security, audit logging |
| 07 | [Environment Detection Specification](./07-env-detection-specification.md) | Auto-detection pipeline, file discovery, env variable patterns, Docker Compose parsing, framework-specific parsers, confidence scoring |
| 08 | [Import/Export Specification](./08-import-export-specification.md) | Export formats (.devbox, JSON, YAML, .env), import sources, third-party import, conflict resolution, version compatibility |
| 09 | [Build and Distribution](./09-build-and-distribution.md) | Build targets, CI/CD pipeline, code signing, auto-update, data locations, installer details, testing strategy |
| 10 | [Glossary](./10-glossary.md) | Definitions of technical terms used across documentation |

## Developer Documentation

Guides for contributing to and working on DevBox.

| Document | Description |
|----------|-------------|
| [CLAUDE.md](../CLAUDE.md) | Claude Code project instructions -- tech stack, structure, architecture patterns, development commands |
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Contribution guidelines -- setup, code style, commit messages, PR process, testing |
| [SECURITY.md](../SECURITY.md) | Security policy -- vulnerability reporting, security model, scope |

## Planning and Reviews

Implementation planning, architecture reviews, and QA reports.

| Document | Description |
|----------|-------------|
| [Implementation Plan](./implementation-plan.md) | Phased implementation roadmap and milestones |
| [Architecture Review](./review-architecture.md) | Review of overall system architecture |
| [Rust Backend Review](./review-rust-backend.md) | Review of Rust backend implementation |
| [Frontend Review](./review-frontend.md) | Review of Nuxt/Vue frontend implementation |
| [QA Report](./qa-report.md) | Quality assurance findings and test results |
| [Team Requirements](./team-req.md) | Team structure and resource requirements |

## User Persona Evaluations

Evaluations of DevBox from different user perspectives.

| Document | Description |
|----------|-------------|
| [Developer Persona](./eval-developer-persona.md) | Evaluation from a day-to-day developer perspective |
| [DevOps Persona](./eval-devops-persona.md) | Evaluation from a DevOps/infrastructure perspective |
| [Newcomer Persona](./eval-newcomer-persona.md) | Evaluation from a new user/onboarding perspective |

---

## Quick Reference

- **Tech Stack:** Tauri 2.x (Rust) + Nuxt 4 (Vue 3) + TypeScript + SQLite + OS Keychain
- **Platforms:** macOS (ARM64 + Intel), Windows (x86_64), Linux
- **Supported Services:** PostgreSQL, MySQL, SQLite, MongoDB, Redis, Elasticsearch, S3, RabbitMQ, Kafka, NATS, SMTP, Memcached
- **Dev Command:** `bun tauri:dev`
- **Build Command:** `bun tauri:build`
