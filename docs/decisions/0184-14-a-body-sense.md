# Decision 0184-14: The character knows its own body by a body sense

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (settles "the pose in what the client is told", spec 0184, 4.2; takes up
  #84's question of how a character keeps track of its own body)

## Decision
1. **A body sense** (owner, 2027-01-01, choice A): proprioception joins the one list of
   senses (Decision 0169-6). Each tick it observes its creature's own body: the shape of its
   parts and elements (Decision 0184-12) and its pose, every joint's turn. Exact for now; its
   acuity waits for a rule that reads it (a numb limb, a dazed character).
2. **Perception holds it as the character's belief of its own body,** carried on the
   character's own presence belief. The shape goes with the belief; the pose, which changes
   every tick, goes in an update of its own. The simulation writes it each tick into a pose
   it keeps and reuses, allocating nothing; the update to the client carries a copy, one
   small allocation per moving body per frame. A pose has a turn per part, as many as the
   body has, so bodies of any plan fit (#186).
3. **The client draws that belief,** each part and element as a simple shape, in place of the
   capsule marker, and never reads the truth (Decision 0020-1; #53).
4. **Third person is drawn from belief, not from a sight cone** (#85): the camera may look
   wider than the eyes, and shows what the character believes, what is seen drawn as now,
   what is remembered faded, the unseen not at all. Sight's cone (#84) and the camera (#116)
   stay theirs. A numb limb, later, is drawn where it was last felt until sight corrects it.
5. **Other bodies come by sight,** through the same belief, less exactly (slice 5's guard).

## Rationale
The client may learn the world only through the character's senses, and the pose is the
simulation's truth. A sense of one's own body is how a character knows where its limbs are
with its eyes shut, and modelling it keeps one path from truth to screen with no exception
for the player, while letting a numb limb or a dazed mind later show as a belief that is
wrong.

## Alternatives
| Option | Reason rejected |
|---|---|
| B: the host passes the character's own pose straight through | A second path from truth to the frontend, against the rule; other bodies need a sense anyway |
| The client animates the figure from perceived motion | The pose is truth, not presentation (Decision 0184-1 point 5, #53) |

## Premortem
Six months on, this has failed. Why?
- **The pose update costs too much.** *Warning sign:* allocation or update time growing with
  bodies. *Guard:* point 2's reused pose in the simulation; the client's copies measured, and
  a pool for them if they show.
- **A new sense churns the sense code.** *Warning sign:* the body sense touching code all
  over. *Guard:* one entry in `sense-kind` and its own rules (Decision 0169-6).
- **Its accuracy is argued before anything needs it.** *Warning sign:* proprioceptive error
  asked for with no rule reading it. *Guard:* exact until one does (point 1).
- **The drawn figure lags.** *Warning sign:* feet and steps visibly apart. *Guard:* the client
  draws the latest pose, as it draws positions today.

## Consequences
- `sense-kind` gains the body sense; `senses` its rule; `view` the body in a presence belief;
  `api` a pose update; the client draws parts in place of its marker.
- How other senses show on screen (sound as waves, smell as clouds) is proposal #226.
