# Halvorsen attractor

The homepage displays four trajectories of the [Halvorsen system](https://el3ssar.github.io/TSDynamics/systems/ode/chaotic-attractors/Halvorsen/).

## Generation and playback

The C generator uses fourth order Runge–Kutta with step `0.001`, discarding
30 simulation time units for each perturbed seed. It prepares 24 time units
at sample interval `0.01`, plus exact terminal states. The browser continues
from these states using the same equations and integration step. Projection
matrices are stored in the generated data so both implementations share
identical views. Each view fits its paths with room for continued motion.

Playback starts at 1.8 simulation units per second. The slowdown clock
pauses while the panel is off screen, the tab is hidden, or reduced motion
is enabled. Reduced motion and disabled JavaScript display static SVGs.

Each drawing deposits completed segments onto an offscreen canvas with the same
pixel dimensions as its display canvas. Resizing rescales the existing ink once
and preserves playback progress. Both canvases track pixel density. Continued
simulation retains only current states and a fractional segment, so memory use
remains bounded.

## Regenerate

From the repository root:

```sh
cc -std=c11 -O2 -Wall -Wextra -Werror simulations/attractors/attractors.c -lm -o /tmp/site-attractors
/tmp/site-attractors --check
/tmp/site-attractors --generate assets/graphics
cargo run --release --manifest-path ssg/Cargo.toml
```

The normal site build uses the checked-in binary and SVGs. `--check` verifies
short-time step refinement, nondegenerate projections, bounded motion, and
viewport coverage for an additional 200 simulation units per trajectory.

`assets/js/attractors.js` controls the shared slowdown through `fastSeconds`,
`decaySeconds`, and `trickleRatio`. The C `models` table controls the view,
seed, and initial playback rate of each attractor.

## Binary layout

All values are little-endian. `ATP1` is followed by uint32 system count,
trajectory count, and sample count, then float32 sample and integration steps.
Each system has uint32 model ID, float32 playback rate, six float64 projection
coefficients, three float64 fit values (scale, center x, center y), flattened
float32 projected `(x,y)` samples, and float64 terminal `(x,y,z)` states.
