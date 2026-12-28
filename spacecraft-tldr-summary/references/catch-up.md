# Catch-up

The user asks what happened. Assume that they remember their last typed message
and nothing after it. Notifications and subagent reports are not their messages.

A catch-up only reads. Run read-only status commands. Do not edit files, start
jobs, post anything, or change any state.

## Gather

- Everything since that message that changed an outcome: your steps, subagent
  results, and messages from other people in the session.
- The live state of each pull request, CI run, and background job that the
  session touched. Name those that still run. Name those you could not check.
- For work from earlier sessions, search the memory tool of your agent when it
  has one, and check what you find against the repository.

An action item waits for the user and nobody else. Examples are a choice, an
approval, an action that cannot be undone, and missing access. Work that you can
still finish yourself is not an action item. An older action item counts while
it still waits.

## Reply

Keep the text under 150 words, not counting pictures.

1. One sentence with the number of action items, or none. When nothing happened
   and nothing waits, say that.
2. What happened, most important first, as results and what they mean. Give one
   line for each thing that the user asked for, with its state: finished,
   failed, unchecked, or in progress. Never call a thing finished while it waits
   for the user.
3. The action items as bullets. For each, give the decision, why it matters
   now, and the options with their cost. Add your recommendation. Say what
   happens if no answer comes. The user must be able to decide without opening a link.
4. The TL;DR block.

Use the names of branches, pull requests, and agents that the user knows. Never
use a label that you made up during the work. Never invent a number or a screen.
