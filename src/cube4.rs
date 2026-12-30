use std::collections::HashSet;

use crate::cube::{Cube, FACE_TURNS, Places, TURNS, Turns, compose, inverse, odd, random_corners, wasteful};
use crate::near::{MATCHED, Match, Near, matching};
use crate::random::Random;
use crate::tables::{Size, Slide, UNSEEN, choose, distances, rank_subset, subsets};
use crate::three::ThreeSolver;

const SIDE: usize = 1;
const SIDE_DEPTH: u8 = 5;
const FRONT: usize = 2;
const HALF: usize = 1;
const RIGHT_WIDE: usize = 7;
const SPLITS: usize = 23;
const PAIRINGS: usize = 17;
const SPLIT_TURNS: [usize; SPLITS] = turns_of(false);
pub const PAIRING_TURNS: [usize; PAIRINGS] = turns_of(true);
pub const FIRST_WIDE: usize = 14;
const PAIRS: usize = 276;
const SIDES: usize = 70;
const CENTERS: usize = 2 * SIDES * SIDES * SIDES;

const fn allowed(turn: usize, pairing: bool) -> bool {
    let (side, half) = (turn / 3, turn % 3 == HALF);
    half || match pairing {
        true => side < 6 && side % 3 != FRONT,
        false => side < 6 || side == RIGHT_WIDE,
    }
}

const fn turns_of<const N: usize>(pairing: bool) -> [usize; N] {
    let mut turns = [0; N];
    let (mut turn, mut found) = (0, 0);
    while turn < TURNS {
        if allowed(turn, pairing) {
            turns[found] = turn;
            found += 1;
        }
        turn += 1;
    }
    assert!(found == N);
    turns
}

const FIRST_NEAR: Size = Size { depth: 8, bits: 19 };
const FULL_NEAR: Size = Size { depth: 9, bits: 21 };
const FIRST_PATHS: usize = 60;
const ROOTS: usize = 100;
const LAST_BUDGET: usize = 3_000;

pub struct FourSolver {
    slides: Vec<Slide>,
    low: Vec<u32>,
    high: Vec<u32>,
    side: Vec<u8>,
    split: Vec<u8>,
    split_near: Vec<[u32; 2]>,
    split_turns: Vec<[u16; SPLITS]>,
    split_index: Vec<u16>,
    side_turns: [[[u8; PAIRINGS]; SIDES]; 3],
    centers: Vec<u8>,
    split_pairs: Vec<[u16; SPLITS]>,
    apart: Vec<u8>,
    apart_turns: Vec<u32>,
    split_after: Vec<u32>,
    ways: Vec<Cube>,
    near: Near,
}

type Pairs = [u16; 12];

fn spare(left: u8) -> u8 {
    match left {
        0..8 => 0,
        8 => 1,
        _ => 2,
    }
}

struct Head {
    seen: Cube,
    split: usize,
    pairs: Pairs,
    path: Vec<u8>,
    least: usize,
}

struct Root {
    cube: Cube,
    path: Vec<u8>,
    spin: usize,
    at: Match,
    centers: usize,
    least: usize,
}

struct Split<'a> {
    solver: &'a FourSolver,
    path: Vec<u8>,
    found: Vec<(Vec<u8>, usize)>,
}

fn pair_id(a: u8, b: u8) -> usize {
    let (a, b) = (a.min(b) as usize, a.max(b) as usize);
    b * (b - 1) / 2 + a
}

fn mask(centers: &Places, wanted: impl Fn(usize) -> bool) -> u32 {
    (0..24).filter(|&i| wanted(centers[i] as usize / 4)).map(|i| 1 << i).sum()
}

fn side_rank(mask: u32) -> usize {
    rank_subset(mask, 8)
}

fn side_mask(centers: &Places, axis: usize) -> u32 {
    (0..8).filter(|&i| centers[4 * axis + i % 4 + i / 4 * 12] as usize / 4 == axis).map(|i| 1 << i).sum()
}

fn center_id(sides: [usize; 3], odd: usize) -> usize {
    ((sides[0] * SIDES + sides[1]) * SIDES + sides[2]) * 2 + odd
}

fn center_sides(id: usize) -> [usize; 3] {
    [id / 2 / SIDES / SIDES, id / 2 / SIDES % SIDES, id / 2 % SIDES]
}

fn pair_moves<const T: usize>(turns: &Turns, list: [usize; T]) -> Vec<[u16; T]> {
    let to = list.map(|t| inverse(&turns.turn[t].wings));
    let mut out = vec![[0; T]; PAIRS];
    for b in 1..24u8 {
        for a in 0..b {
            out[pair_id(a, b)] = to.map(|to| pair_id(to[a as usize], to[b as usize]) as u16);
        }
    }
    out
}

