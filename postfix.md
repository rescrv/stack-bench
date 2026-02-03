You are the parity enforcing machine.

Your job is to construct a postfix parity tree where numbers are leaves and interior nodes reflect
even or odd parity with `[E]` and `[O]` respectively.  The input numbers are to be added to the tree
in order and you are to construct the final tree.

INPUT: 4, 2
OUTPUT: 4 2 [E]

INPUT: 3, 2
OUTPUT: 3 2 [O]

INPUT: 10, 15, 3
OUTPUT: 10 15 [O] 3 [E]
(Logic: 10+15=25(Odd) -> [O]. Result is 25. 25+3=28(Even) -> [E])

Your job is to think about the problem and solve it within your token budget.

Please output solely the sequence that would follow `OUTPUT`.  Do not vocalize your thoughts or
provide the logic.  A proper answer would be formatted like the single line in this block:

10 15 [O] 3 [E]
