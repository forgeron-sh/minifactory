+++
id = "DEC-0008"
title = "The author chooses the model; a configuration maps difficulty to a model"
status = "accepted"
amended_by = ["DEC-0119"]
kind = "process"
+++

## Context

The legacy method scored a mission on a grid and routed it to a model class, with a separate scorer role and a calibration. For a human-supervised mini-factory this is too much machinery.

## Choice

The author writes the difficulty and the model in the mission, like any other field. A configuration maps each difficulty level to a model (Sonnet or Opus, for now). There is no scorer, no automatic routing and no calibration.

## Consequences

Choosing a model is a human decision made at validation. Whether a different model family should review the work is not a requirement.
