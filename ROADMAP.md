# Data Warehouse Repair Lab roadmap

Build a dependency-aware incremental recomputation engine. The hard problem is finding the exact set of changed partitions across a graph of models when a batch changes both sales and the effective-dated customer history used to join them. A successful repair must reproduce every row of an independent full rebuild and write only the partitions whose contents differ. If the process stops, the stored results must represent either the complete old revision or the complete repaired revision.

## Working starter

The Rust CLI compares before and after sales TSVs with the region already filled in. It identifies the daily partitions to replace and prints their replacement rows, including the case where a partition becomes empty.

## MVP 1 · Model graph and repair preview

- Execute a configurable acyclic graph of filters, projections, equality joins, effective-dated joins and grouped sums in integer minor units. Each materialised output declares its partition key. Use the dbt v12 manifest for dependencies and retain the compiled SQL and model revision as specified in the [import contract](docs/IMPORT.md).
- Use daily and monthly sales by region as the first demonstration. The monthly model rolls up daily totals, and each sale joins to the customer region effective on the sale date.
- Propagate both the old and new contributions in dependency order. Combine changes when branches meet, then compare final rows before marking a partition as changed. For each changed partition, record the correction, affected sale IDs, join or grouping rule, and old and new contributions.
- Block incremental review if the dependency graph has missing nodes or cycles. If a downstream model uses an unsupported expression such as a rolling window, mark it as requiring a full rebuild and report the dependency.

**Acceptance.** Use the five-sale scenario with three customers over January to March. Backdating customer A’s move to East changes the 31 January sale while its 1 February sale stays in East. Deleting the only sale on 2 February empties that day. The preview identifies 31 January and 2 February in the daily report, and January and February in the monthly report. March is untouched. In a separate case, offsetting corrections change daily rows while the monthly rows stay identical.

## MVP 2 · Transactional repair and verification

- Apply approved replacements across all affected models in one SQLite transaction. Remove old rows when a partition becomes empty and commit the repair receipt with the data.
- Bind the preview to the source and model revisions. Reject a stale preview and return the original receipt when the same correction batch is retried after a successful apply.

**Acceptance.**

- Run at least 200 seeded property-test cases with inserts, deletes, amount changes, moves between dates or customers, backdated region changes, and batches that mix these corrections. Include empty partitions, offsetting changes, and changes that reach a model through multiple parents.
- Independently rebuild the before and after snapshots in SQL for each case. The difference gives the expected set of changed `(model, partition)` pairs. Require an exact match for the preview, the partition write log and every materialised row after apply.
- On the interruption fixture, kill the process between model writes, immediately before commit and after commit but before the receipt is returned. On reopening SQLite, compare every model with the expected complete revision. Retrying must converge on the full-rebuild result with exactly one committed receipt.

## MVP 3 · Browser review

- Show the affected models and partitions, the reason for each change, and any full-rebuild requirements. Let the operator preview, approve, apply and verify the repair offline.

**Acceptance.** Walk through the dated region correction and the emptied partition in the browser. The result shows the verified receipt after a successful repair and a clear rejection when an operator tries to apply a stale preview.

## MVP 4 · Repeatable benchmarks

| Target | Sales | Customers | History | Materialised models |
| --- | ---: | ---: | ---: | ---: |
| Routine generated test | 100,000 | 5,000 | 12 months | 6 |
| Larger benchmark | 1,000,000 | 50,000 | 24 months | 12 |

The larger graph has a dependency path at least six models deep, with branches that rejoin. Generate repeatable batches of 1, 100 and 1,000 corrections, including corrections backdated by up to 12 months. Run both a narrow repair and a batch that affects much of the history.

**Acceptance.** At both scales, compare every output row and the exact affected set against a full SQLite rebuild. The narrow fixture must show fewer partition writes than a full rebuild. Record elapsed time, partitions written and the graph, seed and batch used for both runs. Row counts and graph sizes are benchmark targets.

Allow about 13 hours for the first three MVPs after the starter. The existing estimate is 3 hours for the graph, 5 for row propagation, 3 for applying and checking the repair, and 2 for operator review. Benchmark timing follows the first working repair.
