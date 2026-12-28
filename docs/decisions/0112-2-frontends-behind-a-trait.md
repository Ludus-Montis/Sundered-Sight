# Decision 0112-2: A frontend is a trait in `api`; `game` is a headless library, and only the binary names the client

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** in part, Decision 0020-1 (`game` as one binary that names both the
  session and `bevy-client`, and `bevy-client` depending only on `api`)

## Decision
1. **`api` gains `Frontend`:** `run(self: Box<Self>, session: Box<dyn Session>) ->
   Result<(), FrontendError>`. It runs the game until the player quits. `FrontendError` wraps
   the frontend's own error (`Box<dyn Error + Send + Sync>`) and returns it as its `source()`:
   `api` can't know any frontend's failures, but a binary can report every cause in the chain
   (the frontend, its graphics backend, the OS). A plain message converts too.
2. **`game` is a headless library:** `play(Box<dyn Frontend>) -> Result<(), GameError>`
   builds the room, the character and the session, then runs the frontend on it. `GameError`
   is `Spawn(SpawnError)` or `Session(WorldError)` if the session can't be built, or
   `Frontend(FrontendError)`. `game` depends
   on headless crates only, and follows Decision 0080's rules.
3. **The binary, `sundered-sight`, is the one place that names a frontend:** `main` passes
   `BevyClient::from_args(std::env::args())` to `game::play`, and maps the result to an exit
   code.
4. **The client depends only on `api`, `view`, `form` and `quantities`,** with Bevy. It owns
   its options: the capture flags are parsed by `BevyClient::from_args`, never by `game`.
5. **The crate-boundary check enforces all of it:** `bevy-client` can't reach the world,
   `game` can't reach a frontend, and only `sundered-sight` depends on both.

## Rationale
The owner wants Bevy-specific code out of `game`. With a trait, `game` is written against
`Frontend` and can't name the client: a separate binary package holds the one line that does,
so the boundary check enforces the separation. It is no longer a convention. With no Bevy in it, `game`
builds and tests in cloud sessions, with a fake frontend that records what it is given. A
`Result` from `run` and `play` replaces the spike's `expect`s on setup, and lets the binary
report a failure.

## Alternatives
| Option | Reason rejected |
|---|---|
| `game` calls `bevy_client::run` directly | The owner wants `game` free of the client; nothing would stop it naming Bevy types |
| The client builds the session from a `game` library | The client would reach the world through it |
| One `apps/game` package with a library and a binary | The library could still name `bevy_client`; building it would build Bevy |
| `run` returns nothing | The binary couldn't tell a failure from quitting |
| An enum of frontend failures in `api` | It would carry Bevy- or Fyrox-specific variants |
| A reason string in `FrontendError` | Keeps only the text: the frontend's error and its chain of causes are lost (owner, 2026-12-28) |
| An associated error type on `Frontend` | `Box<dyn Frontend>` would need one fixed error type, so `game` couldn't take any frontend |

## Premortem
Six months on, this has failed. Why?
- **The trait's shape doesn't suit the second frontend** (one that owns its event loop
  differently, or wants calling each frame). *Accepted:* it is one method in `api`. Changing it
  touches the binaries and the frontends, never the simulation.
- **`Ok(())` can't say how play ended** once there's more than quitting ("save and exit").
  *Then:* `Ok` carries an outcome (#27); the error side stays.
- **Options creep into the trait,** with a frontend's settings passed through `run`.
  *Warning sign:* a frontend-specific parameter on `Frontend`. *Guard:* each frontend
  parses its own options.
- **Errors can't be compared or cloned:** a boxed source has neither. *Accepted:* tests
  match the variant and read the source or the text; nothing in the game compares errors.
- **Code starts matching on an error's text or type** to decide what to do. *Warning sign:*
  a `downcast_ref` or a `to_string().contains(` outside tests. *Then:* the categories that
  decision needs become variants.
- **Some failures panic inside Bevy** (no display, no GPU) and never reach the `Result`.
  *Accepted:* those are Bevy's own; the process still ends with a message.
- **The binary grows logic** and becomes a second place where the game is set up.
  *Warning sign:* `main.rs` past a screen. *Guard:* it constructs a frontend and calls
  `play`, nothing more.
- **`game`'s fake frontend drifts from the real client.** *Guard:* the fake checks only what
  `game` owns, what the session sends; drawing stays the client's tests' concern.

## Consequences
- `api` gains `Frontend` and `FrontendError`; `apps/game` is a headless crate under Decision
  0080's rules; `ci/crate_boundaries.py` gains the three packages and their allow-lists.
- A second frontend is a new package in `frontends/` plus a binary in `apps/`; `game` doesn't
  change.
