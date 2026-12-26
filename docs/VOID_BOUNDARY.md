# Qorx Void publication boundary

Qorx Void is documented in this repository. Its proprietary source and
production internals are not published here.

## Public here

- the Qorx language, compiler, bytecode runtime, schemas, and public CLI source;
- Qorx Void product behavior and operator documentation;
- public command, MCP, integration, and security contracts;
- scoped benchmark summaries and sanitized reproducibility data;
- Qorx package recipes and approved release assets;
- citations, research references, license, governance, and security policy.

## Excluded here

- Qorx Void desktop/service source and private kernel implementation;
- unpublished selection, routing, memory, or grounding algorithms;
- prompt libraries, model transcripts, private datasets, or evaluation material;
- customer systems, provider credentials, signing keys, and account ledgers;
- private deployment topology, build infrastructure, and release procedures;
- any internal binary or archive that has not passed a separate release audit.

The open Qorx source is enough to build and audit the public language and CLI.
It is not the proprietary Qorx Void product implementation.

## Current line

```text
1.0.9
```

The README lists [what is free and what Void adds](../README.md#qorx-void).

Read the [Qorx Void handbook](void/README.md),
[security model](void/security-model.md), and
[release boundary](void/release-boundary.md) for the full public contract.

Qorx source is published under `AGPL-3.0-only` where applicable. The Qorx name,
logos, resolver scheme, and product marks are separate brand assets. Forks must
respect the license and must not imply that they are the Qorx Void service.
