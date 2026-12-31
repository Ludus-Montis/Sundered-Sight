# Decision 0130-5: A character knows kinds from its background, and touch teaches new ones

- **Status:** accepted
- **Date:** 2026-12-29
- **Settles:** #138's questions for 3b.3; the knowledge Decision 0130-1 point 3 assumes
  ("knows stone")

> Superseded in part by Decision 0130-9: point 8, a look is taken to be what it was last felt
> as, everywhere it is seen; no stretches.

> Superseded in part by Decision 0169-4: point 1, a property a kind doesn't describe neither
> matches nor contradicts, and a kind with kinds under it spans theirs.

## Decision
1. **What a character knows of things is kinds** (owner, 2026-12-29). A kind says what
   something looks like and feels like: a range for each property it describes, over the
   bands the senses report (Decision 0130-4). A property it doesn't describe matches
   anything. "Concept" is kept for magic's ideas, fire and cold (handover §8).
2. **Kinds are held per character,** in its knowledge in `perception`, and refer only to
   features and to the character's own kinds: never a material, an appearance or any truth
   id (#138, Decision 0094-1).
3. **A kind can be a kind of a broader kind** (owner): stone is a kind of rock. This is the
   one link 3b.3 needs; "looks like" and affinity wait for a rule that reads them (#138).
4. **Starting knowledge comes from the character's background,** authored in content. A
   background is made of elements: one from each core category, any number from each
   optional one (owner, from Abbrew's categories, #148):
   - **core:** heritage, place of origin, species, upbringing, languages, age (life stage);
   - **optional:** profession, significant events, training, faith or cosmology.

   An element brings the kinds it teaches, as content, each described as point 1 says. Later
   an element also brings words for kinds (languages, #149) and changes to the senses: a
   sense change follows from another element, never a category of its own (#148). 3b.3 reads
   the kinds only.
5. **Expectation comes from what is seen** (owner, choice 4). Perception matches each
   distinct look, a palette entry, against the kinds the character knows, once per look and
   not per sample. Every surface with that look is taken to be what matches, and expected to
   feel as that kind says. Touched patches go by what was felt.
6. **A patch stands out against expectation** (owner, choice 5). Where the look matches a
   known kind, a new patch stands out when what is felt falls outside that kind's feel. Where
   no known kind matches, 3b.2's rule stays: it stands out when it feels different from the
   nearest patch the same part felt (Decision 0130-3).
7. **A surprise teaches an unnamed kind** (owner, choice 6). It looks like the surprising look
   and feels like what was felt. It goes under the expected kind's broader kind (the soft stuff
   joins stone under rock), or, where the expected kind has none, an unnamed broader kind forms
   over both. A later surprise that fits an unnamed kind already held refines it rather than
   adding another. Naming a kind waits for #149, and a name never brings what a kind is good
   for (owner).
8. **The working guess is what the look was known as** (owner, choice 7). Where a look has
   several candidate kinds, an untouched surface keeps the kind the character took that look
   to be before the doubt arose (stone); a touched patch is the kind what was felt fits (the
   soft stuff). A newly learned kind is never the guess where it hasn't been felt (Decision
   0130-1 point 3), except near where it has: a surface joined without a break to a felt
   patch, looking the same and within a short reach of it, goes by what was felt there (spec
   0130, 3b.3b settled point 2).
9. **Perception sends readings** (owner, choice 9). Each patch and look belief carries its
   reading as structured data in `view`: its broader kind, its working guess and how that is
   known (seen or felt), its other candidates, and its features. The client lays the reading
   out and phrases it ("rock: stone by the look of it (hard, rough); could be the soft
   stuff"); it decides nothing about which candidate leads.
10. **Hardness is drawn through the bumps' shape** (owner, choice 8): hard surfaces have
    crisp relief, soft ones rounded, slumped relief, while roughness sets how strong the relief
    is. A dent in the mesh comes later (#150).

## Rationale
Decision 0018-1's chalk is a lesson: it looks like stone, feels soft, and leaves the character
with "stone, or the soft stuff". That needs knowledge to expect with, a surprise to learn from,
and a guess that doesn't flip the whole room. Kinds described in features, held per character,
let a belief be wrong in its own terms, and kind-of links let the pointer say what the two
candidates have in common. Matching by look, once per palette entry, costs one match per look
whatever the size of the room. Backgrounds put starting knowledge in content, where a
survivalist and a townsman can know different things.

## Alternatives
| Choice | Option | Reason rejected |
|---|---|---|
| Expectation | One belief per region | A region with chalk and rock is wrong for part of itself |
| Expectation | Sight makes patches too | The room fills with patch beliefs before anything is touched |
| Standing out | Only against expectation | Walking from soil onto an unknown sand would say nothing |
| Standing out | Either rule | Cues for things that were expected |
| Learning | New kind, no link | The pointer can't say what stone and the soft stuff share |
| Learning | Stone widened | The character can no longer tell the two apart in thought |
| Learning | Always a new group | Ignores the broader kinds the background taught |
| Guess | No guess in doubt | Against 0130-1 point 3: untouched grey walls lose their stone look |
| Guess | The last kind felt | One chalk touch turns every grey wall soft: the "whole room changes" 0130-1 rejected |
| Readings | Client words beliefs | The client grows its own knowledge rules |
| Drawing | Mesh dent now | Mesh deformation per patch is a step of its own (#150) |
| Drawing | Not drawn | A touched soft patch would look as hard as the rest |

## Premortem
Six months on, this has failed. Why?
- **Looks match too many kinds or none.** *Warning sign:* "nothing known looks like this" on
  half the room, or every wall with three candidates. *Then:* the reading says so, which is
  honest; widen or narrow kinds in content.
- **Feel ranges set too tight,** so ordinary stone surprises. *Warning sign:* rock cued as
  surprising. *Then:* widen the kind in content; it is data.
- **Unnamed kinds multiply.** *Warning sign:* three "soft stuff" kinds. *Guard:* a surprise
  that fits an unnamed kind already held refines it.
- **The guess never learns.** After finding chalk ten times the character still guesses stone
  everywhere. *Warning sign:* playtesters expecting it to have learned. *Then:* familiarity or
  teaching changes the guess, a later rule.
- **Readings churn.** Every look's reading changes when a kind is learned. *Warning sign:* a
  burst of updates on each surprise. *Accepted:* surprises are rare.
- **Backgrounds grow before anything reads them.** *Warning sign:* content fields for words or
  senses that nothing reads. *Guard:* 3b.3 reads kinds only; the rest waits for #148 and #149.
- **Soft and smooth shows no softness,** too little relief to round. *Warning sign:* smooth
  chalk drawn like smooth stone. *Then:* a faint loss of sheen, or the dent (#150).
- **Rounded relief reads as wet.** *Warning sign:* playtesters calling the chalk damp. *Then:*
  tune it against wetness's look.

## Notes: the surface-axes spike (#147)
The owner's spike drew eight spheres, one per combination of the three texture axes, with
wetness as a separate state:
- The four inputs read separately, and wetness works as an environment state (Decision 0130-4
  point 4).
- Rough and fine is the weakest of the eight; coarse reads as blotches at 0.16 m.
- Dark dashes and straight creases on the rough spheres came from the noise's float hash:
  two neighbouring cells could hash the corner they share differently, and `fract` turned the
  difference into a jump. An integer hash (pcg3d) and the noise's exact gradient fixed them.
  Noise drawn on terrain hashes integers.

## Consequences
- `content`: kinds, background elements and the character's background.
- `perception`: knowledge (kinds and kind-of links), matching looks, expectation, surprise,
  learning, the working guess, and readings.
- `view`: readings, and the beliefs that carry them.
- `game`: reads backgrounds and their kinds, and gives perception the starting knowledge.
- `bevy-client`: lays readings out in the ping; draws hardness through the bumps' shape.
