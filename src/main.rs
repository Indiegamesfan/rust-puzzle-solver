use std::env;
use std::fs;
use std::process;

const GRID_SIZE: usize = 11;
const EXIT_POS: (usize, usize) = (10, 10);
const DEFAULT_RLE: &str =
    "L2UL3ULDR2DLD2L3U3RD2LU4RDLUR2URDLDRU2RDL3ULDRU4R2DRDRU3L2DRD3LDRDLUL5URD6R2DLUR3URDR2U2LD3RDR4D";

/// Converts `(row, col)` coordinates on the 11x11 board into a single-bit `u128` mask.
///
/// Bit index is `row * 11 + col` (bits `0..121` of `u128`).
#[inline(always)]
fn bit_idx(r: usize, c: usize) -> u128 {
    1u128 << (r * GRID_SIZE + c)
}

/// Compact game state represented on an 11x11 bitboard.
#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
struct State {
    /// Player position encoded as `row * 11 + col`.
    player: u8,
    /// Bitmask of all 16 rock positions (`1` = rock present).
    rocks: u128,
}

/// Simulates a single orthogonal input (`0=Up, 1=Down, 2=Left, 3=Right`).
///
/// Movement and swapping rules:
/// - Walls (`W`) block both movement and line of sight while any yellow button (`Y`) is uncovered.
/// - Once all 16 yellow buttons are covered by rocks, walls deactivate and can be walked through.
/// - Casts a straight line of sight in the input direction:
///   - If a rock is hit before hitting a wall or board edge, the player teleports to that rock's
///     tile and the rock teleports to the player's previous tile (returns `is_swap = true`).
///   - Otherwise, the player walks 1 tile forward if in bounds and not blocked by an active wall
///     (returns `is_swap = false`).
fn step_forward(
    state: State,
    dir_idx: usize,
    yellow_buttons: u128,
    walls: u128,
) -> Option<(State, bool)> {
    const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let (dr, dc) = DIRS[dir_idx];
    let pr = (state.player as usize) / GRID_SIZE;
    let pc = (state.player as usize) % GRID_SIZE;

    let walls_active = (state.rocks & yellow_buttons) != yellow_buttons;
    let active_walls = if walls_active { walls } else { 0 };

    let mut r = pr as isize + dr;
    let mut c = pc as isize + dc;
    let mut hit_rock: Option<(usize, usize)> = None;

    while r >= 0 && r < GRID_SIZE as isize && c >= 0 && c < GRID_SIZE as isize {
        let ur = r as usize;
        let uc = c as usize;
        let b = bit_idx(ur, uc);
        if (active_walls & b) != 0 {
            break;
        }
        if (state.rocks & b) != 0 {
            hit_rock = Some((ur, uc));
            break;
        }
        r += dr;
        c += dc;
    }

    if let Some((rr, rc)) = hit_rock {
        let mut new_rocks = state.rocks;
        new_rocks &= !bit_idx(rr, rc);
        new_rocks |= bit_idx(pr, pc);
        Some((
            State {
                player: (rr * GRID_SIZE + rc) as u8,
                rocks: new_rocks,
            },
            true,
        ))
    } else {
        let nr = pr as isize + dr;
        let nc = pc as isize + dc;
        if nr >= 0 && nr < GRID_SIZE as isize && nc >= 0 && nc < GRID_SIZE as isize {
            let unr = nr as usize;
            let unc = nc as usize;
            let b = bit_idx(unr, unc);
            if (active_walls & b) == 0 {
                Some((
                    State {
                        player: (unr * GRID_SIZE + unc) as u8,
                        rocks: state.rocks,
                    },
                    false,
                ))
            } else {
                None
            }
        } else {
            None
        }
    }
}

/// Parses a suffix-RLE move string (e.g. `L2U` -> `L, L, U`) into direction indices.
fn parse_suffix_rle(s: &str) -> Result<Vec<usize>, String> {
    let mut moves = Vec::new();
    let chars: Vec<char> = s.trim().chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i].to_ascii_uppercase();
        let dir = match ch {
            'U' => 0,
            'D' => 1,
            'L' => 2,
            'R' => 3,
            _ => return Err(format!("Unexpected character '{}' at index {}", chars[i], i)),
        };
        i += 1;

        let mut count = 0usize;
        while i < chars.len() && chars[i].is_ascii_digit() {
            count = count * 10 + (chars[i] as usize - '0' as usize);
            i += 1;
        }
        let repeat = if count == 0 { 1 } else { count };
        moves.extend(std::iter::repeat(dir).take(repeat));
    }

    Ok(moves)
}

