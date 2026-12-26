# Learning from listening comparisons

**Status.** The [three width and FM sets](serum/texture.md#listening-results) gave eight ties in 18 comparisons. Keep the current optimiser weights. No model has been fitted. The [four-variation player](serum/contrast.md#player) now distinguishes inaudible changes from equally close takes in schema 2.

Distinguish “I cannot hear a difference” from “they sound different but equally close”. The schema 1 tie button pooled these outcomes. Preserve those votes as given. In future, distinguish both from a skipped trial. A pair with an uncertain winner may have too little audible contrast to teach us which feature matters.

Luke's [C♯1 feedback](serum/c-sharp.md) illustrates a useful failure. Moving a spectral peak closer also changed the level contour and all three pitch alternatives lost to the original. A preference for Light at +18 cents also did not transfer to Forward. Keep historical judgments tied to the patch and task.

## What to collect

Ask which of two candidates is closer to a named reference on one named aspect. Keep overall similarity and personal taste separate. Present the same passage, constant gain per take, randomised order, a tie option and a way to leave comparisons unanswered. Avoid forcing a ranking when tired.

The original width and FM set asks about width on two pairs differing only by unison, and about the metallic strike on two pairs differing only by FM. The two diagonal comparisons ask about overall similarity. This checks whether a preferred effect survives adding the other one. It does not establish how much width matters to the overall decision.

The local JSON export includes the audio paths and hashes, gains, reference ID 0, aspect, presented order, selected ID (0 means tie), set and round, distinct loop/filter/source contexts selected during playback and whether labelled mode was opened. Contexts indicate selections, not listening duration. Unanswered pairs are absent. Keep an exported session as one unit. A shuffle in the same sitting does not create an independent listener. Preserve comments about what caused the choice separately.

## Model to try first

Start with a few measurable distances to the reference per aspect. For width try side/mid differences by band and lost mono weight. For the attack try early harmonic level differences and the change from attack to sustain. Include a separate contour error to catch sub cancellation. Standardise features on the candidate pool. Keep their count small.

For a given question, assign each candidate a score equal to the negative weighted sum of its feature errors. Fit the score difference between presented takes with a regularised paired comparison model. A simple likelihood is [Davidson's extension for ties](https://www.tandfonline.com/doi/abs/10.1080/01621459.1970.10481082). With score difference d, normalise three positive weights exp(d/2), nu and exp(−d/2) to give first, tie and second probabilities. Use a fixed or pooled positive tie weight nu until there are enough votes to estimate it. A tie allows two equally bad matches. It says nothing about absolute quality.

Six comparisons give two observations per aspect. First inspect the signs and disagreements. Wait for repeated evidence before fitting several weights. Compare predictions against the fixed optimiser and a simple per-aspect vote count on new patches and sessions withheld together. Track log loss and how many decisions Luke needs to find a keeper. Keep the listening baseline available throughout.

To reduce listening effort, use the offline host to generate many cheap alternatives. Pick a promising challenger where credible models disagree about its advantage over the current keeper. Skip near duplicates and include an occasional reversed repeat. If local preferences have curved optima or interactions, try a small Gaussian process over the relevant controls for this patch. A learned audio embedding is a later option if engineered features fail to generalise.

## Prior work

- [González et al., Preferential Bayesian Optimization](https://proceedings.mlr.press/v70/gonzalez17a.html) treats pairwise comparisons as observations for selecting new trials.
- [The Collaboration between Hearing Aid Users and Artificial Intelligence to Optimize Sound](https://pmc.ncbi.nlm.nih.gov/articles/PMC8463120/) describes a deployed audio setting using a Gaussian process and active A/B selection. Its objective is listener preference, whereas our question is similarity to a reference.
- [Lostanlen et al., Time-Frequency Scattering Accurately Models Auditory Similarities Between Instrumental Playing Techniques](https://arxiv.org/abs/2007.10926) combines time-frequency features with metric learning from human groupings. The material differs from our synth tests.
- [Salimi et al., Evaluating Sound Similarity Metrics for Differentiable, Iterative Sound-Matching](https://arxiv.org/abs/2506.22628) found that loss performance varied by synthesizer. Check transfer rather than assuming a global ranking rule.