fn pairs_of(wings: &Places) -> Pairs {
    let at = inverse(wings);
    std::array::from_fn(|e| pair_id(at[2 * e], at[2 * e + 1]) as u16)
}

impl Split<'_> {
    fn search(&mut self, centers: usize, pairs: &Pairs, left: usize) {
        let s = self.solver;
        if left == 0 {
            let spins = pairs.iter().fold(7, |all, &p| all & s.apart[p as usize]);
            for spin in (0..3).filter(|k| spins >> k & 1 == 1) {
                self.found.push((self.path.clone(), spin));
            }
            return;
        }
        let spare = left - s.split[centers] as usize;
        let mut turns = s.split_near[centers].get(spare).copied().unwrap_or((1 << SPLITS) - 1);
        if let Some(&last) = self.path.last() {
            turns &= s.split_after[last as usize];
        }
        if left == 1 {
            for &p in pairs {
                turns &= s.apart_turns[p as usize];
                if turns == 0 {
                    return;
                }
            }
        }
        while turns != 0 {
            let i = turns.trailing_zeros() as usize;
            turns &= turns - 1;
            self.path.push(SPLIT_TURNS[i] as u8);
            self.search(s.split_turns[centers][i] as usize, &pairs.map(|p| s.split_pairs[p as usize][i]), left - 1);
            self.path.pop();
        }
    }
}

impl FourSolver {
    pub fn new(turns: &Turns) -> Self {
        let slides = turns
            .turn
            .iter()
            .map(|t| {
                let to = inverse(&t.centers);
                Slide::new(|from| to[from] as usize)
            })
            .collect();
        let low = (0..4096).map(|m| rank_subset(m, 12) as u32).collect();
        let high = (0..4096u32)
            .map(|m| {
                let mut k = 8usize.saturating_sub(m.count_ones() as usize);
                (0..12)
                    .filter(|i| m >> i & 1 == 1)
                    .map(|i| {
                        k += 1;
                        choose(12 + i, k) as u32
                    })
                    .sum()
            })
            .collect();

        let subsets8 = subsets(8, 4);
        let mut side_turns = [[[0; PAIRINGS]; SIDES]; 3];
        for (axis, table) in side_turns.iter_mut().enumerate() {
            for (s, row) in table.iter_mut().enumerate() {
                let bits = subsets8[s];
                let centers: Places = std::array::from_fn(|i| {
                    let face = i / 4;
                    let bit = i % 4 + face / 3 * 4;
                    let near = face % 3 != axis || bits >> bit & 1 == 1;
                    (4 * (face % 3 + if near { 0 } else { 3 })) as u8
                });
                for (i, &t) in PAIRING_TURNS.iter().enumerate() {
                    let seen = compose(&centers, &turns.turn[t].centers);
                    row[i] = side_rank(side_mask(&seen, axis)) as u8;
                }
            }
        }
        let (near, far) = (side_rank(0x0F), side_rank(0xF0));
        let goals = [[near, near, near], [near, far, far], [far, near, far], [far, far, near]].map(|sides| center_id(sides, 0));
        let centers = distances(CENTERS, &goals, UNSEEN - 1, |id, see| {
            let s = center_sides(id);
            for i in 0..PAIRINGS {
                see(center_id(std::array::from_fn(|a| side_turns[a][s[a]][i] as usize), id & 1 ^ (i >= FIRST_WIDE) as usize));
            }
        });

        let split_pairs = pair_moves(turns, SPLIT_TURNS);
        let mut apart = vec![0; PAIRS];
        for (k, spin) in turns.spin.iter().enumerate() {
            let to = inverse(&spin.wings);
            for b in 1..24 {
                for a in 0..b {
                    apart[pair_id(a, b)] |= ((to[a as usize] ^ to[b as usize]) & 1) << k;
                }
            }
        }
        let axes = |r: &Cube| -> [u8; 3] { std::array::from_fn(|a| r.centers[4 * a] / 4 % 3) };
        let mut ways: Vec<Cube> = Vec::new();
        for r in &turns.rotation {
            if ways.iter().all(|w| axes(w) != axes(r)) {
                ways.push(*r);
            }
        }
        let mut solver = Self {
            slides,
            low,
            high,
            side: Vec::new(),
            split: Vec::new(),
            split_near: Vec::new(),
            split_turns: Vec::new(),
            split_index: Vec::new(),
            side_turns,
            centers,
            apart_turns: split_pairs
                .iter()
                .map(|to| (0..SPLITS).filter(|&i| apart[to[i] as usize] != 0).map(|i| 1 << i).sum())
                .collect(),
            split_after: (0..TURNS)
                .map(|last| (0..SPLITS).filter(|&i| !wasteful(last, SPLIT_TURNS[i])).map(|i| 1 << i).sum())
                .collect(),
            split_pairs,
            apart,
            ways,
            near: Near::new(turns, &PAIRING_TURNS, FIRST_WIDE, FIRST_NEAR),
        };
        solver.fill_side();
        solver.fill_split();
        solver
    }

