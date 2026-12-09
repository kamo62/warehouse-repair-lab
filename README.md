# Data Warehouse Repair Lab

An offline Rust starter for repairing daily aggregates after source corrections. The before and after TSV files hold the same sale IDs. When one sale changes date and region, the CLI finds both affected days and emits their replacement rows. The January 12 partition stays outside the repair plan.

```sh
cargo test --offline --locked
cargo run --offline --locked -- fixtures/before.tsv fixtures/after.tsv
```

Both TSVs use sale ID, ISO date, region and integer minor units. A missing sale after the change is a deletion. The first output line lists every partition to replace, including an affected day that becomes empty. Remaining lines contain replacement aggregates for those partitions.

The five-node `manifest-excerpt.json` is a hand-written subset to illustrate a future dbt adapter. The next build consumes `manifest.json` schema v12 and reads model IDs and dependencies. Use the independent SQL query in `full-rebuild.sql` to compare the starter against a full aggregation in a local database. [dbt manifest contract](https://docs.getdbt.com/reference/artifacts/manifest-json)

[Offline import contract](docs/IMPORT.md) · [Roadmap](ROADMAP.md) · [MIT licence](LICENSE)
