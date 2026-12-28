# The ubiquitous language

| Word | What it means |
|---|---|
| All Slots | The scope of a queue in which every slot competes for its cell. |
| Anchor | The slot that wins a cell, or the slot a group moves into it. |
| Append Move | To make a single move of two moves of a slot, from the source of the former to the target of the next. |
| Assignment | The coordinates of the nodes while a queue assigns them to the cells. |
| Assignment Group | The slots a cell concerns at once: an anchor and the slots that move because of it. |
| Assignment Queue | The groups of an assignment in their order, and the graph they resolve. |
| Best Candidate | The candidate that fills a gap. |
| Candidate | A node that competes for a cell. |
| Card | The slots of a unit in one of its grids, and the module of them. |
| Card Identity | The identity of a card: its unit and the role of its grid. |
| Card Neighbors | The nodes on the same card as a node. |
| Carrier | A unit with a slot on one of its cards. |
| Carrier Card | The card of a carrier, with the nodes on it. |
| Carrier Order | The nodes in the order of the count of their carriers. |
| Carrier Slot | A slot of a carrier with its coordinate. |
| Cascade Plan | The moves that resolve the conflicts of a file, and the slots that remain without a cell. |
| Cause | The cause of a group of an assignment. |
| Cell Fight | The contest of the slots in a cell. |
| Cell Gap | A cell that is empty on the card of a carrier. |
| Cell Role | The role of the grid a cell belongs to. |
| Collision | Two neighbors at the same coordinate. |
| Column Distance | The count of the columns between two cells. |
| Compare Anchors | To compare the importance of two nodes for a cell. |
| Compare Graph Order | To compare two nodes by the order of a graph. |
| Component | Nodes in a cell that edges connect with each other. |
| Compute Neighbors | To compute the neighbors of every node. |
| Compute Target | To compute the slots a spill moves out of a cell. |
| Conflict Graph | The graph of the slots of a file. An edge connects two slots on the same card. |
| Conflict Node | A slot in a role of a grid, with its coordinate and its carriers. |
| Count | A count of elements. |
| Count Edges | To count the edges of a graph. |
| Count Movers | To count the slots that move in the groups of a queue. |
| Counterpart | The slot on the other end of a swap. |
| Degree | The count of the neighbors of a node. |
| Degree Order | The nodes in the order of their degree. |
| Edge | The relation of two slots on the same card. |
| Fight | A contest for a cell, and the module of it. |
| First Index | The lower index of the two nodes of a collision. |
| First Node | The node at the first index of a collision. |
| First Slot | The slot that names a node, the first of its carriers. |
| Format Group | To write a group of a queue as text. |
| Format Move | To write a move of a plan as text. |
| Format Node | To write a node as text. |
| Format Unresolved Node | To write an unresolved node of a queue as text. |
| Format Unresolved Slot | To write an unresolved slot of a plan as text. |
| Gap | The module of the empty cell on a card. |
| Gap Card | A card with a gap at a cell. |
| Gap Carrier | The carrier of a card with a gap. |
| Gap Pull | The move of a slot to the left into a gap. |
| Graph | The nodes of a catalog and the cards that connect them. |
| Grid | A grid of a unit. |
| Grid Cell | A cell of the grids of a role. |
| Group | A group of an assignment, and the module of it. |
| Group Cause | The cause of a group: a fight, a gap or a spill. |
| Has Edge | Whether an edge connects two nodes. |
| Has Free Swap | Whether the slots in a cell are free to swap with a slot that spills. |
| Has Unresolved Slot | Whether the slot of a node is without a cell. |
| Heading | The heading of a part of a report. |
| Importance | The order of two nodes by their claim to a cell. |
| Incumbent | A slot in the cell another slot spills into. |
| Is Candidate | Whether a node competes for a cell in the scope of a queue. |
| Is Gap | Whether a card has a gap at a cell. |
| Is Right Neighbor | Whether a node is to the right of a cell in the same row. |
| Keybind Core Conflict | The crate keybind_core_conflict, the graph of the conflicts between positions and the plan that resolves them. |
| Last Group | The last group that moves a slot. |
| Left Count | The count of the carriers of the left of two nodes. |
| Left Index | The index of the left of two nodes. |
| Left Node | The left of two nodes in a comparison. |
| Left Pin | Whether the left of two nodes has a pinned position. |
| Left Rank | The rank of the left of two nodes. |
| Maybe Next Coordinate | The coordinate after a cell, where there is any. |
| Maybe Node Index | The index of a node in a graph, where the graph contains it. |
| Maybe Pull Index | The index of the node that fills a gap, where there is any. |
| Maybe Resolved Coordinate | The coordinate of a node, where the node is not without a cell. |
| Maybe Target | The cell a slot spills into, where there is any. |
| Move | A move of a slot from a cell to another. |
| Move Reason | The reason of a move: a fight, a spill, a swap or a gap. |
| Mover | A slot that moves out of the cell of an anchor. |
| Neighbor | A node on the other end of an edge. |
| Next Coordinate | The coordinate after a cell. |
| Next Move | The move after another move of the same slot. |
| Next Slot | The slot of a carrier after another in a list. |
| Node | A node of a graph, and the module of it. |
| Node Collision | Two neighbors of a graph at the same coordinate. |
| Node Identity | The identity of a node: its slot and the role of its grid. |
| Node Spill | The spill of a node without a cell. |
| Pending Index | The index of a node a component is yet to contain. |
| Plan | The module of the plan of a cascade. |
| Plan Report | A plan as a text a person reads. |
| Planned Move | A move of a plan with its reason. |
| Pull Node | To move a node into a gap. |
| Queue | The queue of an assignment, and the module of it. |
| Queue Report | A queue as a text a person reads. |
| Queue Scope | The slots that compete for a cell in a queue. |
| Reason | The reason of a move. |
| Relocate Movers | To move the slots that lose a fight to the next cell. |
| Relocated Index | The index of a node a group moves. |
| Relocation | A node with a group that moves it. |
| Remainder | The nodes of a component without the anchor and its movers. |
| Report | The module of a report. |
| Report Index | The index of a node in a report. |
| Report Node Count | The count of the nodes a report lists. |
| Resident | A slot in a cell. |
| Resolve Card Identity | To resolve the card a slot of a carrier belongs to. |
| Resolve Component | To resolve the fights of a component. |
| Resolve Groups | To resolve the fights of a cell into groups. |
| Right Count | The count of the carriers of the right of two nodes. |
| Right Index | The index of the right of two nodes. |
| Right Node | The right of two nodes in a comparison. |
| Right Pin | Whether the right of two nodes has a pinned position. |
| Right Rank | The rank of the right of two nodes. |
| Role Node | A node in the grids of a role. |
| Row Distance | The count of the rows between two cells. |
| Scope | The module of the scope of a queue. |
| Second Index | The higher index of the two nodes of a collision. |
| Second Node | The node at the second index of a collision. |
| Select Collisions | To select the edges of a graph whose nodes collide. |
| Select Gap Carriers | To select the carriers with a gap at a cell. |
| Select Residents | To select the nodes of a grid at a cell. |
| Shared Slots | The scope of a queue in which the slots of several carriers and the pinned slots compete for their cells. |
| Spill | The move of a slot without a cell into another cell, and the module of it. |
| Spill Node | To move a node without a cell into the nearest cell for it. |
| Spill Target | A cell a slot spills into, with the slots in it. |
| Split Components | To split the nodes in a cell into components. |
| Swap | The exchange of the cells of two slots. |
| Swap Node | To exchange the cell of a node with the slots of another cell. |
| Sweep Cell | To resolve a cell while a queue visits every cell in order. |
| Sweep Role | The role of a grid in the order a queue visits the grids. |
| Unresolved Count | The count of the slots without a cell. |
| Unresolved Heading | The heading of the slots without a cell in a report. |
| Unresolved Index | The index of a node without a cell. |
| Unresolved Line | The line of a slot without a cell in a report. |
| Unresolved Node | A node without a cell. |
| Unresolved Slot | A slot a plan leaves in a conflict. |
