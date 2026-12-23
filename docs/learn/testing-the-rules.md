# Testing the sorting rules

The rules read a filing's description and decide whether it belongs on the site. To test them, compare their answers with labels made beforehand. Ours are AI-made, except fixtures A and B, which come from the spec.

## Precision and recall

- **Precision:** of what the rules included, how much belongs? Low precision means the rep calls hospitals with nothing to buy.
- **Recall:** of what belongs, how much did the rules include? Low recall means leads silently go missing.

Made-up example. Of 100 labeled filings, 40 belong. The rules include 38, and 35 of those are right.

| | Belongs | Does not belong |
| --- | --- | --- |
| Rules include | 35 | 3 |
| Rules exclude | 5 | 57 |

Precision is 35 / 38 = 92%. Recall is 35 / 40 = 88%. The pass mark is 90% for both, so these rules fail.

Why not just count correct answers? Here 92 of 100 are correct, yet 1 lead in 8 is missing. When most filings do not belong, a rule that includes nothing also scores well on plain accuracy.

## Why the sample is held out and hashed

Someone who has read the test filings writes rules that fit those sentences, even without meaning to. The score then measures memory, not how the rules will do on next month's filings. So the rule writer does not see the sample.

The repo publishes a SHA-256 of the labeled file before the rules are written, and the file itself afterwards. Changing even one label would change the hash, so anyone can check that the labels were not adjusted to fit the results. It is a commitment: it proves the file existed in that form without revealing it. It does not prove that nobody peeked. That rests on process.

In machine learning this is the split between training data and a test set.

## AI as the judge

No person labeled the sample. Two Claude models labeled it separately from a written guide, and a third argued both sides of the hardest cases. This is called **LLM-as-judge**: fast and cheap, with the criteria written down where anyone can dispute them.

The two agreed on every filing (**inter-annotator agreement**). That shows the guide leaves little room for interpretation. It does not show the answers are right: related models can make the same mistake together. So a pass means the rules agree with the guide as Claude reads it. The next step would be a person labeling a random handful and measuring how often they differ.

## Why the score on fixture A proves little

The draft rules were written after reading many of those filings. A high score shows only that the rules still handle the cases they were built for. That is useful as a regression test, which catches a change that breaks something that worked. It says little about unseen filings.

## The trade-off of 100 filings

More filings give a surer score and cost more labeling. With 100, a measured 90% is roughly anywhere from 83% to 94% (95% confidence interval).

It is weaker than that in practice, because each measure uses only part of the sample. If 40 filings belong, recall of 90% is 36 of 40, and the range is about 77% to 96%. So a result just over the pass mark is not clearly different from one just under it. Halving the range takes about four times as many labels.

## What the word list cannot show

The sample is drawn only from filings containing equipment words, so it cannot reveal a lead worded some other way. A separate 30 filings without those words are labeled as a check. Thirty is too few to measure how often that happens: finding none still allows a miss rate of up to about 10%.
