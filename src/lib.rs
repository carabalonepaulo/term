pub mod bindings;
pub mod error;

use ljr::prelude::*;

use crate::bindings::{Term, buffer::BufferFactory};

#[ljr::module]
fn term(lua: &Lua) -> Option<Term> {
    lua.register("term.buffer", BufferFactory);
    bindings::new().ok()
}
