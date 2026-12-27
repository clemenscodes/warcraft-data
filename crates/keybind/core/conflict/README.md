# keybind_core_conflict

The graph of the conflicts between positions and the plan that resolves them. Two slots on the same
card are neighbors, and two neighbors at the same coordinate collide. `graph::ConflictGraph` contains
the neighbors of a file, `queue::AssignmentQueue` assigns every slot a cell, and `plan::CascadePlan`
is the list of the moves between both.

The crate belongs to the layer of the domain and declares no port. It changes no file: the crate
`keybind_core_modification` applies a plan. Its tests are pure unit tests, run by
`cargo nextest run --profile debug -p keybind_core_conflict`.

## The book

- [The graph](docs/graph/README.md)
  - [The card](docs/graph/card/README.md)
    - [The identity of a card](docs/graph/card/identity/README.md)
    - [The slot of a carrier](docs/graph/card/slot/README.md)
  - [The carriers](docs/graph/carriers/README.md)
  - [The collision](docs/graph/collision/README.md)
  - [The node](docs/graph/node/README.md)
    - [The identity of a node](docs/graph/node/identity/README.md)
- [The plan](docs/plan/README.md)
  - [The planned move](docs/plan/planned_move/README.md)
  - [The reason](docs/plan/reason/README.md)
  - [The report of a plan](docs/plan/report/README.md)
  - [The unresolved slot](docs/plan/unresolved_slot/README.md)
- [The queue](docs/queue/README.md)
  - [The assignment](docs/queue/assignment/README.md)
  - [The cell](docs/queue/cell/README.md)
  - [The fight](docs/queue/fight/README.md)
  - [The gap](docs/queue/gap/README.md)
  - [The group](docs/queue/group/README.md)
    - [The cause](docs/queue/group/cause/README.md)
  - [The report of a queue](docs/queue/report/README.md)
  - [The scope](docs/queue/scope/README.md)
  - [The spill](docs/queue/spill/README.md)
    - [The target of a spill](docs/queue/spill/target/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
