---
priority: low
effort: m
status: experiment
next_candidate: false
---

# Expanded prompt quality experiment

## Question

Does generating a longer prompt from a short user prompt improve answer quality
because of added detail, or only because the prompt is longer?

## Experiment idea

- Take a set of short prompts.
- Generate expanded prompts that preserve intent.
- Compare answer quality between original prompts, expanded prompts, and
  length-matched filler/control prompts.
- Score with blind review or a stable rubric before adding product behavior.

## Notes

Keep this as an experiment before wiring automatic prompt expansion into the
composer.
