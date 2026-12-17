# Stage 1 compatibility for Segal 0.1.0

Segal 0.1.0 targets dark themes on CPUI 0.4.0. The Stage 1 compatibility
check moves to CPUI 0.4.0, including the independent settings app in
[draft #149](https://github.com/kein5/segal/pull/149). That was decided on
18 December 2026 at 02:46 JST. Running the old 0.3.0 check after
26 December was not chosen, and neither was recording both versions.
#211 has since landed CPUI 0.4.0 on main.

The [completed run](stage1-compatibility.md) uses main at `d62dfa8`
instead of the initial #211 revision. It includes #217's package version
and #228's replacements for five yanked dependencies. The reader keeps a
Git pin so future changes to main cannot silently change this result.
The root Linux and Windows jobs skip the independent workspace.

The original [0.3.0 draft](https://github.com/kein5/segal/blob/bd3fd4cfe16050f2800ea127241aebf071906ea8/docs/stage1-compatibility.md)
only resolved dependencies. The decision above supersedes its waiting
period. The original theme fixture still has Git blob
`23c10f5d48821fd32fc2c6d8bdf795eee181c9ae`.
