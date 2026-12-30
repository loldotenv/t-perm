#[doc(hidden)]
pub mod cube;
#[doc(hidden)]
pub mod cube4;
mod event;
#[doc(hidden)]
pub mod near;
#[doc(hidden)]
pub mod octahedron;
mod random;
#[doc(hidden)]
pub mod scramble;
#[doc(hidden)]
pub mod small;
#[doc(hidden)]
pub mod square1;
#[doc(hidden)]
pub mod tables;
#[doc(hidden)]
pub mod three;
mod walk;

pub use event::{Event, UnknownEvent};
#[cfg(not(target_arch = "wasm32"))]
pub use random::System;
pub use random::{Random, Seeded};
pub use scramble::Scrambler;

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;

    use crate::{Event, Random, Scrambler};

    #[link(wasm_import_module = "browser")]
    unsafe extern "C" {
        fn random() -> u32;
    }

    struct Browser;

    impl Random for Browser {
        fn next(&mut self) -> u32 {
            unsafe { random() }
        }
    }

    thread_local! {
        static SCRAMBLER: RefCell<Option<Scrambler>> = const { RefCell::new(None) };
        static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn use_large_tables() {
        SCRAMBLER.set(Some(Scrambler::with_large_tables()));
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn scramble(event: usize) -> usize {
        let text = SCRAMBLER.with_borrow_mut(|s| s.get_or_insert_with(Scrambler::new).scramble(Event::ALL[event], &mut Browser));
        TEXT.with_borrow_mut(|t| {
            *t = text;
            t.len()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn text() -> *const u8 {
        TEXT.with_borrow(|t| t.as_ptr())
    }
}
