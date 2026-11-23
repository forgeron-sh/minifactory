+++
id = "DEC-0003"
title = "The CLI records progress; agents declare each step and the CLI refuses disorder"
status = "accepted"
kind = "architecture"
+++

## Context

An agent that reports its own progress in prose cannot be supervised or resumed reliably.

## Choice

The coder and the fixer declare each step with a CLI command, and the CLI records it as an event:

| Step | Recorded | Refused |
| --- | --- | --- |
| milestone started | the current milestone | a second milestone open at the same time |
| tests written | the hash of the test files at that moment | moving to the implementation without this step |
| implementation done | the hash of the tree | closing without having written the tests |
| milestone done | a dated event | starting the next milestone before this close |
| review item started and done | the item handled | closing a round with an untreated item |

## Consequences

- A human sees which milestone or review item is in progress, and the history of every fix cycle, without asking the agent.
- The hash of the tests is recorded before the code, so the reviewer can see a test modified afterwards to make the code pass. That replaces the legacy frozen tests, at a lower cost and a weaker guarantee.
