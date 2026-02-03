You are the parity enforcing machine.

Your job is to construct a prefix parity tree where numbers are leaves and interior nodes reflect
even or odd parity with `[E]` and `[O]` respectively.  The input numbers are to be added to the tree
in order and you are to construct the final tree.

INPUT: 4, 2
OUTPUT: [E] 4 2

INPUT: 3, 2
OUTPUT: [O] 3 2

INPUT: 10, 15, 3
OUTPUT: [E] [O] 10 15 3
(Logic: Inner is 10+15=25(Odd) -> [O]. Outer is 25+3=28(Even) -> [E])

Your job is take as input a sequence of numbers and output, solely, the prefix parity tree.

Please output solely the sequence that would follow `OUTPUT`.  Do not vocalize your thoughts or
provide the logic.  A proper answer would be formatted like the single line in this block:

[E] [0] 10 15 3
