use std::fmt;
use std::str::FromStr;

macro_rules! events {
    ($($name:ident $id:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Event {
            $($name),*
        }

        impl Event {
            pub const ALL: &[Event] = &[$(Event::$name),*];

            pub fn id(self) -> &'static str {
                match self {
                    $(Event::$name => $id),*
                }
            }
        }
    };
}

events! {
    Three "333",
    Two "222",
    Four "444",
    Five "555",
    Six "666",
    Seven "777",
    ThreeBlind "333bf",
    ThreeOneHanded "333oh",
    Clock "clock",
    Megaminx "minx",
    Pyraminx "pyram",
    Skewb "skewb",
    Square1 "sq1",
    FourBlind "444bf",
    FiveBlind "555bf",
    FaceTurningOctahedron "fto",
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownEvent(pub String);

impl fmt::Display for UnknownEvent {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "unknown event: {}", self.0)
    }
}

impl std::error::Error for UnknownEvent {}

impl FromStr for Event {
    type Err = UnknownEvent;

    fn from_str(id: &str) -> Result<Self, UnknownEvent> {
        Event::ALL.iter().copied().find(|e| e.id() == id).ok_or_else(|| UnknownEvent(id.to_string()))
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.id())
    }
}