fn parse_grid(contents: &str) -> Vec<Vec<String>> {
    contents
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().split('\t').map(|x| x.trim().to_string()).collect())
        .collect()
}

fn main() {
    let rle = env::args().nth(1).unwrap_or_else(|| DEFAULT_RLE.to_string());
    let moves = match parse_suffix_rle(&rle) {
        Ok(m) => m,
        Err(err) => {
            eprintln!("Failed to parse RLE sequence: {}", err);
            process::exit(1);
        }
    };

    let empty_str = fs::read_to_string("Board Empty.txt").expect("Failed to read Board Empty.txt");
    let true_start_str =
        fs::read_to_string("Board True Start.txt").expect("Failed to read Board True Start.txt");

    let empty_grid = parse_grid(&empty_str);
    let true_start_grid = parse_grid(&true_start_str);

    let mut rocks = 0u128;
    let mut yellow_buttons = 0u128;
    let mut walls = 0u128;
    let mut player_start = (0usize, 0usize);

    for r in 0..GRID_SIZE {
        for c in 0..GRID_SIZE {
            let b = bit_idx(r, c);
            if true_start_grid[r][c] == "R" {
                rocks |= b;
            } else if true_start_grid[r][c] == "P" {
                player_start = (r, c);
            }
            if empty_grid[r][c] == "Y" {
                yellow_buttons |= b;
            } else if empty_grid[r][c] == "W" {
                walls |= b;
            }
        }
    }

    let dir_names = ["Up", "Down", "Left", "Right"];
    let total_buttons = yellow_buttons.count_ones();
    let mut state = State {
        player: (player_start.0 * GRID_SIZE + player_start.1) as u8,
        rocks,
    };
    let mut swaps = 0usize;
    let mut walks = 0usize;

    println!("Verifying RLE ({} steps) against Board True Start.txt", moves.len());
    println!(
        "Start: Player at ({:2}, {:2}) | Buttons: {}/{}\n",
        player_start.0,
        player_start.1,
        (state.rocks & yellow_buttons).count_ones(),
        total_buttons
    );

    for (i, &dir) in moves.iter().enumerate() {
        match step_forward(state, dir, yellow_buttons, walls) {
            Some((next_state, is_swap)) => {
                state = next_state;
                if is_swap {
                    swaps += 1;
                } else {
                    walks += 1;
                }
                let r = (state.player as usize) / GRID_SIZE;
                let c = (state.player as usize) % GRID_SIZE;
                println!(
                    "Step {:3}: {:5} ({}) -> Player at ({:2}, {:2}) [row {:2}, col {:2}] | Buttons: {}/{}",
                    i + 1,
                    dir_names[dir],
                    if is_swap { "SWAP" } else { "Walk" },
                    r,
                    c,
                    r + 1,
                    c + 1,
                    (state.rocks & yellow_buttons).count_ones(),
                    total_buttons
                );
            }
            None => {
                eprintln!(
                    "INVALID move '{}' at step {} from ({}, {}).",
                    dir_names[dir],
                    i + 1,
                    (state.player as usize) / GRID_SIZE,
                    (state.player as usize) % GRID_SIZE
                );
                process::exit(1);
            }
        }
    }

    let final_r = (state.player as usize) / GRID_SIZE;
    let final_c = (state.player as usize) % GRID_SIZE;
    let covered = (state.rocks & yellow_buttons).count_ones();
    let solved = covered == total_buttons && (final_r, final_c) == EXIT_POS;

    println!(
        "\nSummary: {} steps ({} swaps, {} walks) | Buttons: {}/{} | Final position: ({}, {}) | Exit reached: {}",
        moves.len(),
        swaps,
        walks,
        covered,
        total_buttons,
        final_r,
        final_c,
        solved
    );

    if !solved {
        process::exit(1);
    }
}
