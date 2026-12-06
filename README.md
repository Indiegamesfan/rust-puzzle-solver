# Sinking Star 11×11 Rock-Swap Puzzle

A Rust verifier and verified solution traces for an 11×11 line-of-sight rock-swapping puzzle from *The Order of the Sinking Star*.

## Puzzle Rules & Board Format

All boards are represented as tab-separated 11×11 grids (`0`-indexed rows `0..10`, columns `0..10`):

- **Orthogonal Inputs:** Only `Up`, `Down`, `Left`, and `Right` inputs are allowed (no diagonals).
- **Line-of-Sight Raycast:** On each input, a ray is cast straight across the board in the chosen direction:
  - **Swap:** If a rock (`R`) is in line of sight before hitting an active wall (`W`) or the board edge, the player immediately swaps places with the nearest rock in that direction (no normal walk step occurs).
  - **Walk:** If no rock is in line of sight, the player walks 1 tile forward if the destination is in bounds and not blocked by an active wall.
- **No Pushing:** Rocks only move by swapping positions with the player.
- **Win Condition:** Cover all 16 yellow buttons (`Y`) with rocks (`R`) to deactivate the walls (`W`), then walk onto the exit (`E`) at `(10, 10)`.

### Tile Legend

| Symbol | Meaning |
| :---: | :--- |
| `B` | Empty floor tile |
| `R` | Rock |
| `P` | Player |
| `Y` | Yellow button (target for rocks) |
| `W` | Wall (blocks movement & line of sight until all `Y` tiles are covered) |
| `E` | Exit tile `(10, 10)` |

## Verified Solutions

| Variant / Constraint | Start Board | Total Steps | Swaps | Walks | Reference |
| :--- | :--- | :---: | :---: | :---: | :--- |
| **Corner-touching optimal** | `Board True Start.txt` | **117** | 51 | **66** | Default RLE in `src/main.rs` |
| **Corner-locked** | `Board True Start.txt` | 189 | **31** | 158 | `solution_true_start.txt` |
| **Alternate start** | `Board Start.txt` | 215 | 38 | 177 | `solution.txt` |

**Optimal 117-step suffix-RLE sequence (`Board True Start.txt`):**

```text
L2UL3ULDR2DLD2L3U3RD2LU4RDLUR2URDLDRU2RDL3ULDRU4R2DRDRU3L2DRD3LDRDLUL5URD6R2DLUR3URDR2U2LD3RDR4D
```

### Swaps vs. Total Steps Trade-off

Locking the four corner rocks (following `hints.txt`) yields fewer swaps (31 vs. 51), but forces long walking detours around the outside of the 5×5 button ring (158 walks, 189 total inputs). Allowing corner swaps lets the player chain swaps directly through perimeter rocks and corners as fast-travel teleports, cutting total inputs by 38% (from 189 down to 117).

## How It Works

- **Bitboard State (`u128`):** The 11×11 grid fits in 121 bits of a single `u128` (`bit = 1 << (row * 11 + col)`), enabling branch-minimal collision checks (`rocks & yellow_buttons == yellow_buttons`) and fast state hashing.
- **Solver Approach:** Earlier solutions were discovered using Best-First Width Search (BFWS) novelty pruning combined with backward endgame analysis from the solved 16-button perimeter. `src/main.rs` provides the standalone step-by-step verifier for suffix-RLE move strings.

## Usage

Requires the Rust toolchain (`cargo`):

```bash
# Verify the default 117-step solution against Board True Start.txt
cargo run --release

# Verify a custom suffix-RLE move string (e.g. L2U = Left, Left, Up)
cargo run --release -- L2UL3U...
```

The verifier prints every step with move type (`Walk` or `SWAP`), player coordinates, and covered button count (`Buttons: X/16`), exiting with status code `0` only if all moves are valid, all 16 yellow buttons are covered, and the player reaches `(10, 10)`.

## Project Structure

- `src/main.rs` — Bitboard simulator and suffix-RLE solution verifier.
- `Cargo.toml`, `Cargo.lock` — Rust package manifest and lockfile.
- `Game.txt` — Puzzle mechanics specification and tile legend.
- `Board Empty.txt` — Base 11×11 floor, yellow button ring, exit walls, and exit tile.
- `Board True Start.txt` — Primary starting configuration (`P` at `(9, 9)`).
- `Board Start.txt` — Alternate starting configuration (`P` at `(8, 2)`).
- `Board Final.txt` — Target solved rock arrangement.
- `hints.txt` — Puzzle notes and corner-locking observations.
- `solution_true_start.txt` — Step-by-step trace of the 189-step (31-swap) corner-locked solution.
- `solution.txt` — Step-by-step trace of the 215-step (38-swap) solution for `Board Start.txt`.
