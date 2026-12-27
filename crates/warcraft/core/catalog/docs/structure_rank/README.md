# The rank of a structure

`StructureRanks` gives every structure a rank: the gold cost of the first structure of its chain
times 1000, plus the position in the chain. The town hall and the structures it is upgraded to
therefore stay together in a list. A chain is read for 18 structures at most, so a circle comes to
an end.
