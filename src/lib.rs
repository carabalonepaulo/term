pub mod bindings;
pub mod error;

use ljr::prelude::*;

use crate::bindings::Term;

#[ljr::module]
fn term(_lua: &Lua) -> Option<Term> {
    bindings::new().ok()
}
