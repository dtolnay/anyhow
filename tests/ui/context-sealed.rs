use anyhow::Error;
use std::fmt::Display;

struct Foo;
struct Bar;

impl anyhow::Context<Foo, Bar> for Result<i32, std::num::ParseIntError> {
    fn context<C>(self, _context: C) -> Result<Foo, Error>
    where
        C: Display + Send + Sync + 'static,
    {
        panic!()
    }

    fn with_context<C, F>(self, _f: F) -> Result<Foo, Error>
    where
        C: Display + Send + Sync + 'static,
        F: FnOnce() -> C,
    {
        panic!()
    }
}

fn main() {}
