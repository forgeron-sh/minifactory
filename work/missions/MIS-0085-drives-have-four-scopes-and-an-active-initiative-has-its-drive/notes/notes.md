status: closed
tests commits: 18134e8 (M1) b579864 (M2) 3a0ac72 (M3) a6d9e46 (M4) 8dbddde (M5)
code commits: 0dc0c2b a4e70c2 b8738ab b59d772 fa61ba1 7870c15 (docs)
counts: model 542, cli unit 519, cli integration 842, store 383, all pass; race and store concurrency tests 5 runs in a row
ruling: the existing drive is named by `activate` when one exists; why: the output keeps one shape; if wrong: one line
next: review
