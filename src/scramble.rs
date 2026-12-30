use crate::cube::{Cube, Turns, axis, name, undo};
use crate::cube4::{Effort, FourSolver};
use crate::event::Event;
use crate::octahedron::Octahedron;
use crate::random::Random;
use crate::small::Small;
use crate::square1::{self, Square1};
use crate::three::{self, Start, ThreeSolver};
use crate::walk::{big_cube, clock, megaminx};

const RW: usize = 21;
const FW: usize = 24;
const UW: usize = 18;

pub struct Scrambler {
    #[doc(hidden)]
    pub turns: Turns,
    large: bool,
    three: Option<ThreeSolver>,
    four: Option<FourSolver>,
    two: Option<Small>,
    pyraminx: Option<Small>,
    skewb: Option<Small>,
    square1: Option<Square1>,
    octahedron: Option<Octahedron>,
}

pub fn write(path: &[u8]) -> String {
    path.iter().map(|&t| name(t as usize)).collect::<Vec<_>>().join(" ")
}

pub fn backwards(path: &[u8]) -> Vec<u8> {
    path.iter().rev().map(|&t| undo(t as usize) as u8).collect()
}

pub fn same_puzzle(turns: &Turns, a: &Cube, b: &Cube) -> bool {
    turns.rotation.iter().any(|r| a.then(r).looks_like(b))
}

pub struct Orientation([Option<usize>; 2]);

impl Orientation {
    pub const NONE: Self = Self([None, None]);

    pub fn random(rng: &mut impl Random) -> Self {
        let first = [None, Some(RW), Some(RW + 1), Some(RW + 2), Some(FW), Some(FW + 2)][rng.below(6) as usize];
        let second = [None, Some(UW), Some(UW + 1), Some(UW + 2)][rng.below(4) as usize];
        Self([first, second])
    }

    pub fn turns(&self) -> impl Iterator<Item = usize> {
        self.0.into_iter().flatten()
    }

    fn first_axis(&self) -> Option<usize> {
        self.turns().next().map(axis)
    }

    fn write(&self, four: bool) -> String {
        let named = |t: usize| match four {
            true => name(t).replace("Uw", "y").replace("Rw", "x").replace("Fw", "z"),
            false => name(t).to_string(),
        };
        self.turns().map(|t| format!(" {}", named(t))).collect()
    }
}

impl Default for Scrambler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scrambler {
    pub fn new() -> Self {
        Self {
            turns: Turns::new(),
            large: false,
            three: None,
            four: None,
            two: None,
            pyraminx: None,
            skewb: None,
            square1: None,
            octahedron: None,
        }
    }

    pub fn with_large_tables() -> Self {
        Self { large: true, ..Self::new() }
    }

    #[doc(hidden)]
    pub fn reach_three(&mut self, state: &Cube, before: &Orientation) -> Vec<u8> {
        let Self { turns, three, large, .. } = self;
        let three = readied(three, turns, *large);
        let start = [Start { cube: *state, cost: 0 }];
        let path = backwards(&three.solve(turns, &start, 0, before.first_axis()).turns);
        let reached = turns.play(Cube::solved(), &path);
        assert!(reached.corners == state.corners && reached.wings == state.wings);
        path
    }

    #[doc(hidden)]
    pub fn reach_four(&mut self, state: &Cube) -> Vec<u8> {
        let Self { turns, three, four, large, .. } = self;
        let three = readied(three, turns, *large);
        let four = match four {
            None => four.insert(FourSolver::new(turns, Effort::QUICK)),
            Some(four) => {
                four.improve(turns, Effort::FULL);
                four
            }
        };
        let solution = four.solve(turns, three, state);
        let end = turns.play(*state, &solution);
        let frame = turns.rotation.iter().find(|r| r.looks_like(&end)).unwrap();
        let path = turns.hold(frame, &backwards(&solution));
        assert!(same_puzzle(turns, &turns.play(Cube::solved(), &path), state));
        path
    }

    fn cube(&mut self, four: bool, blind: bool, rng: &mut impl Random) -> String {
        loop {
            let orientation = if blind { Orientation::random(rng) } else { Orientation::NONE };
            let state = if four { FourSolver::random_state(rng) } else { ThreeSolver::random_state(rng) };
            if self.turns.near_solved(&state) {
                continue;
            }
            let path = if four { self.reach_four(&state) } else { self.reach_three(&state, &orientation) };
            return write(&path) + &orientation.write(four);
        }
    }

    pub fn scramble(&mut self, event: Event, rng: &mut impl Random) -> String {
        let large = self.large;
        match event {
            Event::Two => self.two.get_or_insert_with(|| Small::two(&self.turns)).scramble(rng),
            Event::Three | Event::ThreeOneHanded => self.cube(false, false, rng),
            Event::ThreeBlind => self.cube(false, true, rng),
            Event::Four => self.cube(true, false, rng),
            Event::FourBlind => self.cube(true, true, rng),
            Event::Five => big_cube(5, 60, &Orientation::NONE, rng),
            Event::FiveBlind => big_cube(5, 60, &Orientation::random(rng), rng),
            Event::Six => big_cube(6, 80, &Orientation::NONE, rng),
            Event::Seven => big_cube(7, 100, &Orientation::NONE, rng),
            Event::Clock => clock(rng),
            Event::Megaminx => megaminx(rng),
            Event::Pyraminx => self.pyraminx.get_or_insert_with(Small::pyraminx).scramble_with_tips(rng),
            Event::Skewb => self.skewb.get_or_insert_with(Small::skewb).scramble(rng),
            Event::Square1 => self
                .square1
                .get_or_insert_with(|| Square1::new(if large { square1::LARGE_NEAR } else { square1::FULL_NEAR }))
                .scramble(rng),
            Event::FaceTurningOctahedron => self.octahedron.get_or_insert_with(Octahedron::new).scramble(rng),
        }
    }
}

fn readied<'a>(three: &'a mut Option<ThreeSolver>, turns: &Turns, large: bool) -> &'a ThreeSolver {
    if let Some(three) = three {
        three.improve(if large { three::LARGE_NEAR } else { three::FULL_NEAR });
    }
    three.get_or_insert_with(|| ThreeSolver::new(turns))
}
