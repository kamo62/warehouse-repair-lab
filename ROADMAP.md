# Data Warehouse Repair Lab roadmap

The operator needs to repair yesterday’s sales report after a correction without rebuilding every model. The hard part is proving the affected set. A dimension correction can affect facts that appear unchanged, and a move to a different day can require deleting the old aggregate row entirely. A valid plan must produce the same warehouse rows as a full build.

Plan for about 13 hours after the starter. Allow 3 hours for the graph, 5 hours for row propagation, 3 hours for applying and checking the repair, and 2 hours for review.

1. Load the model graph and compiled SQL for a five-model cut of the fixture. Detect absent dependency records and cycles.
2. Follow original and corrected source rows through filters, projections, equality joins and grouped sums. Exercise a changed dimension row that affects several otherwise unchanged facts.
3. Apply the proposed repair transactionally to local database partitions and compare every output row with a full rebuild. Include changed keys, record deletion and an empty partition.
4. Show affected models and partitions in a review report. For an unsupported expression, expand the rebuild and record the dependency that drove the decision.
