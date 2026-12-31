# Decision 0184-1: The capsule is the seam between movement physics and anatomy

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (settles where 4.1 and 4.2 meet, Decision 0157-1 point 4)

## Decision
1. **4.1 and 4.2 meet at the capsule** (owner, 2026-12-31, choice A). One small contract,
   agreed before either step starts, lets them run in parallel.
2. **The capsule** carries the hips (Decision 0157-2 point 1): its height, radius, step
   height and mass. 4.1 authors it in content, as `room.json5` authors today's `Physique`.
   Once anatomy lands (4.2), the parts give it (#57), and content no longer authors its size.
3. **The capsule's motion** is its state each tick: position, velocity, whether it is on the
   ground, and its facing, a horizontal direction. 4.1 owns all of it: gravity, landing,
   jumping and knock-back move the capsule, and facing turns only towards a move the
   creature intends, never with velocity alone.
4. **4.2 only reads the motion.** Anatomy makes an intended pose relative to the hips from
   it, and never moves the capsule. Until 4.3 the actual pose equals the intended one
   (Decision 0157-2 point 3).
5. **The client is told the pose from 4.2 only.** 4.1 leaves what the client is told
   unchanged: a presence and where it is.
6. **The motion is plain data,** and 4.3 may add to it (contacts from the limbs, Decision
   0157-2's premortem). Mass and velocity are new unit types in `quantities`.

```rust
// game-sim: the contract, in outline; each step's spec section gives the exact API.
pub struct Capsule {
    pub height: WorldDistance,
    pub radius: WorldDistance,
    pub step_height: WorldDistance,
    pub mass: Mass,
}
pub struct Motion {
    pub position: WorldPosition,
    pub velocity: WorldVelocity,
    pub on_ground: bool,
    pub facing: Direction,
}
```

## Rationale
Both steps touch the body's size, the creature's state and what the client is told. Agreeing
those few fields up front keeps Decision 0157-1's parallel plan, and each step's tests stand
on their own side: 4.1's against the capsule's motion, 4.2's against a pose made from a given
motion. Facing belongs to the step that moves the body, and turning only with intent keeps a
knocked-back body from snapping round.

## Alternatives
| Option | Reason rejected |
|---|---|
| Anatomy first, then movement physics | The steps run one after the other (against Decision 0157-1 point 4); falling and the trench wait behind anatomy |
| The pose in the client, from perceived motion (#52) | Against Decision 0157-2 point 3 and #53: the pose decides hits, so it is truth |

## Premortem
Six months on, this has failed. Why?
- **The contract was wrong for 4.3.** Powered limbs needed angular state or feedback from the
  limbs. *Warning sign:* 4.3's tests can't be written against the motion without changing it.
  *Guard:* the motion is plain data, and 4.3 may add to it.
- **Two sources for the body's size.** Content still authors a capsule after 4.2 derives one.
  *Warning sign:* the figure drawn is taller than the capsule that collides. *Guard:* 4.2 is
  done only when content no longer authors the capsule's size.
- **Facing in the wrong step.** 4.2's poses needed a facing that 4.1's movement didn't give,
  standing still or knocked back. *Warning sign:* the figure snaps round when hit from behind.
  *Guard:* facing turns only towards an intended move.

## Consequences
- Spec 0184 lists this under Settled; 4.1's and 4.2's sections give the exact API.
- `Physique`'s height, radius and step height move into the capsule in 4.1.
