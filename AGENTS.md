# Working on SMILe

Keep the compiler and sampler in `src/`. Keep app decisions in the demos. Both native adapters must use the same Rust frame. Preserve the single-owner rule in [the interface](smile.h) and update [the profile](docs/profile.md) when the format changes.

Use small functions and remove unused options. Keep the core independent of hosted services. Reject unsupported attributes with a useful location. Test the behaviour at the drawing boundary, including a case that would fail with a stale frame. Run `make ci` and repeat the [paired checks](docs/watches.md) for changes that affect a pose.

Use synthetic inputs throughout. Keep real personal data and all derivatives out of the repository, build, fixtures, processing, logs and output, even if encrypted, aggregated or stripped of identifiers. Never add telemetry, analytics, credentials or private assets. Leave releases to the maintainers.
