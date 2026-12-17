# Stage 1 compatibility for Segal 0.1.0

The [independent settings app](../tests/settings) uses CPUI 0.4.1 and
Segal at `9c8fa53`, the merge of [#237](https://github.com/kein5/segal/pull/237).
The [compatibility record](stage1-compatibility.md) gives the results and
reproduction steps. The root Linux and Windows jobs skip this workspace.

The reader passes CPUI types such as `Ui` across the crate boundary, so
both crates must resolve to the same CPUI package. The Git pin keeps the
result reproducible as main advances. A registry install needs its own check.

On 18 December 2026 the project chose CPUI 0.4.0 over waiting for the
[original 0.3.0 draft](https://github.com/kein5/segal/blob/bd3fd4cfe16050f2800ea127241aebf071906ea8/docs/stage1-compatibility.md).
The 20 December run supersedes that pairing. The separate 14-day exception
approved at 19:28 JST covers only `cpui`, `cpui-render` and `cpui-icons`
at 0.4.1.