    pub fn improve(&mut self, turns: &Turns) {
        if self.near.slots.depth < FULL_NEAR.depth {
            self.near = Near::new(turns, &PAIRING_TURNS, FIRST_WIDE, FULL_NEAR);
        }
    }

    fn side_id(&self, mask: u32) -> usize {
        (self.low[(mask & 4095) as usize] + self.high[(mask >> 12) as usize]) as usize
    }

    fn fill_side(&mut self) {
        let goal = mask(&Cube::solved().centers, |c| c % 3 == SIDE);
        let mut dist = vec![UNSEEN; choose(24, 8)];
        dist[self.side_id(goal)] = 0;
        let mut edge = vec![goal];
        for depth in 1..=SIDE_DEPTH {
            let mut next = Vec::new();
            for &from in &edge {
                for face in 0..9 {
                    let mut to = from;
                    for _ in 0..3 {
                        to = self.slides[3 * face].moved(to);
                        let id = self.side_id(to);
                        if dist[id] == UNSEEN {
                            dist[id] = depth;
                            next.push(to);
                        }
                    }
                }
            }
            edge = next;
        }
        for d in dist.iter_mut().filter(|d| **d == UNSEEN) {
            *d = SIDE_DEPTH + 1;
        }
        self.side = dist;
    }

    fn split_id(&self, mask: u32, odd: bool) -> usize {
        let squeezed = mask & 15 | mask >> 4 & 0xFF0 | mask >> 8 & 0xF000;
        self.split_index[squeezed as usize] as usize * 2 + odd as usize
    }

    fn fill_split(&mut self) {
        let choices = subsets(16, 8);
        self.split_index = vec![0; 1 << 16];
        for (i, &c) in choices.iter().enumerate() {
            self.split_index[c as usize] = i as u16;
        }
        let spread = |c: u32| c & 15 | (c & 0xFF0) << 4 | (c & 0xF000) << 8;
        self.split_turns = (0..2 * choices.len())
            .map(|id| {
                SPLIT_TURNS.map(|t| {
                    let quarter = t >= FACE_TURNS && t % 3 != 1;
                    self.split_id(self.slides[t].moved(spread(choices[id / 2])), (id % 2 == 1) ^ quarter) as u16
                })
            })
            .collect();
        let goal = self.split_id(mask(&Cube::solved().centers, |c| c % 3 == 0), false);
        self.split = distances(self.split_turns.len(), &[goal], UNSEEN - 1, |id, see| {
            for &to in &self.split_turns[id] {
                see(to as usize);
            }
        });
        self.split_near = (0..self.split.len())
            .map(|id| {
                let to = |further: i32| {
                    let near = |&(_, &to): &(usize, &u16)| self.split[to as usize] as i32 <= self.split[id] as i32 + further;
                    self.split_turns[id].iter().enumerate().filter(near).map(|(i, _)| 1 << i).sum()
                };
                [to(-1), to(0)]
            })
            .collect();
    }

    fn turned_centers(&self, centers: usize, turn: usize) -> usize {
        let s = center_sides(centers);
        center_id(std::array::from_fn(|a| self.side_turns[a][s[a]][turn] as usize), centers & 1 ^ (turn >= FIRST_WIDE) as usize)
    }

    fn sides(&self, centers: u32, left: usize, path: &mut Vec<u8>, out: &mut Vec<Vec<u8>>) {
        if left == 0 {
            out.push(path.clone());
            return;
        }
        for t in 0..TURNS {
            if out.len() >= FIRST_PATHS || path.last().is_some_and(|&b| wasteful(b as usize, t)) {
                continue;
            }
            let to = self.slides[t].moved(centers);
            if self.side[self.side_id(to)] as usize >= left {
                continue;
            }
            path.push(t as u8);
            self.sides(to, left - 1, path, out);
            path.pop();
        }
    }

