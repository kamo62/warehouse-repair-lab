# Compiled model and changed-row inputs

This integration uses a dbt build artefact and two data snapshots. The loader can run offline with the shipped manifest excerpt and a local database. Preserve the revision of the model graph with each snapshot.

| Input | Required evidence |
| --- | --- |
| `manifest.json` v12 | Read `metadata.dbt_schema_version`. Use `nodes` and `sources` by `unique_id`. Model entries supply the immediate inputs in `depends_on.nodes`. |
| Compiled model SQL | Pin the SQL to the manifest revision and state which dialect is supported. Include one file per model if the manifest export lacks compiled text. |
| Changed rows | Use a stable sale key and keep previous and corrected versions. Deletions have a previous version only. Use typed, exact minor-unit amounts. |
| Target baseline | Store the rows and partition keys produced by the last complete build. Include its source and model revisions. |

[dbt manifest reference](https://docs.getdbt.com/reference/artifacts/manifest-json) · [Manifest v12 schema](https://schemas.getdbt.com/dbt/manifest/v12.json)

The fixture has two source IDs and five model IDs. Resolve edges by full ID and report paths back to input rows. A missing node, cycle or unknown manifest version blocks incremental review. If the graph resolves but SQL contains a rule outside the supported subset, return a full-rebuild requirement for the affected downstream model. Exercise this with a model containing a window frame across days.

The starter TSVs describe the shape of the normalised sales input. In a repair where a sale moves, invalidate both the old and new date. Delete the affected date partitions and insert the recalculated rows in the same transaction, including the empty-partition case. The January 12 rows must survive unchanged. Run `fixtures/full-rebuild.sql` on the final sale rows independently and compare the entire table after repair. Add a case where a changed customer dimension moves several sales without changing their amount or ID.
