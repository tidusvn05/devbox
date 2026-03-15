# Product Overview

## Product Name

**DevBox** — Unified Environment Connection Manager

## Vision Statement

DevBox is a cross-platform desktop application that provides developers and DevOps engineers with a single, unified interface to manage all environment connections across multiple projects. It eliminates the need to juggle multiple database clients, Redis GUIs, cloud consoles, and terminal windows by organizing everything around the natural mental model: **Project > Environment > Connections**.

## Problem Statement

Modern software projects typically operate across multiple environments (development, staging, production), each with its own set of infrastructure connections — databases, caches, object storage, search engines, and more. Currently, developers must:

1. **Open multiple applications** — one for PostgreSQL, another for Redis, another for MongoDB, another for S3, etc.
2. **Manually configure connections** — re-entering hostnames, ports, credentials for each tool and each environment.
3. **Context-switch constantly** — losing focus when jumping between tools to debug cross-service issues.
4. **Manage credentials insecurely** — storing passwords in plain-text notes, `.env` files shared over Slack, or scattered across multiple password managers.
5. **Repeat setup for every team member** — no standardized way to share connection configurations across a team.

## Solution

DevBox solves these problems by providing:

- **Project-centric organization** — group all connections by project and environment.
- **Intelligent auto-detection** — scan project directories or parse `.env` files to automatically discover and configure connections.
- **Universal connectivity** — support for all major databases, caches, cloud services, and messaging systems from a single application.
- **Secure credential management** — leverage OS-native keychains and encryption to protect sensitive data.
- **Production-ready networking** — built-in SSH tunneling, SOCKS proxy, and connection pooling for real-world infrastructure.
- **Team collaboration** — encrypted import/export for sharing configurations safely.

## Target Users

| Persona | Description | Primary Use Case |
|---------|-------------|-----------------|
| **Full-stack Developer** | Works on 2-5 projects, each with multiple environments | Quick access to all project connections without opening 10+ apps |
| **DevOps / SRE Engineer** | Manages infrastructure across many services | Centralized view of all connections with health monitoring |
| **Tech Lead / Architect** | Oversees multiple projects and teams | Onboard new team members by exporting project connection configs |
| **Freelancer / Consultant** | Juggles many client projects | Organize connections per client, switch context instantly |

## Key Differentiators

| Capability | DevBox | TablePlus | DBeaver | RedisInsight | Cloud Console |
|-----------|--------|-----------|---------|-------------|---------------|
| Multi-service in one app | Yes | DB only | DB only | Redis only | Per-provider |
| Project + Environment grouping | Yes | No | No | No | No |
| Auto-detect from `.env` | Yes | No | No | No | No |
| Clipboard/drag-drop input | Yes | No | No | No | No |
| Encrypted team sharing | Yes | Partial | No | No | N/A |
| SSH tunneling built-in | Yes | Yes | Yes | No | N/A |
| OS keychain integration | Yes | Yes | Partial | No | N/A |
| Cross-platform (macOS + Windows) | Yes | macOS only* | Yes | Yes | Web |

## Platform Support

| Platform | Architecture | Status |
|----------|-------------|--------|
| macOS | Apple Silicon (ARM64) | Supported |
| macOS | Intel (x86_64) | Supported |
| Windows | x86_64 | Supported |
| Linux | x86_64 | Future consideration |
| Linux | ARM64 | Future consideration |