    fn roots(&self, turns: &Turns, cube: &Cube) -> Vec<Root> {
        let mut heads = Vec::new();
        for way in &self.ways {
            let seen = cube.relabelled(way);
            let side = mask(&seen.centers, |c| c % 3 == SIDE);
            let mut paths = Vec::new();
            for left in self.side[self.side_id(side)] as usize.. {
                self.sides(side, left, &mut Vec::new(), &mut paths);
                if paths.len() >= FIRST_PATHS {
                    break;
                }
            }
            heads.extend(paths.into_iter().map(|path| {
                let now = turns.play(seen, &path);
                let split = self.split_id(mask(&now.centers, |c| c % 3 == 0), odd(&now.wings));
                Head { seen, split, pairs: pairs_of(&now.wings), least: path.len() + self.split[split] as usize, path }
            }));
        }
        let mut out = Vec::new();
        let mut known = HashSet::new();
        for total in heads.iter().map(|h| h.least).min().unwrap().. {
            for head in heads.iter().filter(|h| h.least <= total) {
                let mut split = Split { solver: self, path: head.path.clone(), found: Vec::new() };
                split.search(head.split, &head.pairs, total - head.path.len());
                for (path, spin) in split.found {
                    let cube = turns.spin(&turns.play(head.seen, &path), spin);
                    let half = |k| -> [u8; 12] { std::array::from_fn(|e| cube.wings[2 * e + k] / 2) };
                    if odd(&half(0)) == odd(&half(1)) {
                        let (at, centers) = (matching(&cube.wings), self.centers_of(&cube));
                        if self.centers[centers] != UNSEEN && known.insert((at, centers)) {
                            let least = path.len() + self.near.left(&at, centers & 1 == 1).max(self.centers[centers]) as usize;
                            out.push(Root { cube, path, spin, at, centers, least });
                        }
                    }
                }
                if out.len() >= ROOTS {
                    return out;
                }
            }
        }
        unreachable!()
    }

    fn centers_of(&self, cube: &Cube) -> usize {
        let first: [u8; 12] = std::array::from_fn(|e| cube.wings[2 * e] / 2);
        center_id(
            std::array::from_fn(|a| side_rank(side_mask(&cube.centers, a))),
            (odd(&first) ^ odd(&cube.corner_pieces())) as usize,
        )
    }

    fn tail(&self, at: &Match, centers: usize, last: usize, left: u8, path: &mut Vec<u8>) -> bool {
        if left == 0 {
            return *at == MATCHED;
        }
        let left = left - 1;
        let mut names = [0; PAIRINGS];
        let mut nexts = [0; PAIRINGS];
        let mut open = 0u32;
        let probing = left <= self.near.slots.depth;
        for i in 0..PAIRINGS {
            if last < TURNS && wasteful(last, PAIRING_TURNS[i]) {
                continue;
            }
            let next = self.turned_centers(centers, i);
            if self.centers[next] > left - spare(left) {
                continue;
            }
            nexts[i] = next;
            open |= 1 << i;
        }
        if probing {
            let mut all = open;
            while all != 0 {
                let i = all.trailing_zeros() as usize;
                all &= all - 1;
                names[i] = self.near.name(&self.near.turned(at, i), nexts[i] & 1 == 1);
            }
            let mut all = open;
            let mut some = 0;
            while all != 0 {
                let i = all.trailing_zeros() as usize;
                all &= all - 1;
                some |= ((self.near.slots.first(names[i]) != 0) as u32) << i;
            }
            open = some;
        }
        while open != 0 {
            let i = open.trailing_zeros() as usize;
            open &= open - 1;
            if probing && self.near.slots.find(names[i]).is_none_or(|d| d > left) {
                continue;
            }
            let turn = PAIRING_TURNS[i];
            path.push(turn as u8);
            if self.tail(&self.near.turned(at, i), nexts[i], turn, left, path) {
                return true;
            }
            path.pop();
        }
        false
    }

    fn reduce(&self, turns: &Turns, cube: &Cube) -> (Root, Vec<u8>) {
        let mut roots = self.roots(turns, cube);
        roots.sort_by_key(|r| std::cmp::Reverse(r.path.len()));
        let mut tail = Vec::new();
        for total in roots.iter().map(|r| r.least).min().unwrap().. {
            let reduced =
                |r: &Root| r.least <= total && self.tail(&r.at, r.centers, TURNS, (total - r.path.len()) as u8, &mut tail);
            if let Some(i) = roots.iter().position(reduced) {
                return (roots.swap_remove(i), tail);
            }
        }
        unreachable!()
    }

    pub fn solve(&self, turns: &Turns, three: &ThreeSolver, cube: &Cube) -> Vec<u8> {
        let (Root { cube, path: mut head, spin, .. }, mut tail) = self.reduce(turns, cube);
        let reduced = turns.play(cube, &tail);
        let held = |c: &Cube| (0..24).all(|i| c.centers[i] as usize / 4 == i / 4);
        let flat = turns.rotation.iter().map(|r| reduced.relabelled(r)).find(held).unwrap();
        tail.extend(three.solve(turns, &flat, LAST_BUDGET, None));
        head.extend(turns.unspin(&tail, spin));
        head
    }

    pub fn random_state(rng: &mut impl Random) -> Cube {
        let mut wings = std::array::from_fn(|i| i as u8);
        let mut centers = wings;
        rng.shuffle(&mut wings);
        rng.shuffle(&mut centers);
        Cube { corners: random_corners(rng), wings, centers }
    }
}
